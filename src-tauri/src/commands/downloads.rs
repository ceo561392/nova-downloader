use std::sync::Arc;
use tauri::{AppHandle, State};

use crate::database::connection::Database;
use crate::error::AppResult;
use crate::models::download::{DownloadItem, EnqueueDownloadRequest};
use crate::services::queue::DownloadQueueManager;

#[tauri::command]
pub async fn enqueue_download(
    app: AppHandle,
    queue: State<'_, Arc<DownloadQueueManager>>,
    request: EnqueueDownloadRequest,
) -> AppResult<DownloadItem> {
    queue.inner().enqueue(app, request).await
}

#[tauri::command]
pub async fn list_downloads(db: State<'_, Arc<Database>>) -> AppResult<Vec<DownloadItem>> {
    db.list_downloads()
}

#[tauri::command]
pub async fn pause_download(
    app: AppHandle,
    queue: State<'_, Arc<DownloadQueueManager>>,
    id: String,
) -> AppResult<()> {
    queue.pause(&app, &id).await
}

#[tauri::command]
pub async fn resume_download(
    app: AppHandle,
    queue: State<'_, Arc<DownloadQueueManager>>,
    id: String,
) -> AppResult<()> {
    queue.inner().resume(app, &id).await
}

#[tauri::command]
pub async fn cancel_download(
    app: AppHandle,
    queue: State<'_, Arc<DownloadQueueManager>>,
    id: String,
) -> AppResult<()> {
    queue.cancel(&app, &id).await
}

#[tauri::command]
pub async fn retry_download(
    app: AppHandle,
    queue: State<'_, Arc<DownloadQueueManager>>,
    id: String,
) -> AppResult<()> {
    queue.inner().retry(app, &id).await
}

#[tauri::command]
pub async fn remove_download(db: State<'_, Arc<Database>>, id: String) -> AppResult<()> {
    db.delete_download(&id)
}
