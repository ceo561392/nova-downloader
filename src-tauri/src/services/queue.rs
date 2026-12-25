use chrono::Utc;
use std::collections::HashMap;
use std::sync::Arc;
use tauri::{AppHandle, Emitter};
use tokio::sync::{Mutex, Semaphore};
use tracing::{error, info};
use uuid::Uuid;

use crate::database::connection::Database;
use crate::error::{AppError, AppResult};
use crate::models::download::{
    DownloadItem, DownloadProgressEvent, DownloadStatus, EnqueueDownloadRequest, HistoryItem,
};
use crate::services::downloader::{execute_download_process, ActiveChildHandle};
use crate::utils::filesystem::ensure_output_dir;
use crate::utils::validation::validate_media_url;

pub struct DownloadQueueManager {
    db: Arc<Database>,
    semaphore: Mutex<Arc<Semaphore>>,
    active_handles: Arc<Mutex<HashMap<String, Arc<ActiveChildHandle>>>>,
}

impl DownloadQueueManager {
    pub fn new(db: Arc<Database>, max_concurrent: u32) -> Self {
        let permits = max_concurrent.clamp(1, 8) as usize;
        Self {
            db,
            semaphore: Mutex::new(Arc::new(Semaphore::new(permits))),
            active_handles: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    pub async fn update_concurrency(&self, max_concurrent: u32) {
        let permits = max_concurrent.clamp(1, 8) as usize;
        let mut guard = self.semaphore.lock().await;
        *guard = Arc::new(Semaphore::new(permits));
    }

    pub async fn enqueue(
        self: &Arc<Self>,
        app: AppHandle,
        req: EnqueueDownloadRequest,
    ) -> AppResult<DownloadItem> {
        let validated_url = validate_media_url(&req.url)?;
        let url_str = validated_url.as_str().to_string();

        if self
            .db
            .has_active_duplicate(&url_str, &req.quality, &req.format)?
        {
            return Err(AppError::DuplicateDownload(req.title));
        }

        let resolved_dir = ensure_output_dir(&req.output_dir)?;
        let now = Utc::now().to_rfc3339();
        let item = DownloadItem {
            id: Uuid::new_v4().to_string(),
            url: url_str,
            title: req.title,
            channel: req.channel,
            thumbnail_url: req.thumbnail_url,
            quality: req.quality,
            format_id: req.format_id,
            format: req.format,
            status: DownloadStatus::Queued,
            progress: 0.0,
            speed_bytes_per_sec: 0,
            eta_seconds: None,
            downloaded_bytes: 0,
            total_bytes: req.estimated_size_bytes,
            output_dir: resolved_dir.to_string_lossy().to_string(),
            file_path: None,
            error_message: None,
            created_at: now.clone(),
            updated_at: now,
        };

        self.db.insert_download(&item)?;
        self.spawn_worker(app, item.clone());

        Ok(item)
    }

    pub async fn pause(&self, app: &AppHandle, id: &str) -> AppResult<()> {
        if let Some(handle) = self.active_handles.lock().await.get(id).cloned() {
            handle.terminate(true).await;
        }
        if let Some(item) = self.db.get_download(id)? {
            self.db.update_download_state(
                id,
                &DownloadStatus::Paused,
                item.progress,
                0,
                None,
                item.downloaded_bytes,
                item.total_bytes,
                item.file_path.as_deref(),
                None,
            )?;
            let _ = app.emit(
                "download-progress",
                DownloadProgressEvent {
                    id: id.to_string(),
                    status: DownloadStatus::Paused,
                    progress: item.progress,
                    speed_bytes_per_sec: 0,
                    eta_seconds: None,
                    downloaded_bytes: item.downloaded_bytes,
                    total_bytes: item.total_bytes,
                    file_path: item.file_path,
                    error_message: None,
                },
            );
        }
        Ok(())
    }

    pub async fn resume(self: &Arc<Self>, app: AppHandle, id: &str) -> AppResult<()> {
        let mut item = self
            .db
            .get_download(id)?
            .ok_or_else(|| AppError::NotFound(id.to_string()))?;

        item.status = DownloadStatus::Queued;
        item.error_message = None;
        self.db.update_download_state(
            id,
            &DownloadStatus::Queued,
            item.progress,
            0,
            None,
            item.downloaded_bytes,
            item.total_bytes,
            item.file_path.as_deref(),
            None,
        )?;
        self.spawn_worker(app, item);
        Ok(())
    }

    pub async fn cancel(&self, app: &AppHandle, id: &str) -> AppResult<()> {
        if let Some(handle) = self.active_handles.lock().await.get(id).cloned() {
            handle.terminate(false).await;
        }
        if let Some(item) = self.db.get_download(id)? {
            self.db.update_download_state(
                id,
                &DownloadStatus::Cancelled,
                item.progress,
                0,
                None,
                item.downloaded_bytes,
                item.total_bytes,
                item.file_path.as_deref(),
                None,
            )?;
            let _ = app.emit(
                "download-progress",
                DownloadProgressEvent {
                    id: id.to_string(),
                    status: DownloadStatus::Cancelled,
                    progress: item.progress,
                    speed_bytes_per_sec: 0,
                    eta_seconds: None,
                    downloaded_bytes: item.downloaded_bytes,
                    total_bytes: item.total_bytes,
                    file_path: item.file_path,
                    error_message: None,
                },
            );
        }
        Ok(())
    }

    pub async fn retry(self: &Arc<Self>, app: AppHandle, id: &str) -> AppResult<()> {
        self.resume(app, id).await
    }

    /// Gracefully pauses all active sidecar child processes before application exit.
    pub async fn shutdown_all(&self) {
        let handles: Vec<Arc<ActiveChildHandle>> = {
            let guard = self.active_handles.lock().await;
            guard.values().cloned().collect()
        };
        for handle in handles {
            handle.terminate(true).await;
        }
        let _ = self.db.recover_unfinished_downloads();
        info!("Gracefully terminated active downloads on shutdown");
    }

    fn spawn_worker(self: &Arc<Self>, app: AppHandle, item: DownloadItem) {
        let manager = Arc::clone(self);
        tauri::async_runtime::spawn(async move {
            let sem = manager.semaphore.lock().await.clone();
            let _permit = match sem.acquire_owned().await {
                Ok(p) => p,
                Err(_) => return,
            };

            // Verify item wasn't cancelled/paused while waiting in queue
            if let Ok(Some(fresh)) = manager.db.get_download(&item.id) {
                if fresh.status == DownloadStatus::Paused
                    || fresh.status == DownloadStatus::Cancelled
                {
                    return;
                }
            }

            let bandwidth_limit = manager
                .db
                .get_settings()
                .map(|s| s.bandwidth_limit_kbps)
                .unwrap_or(0);

            let id = item.id.clone();
            let handles_ref = Arc::clone(&manager.active_handles);
            let db_for_progress = Arc::clone(&manager.db);

            let result = execute_download_process(
                &app,
                &item,
                bandwidth_limit,
                |child_handle| {
                    let id_clone = id.clone();
                    let handles_inner = Arc::clone(&handles_ref);
                    tauri::async_runtime::spawn(async move {
                        handles_inner.lock().await.insert(id_clone, child_handle);
                    });
                },
                |evt| {
                    let _ = db_for_progress.update_download_state(
                        &evt.id,
                        &evt.status,
                        evt.progress,
                        evt.speed_bytes_per_sec,
                        evt.eta_seconds,
                        evt.downloaded_bytes,
                        evt.total_bytes,
                        evt.file_path.as_deref(),
                        evt.error_message.as_deref(),
                    );
                },
            )
            .await;

            manager.active_handles.lock().await.remove(&id);

            match result {
                Ok((DownloadStatus::Completed, file_path, final_size)) => {
                    let _ = manager.db.update_download_state(
                        &id,
                        &DownloadStatus::Completed,
                        100.0,
                        0,
                        Some(0),
                        final_size,
                        Some(final_size),
                        file_path.as_deref(),
                        None,
                    );

                    if let Some(ref fp) = file_path {
                        let _ = manager.db.insert_history(&HistoryItem {
                            id: id.clone(),
                            url: item.url.clone(),
                            title: item.title.clone(),
                            channel: item.channel.clone(),
                            thumbnail_url: item.thumbnail_url.clone(),
                            quality: item.quality.clone(),
                            format: item.format.clone(),
                            file_size_bytes: final_size,
                            file_path: fp.clone(),
                            completed_at: Utc::now().to_rfc3339(),
                        });
                    }

                    let _ = app.emit(
                        "download-progress",
                        DownloadProgressEvent {
                            id,
                            status: DownloadStatus::Completed,
                            progress: 100.0,
                            speed_bytes_per_sec: 0,
                            eta_seconds: Some(0),
                            downloaded_bytes: final_size,
                            total_bytes: Some(final_size),
                            file_path,
                            error_message: None,
                        },
                    );
                }
                Ok((status, _, downloaded)) => {
                    let _ = manager.db.update_download_state(
                        &id,
                        &status,
                        item.progress,
                        0,
                        None,
                        downloaded,
                        item.total_bytes,
                        None,
                        None,
                    );
                }
                Err(err) => {
                    let msg = err.to_string();
                    error!(id = %id, error = %msg, "Download worker failed");
                    let _ = manager.db.update_download_state(
                        &id,
                        &DownloadStatus::Failed,
                        item.progress,
                        0,
                        None,
                        item.downloaded_bytes,
                        item.total_bytes,
                        None,
                        Some(&msg),
                    );
                    let _ = app.emit(
                        "download-progress",
                        DownloadProgressEvent {
                            id,
                            status: DownloadStatus::Failed,
                            progress: item.progress,
                            speed_bytes_per_sec: 0,
                            eta_seconds: None,
                            downloaded_bytes: item.downloaded_bytes,
                            total_bytes: item.total_bytes,
                            file_path: None,
                            error_message: Some(msg),
                        },
                    );
                }
            }
        });
    }
}
