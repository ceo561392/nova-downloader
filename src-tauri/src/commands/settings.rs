use serde::Serialize;
use std::sync::Arc;
use tauri::State;

use crate::database::connection::Database;
use crate::error::AppResult;
use crate::models::settings::AppSettings;
use crate::services::queue::DownloadQueueManager;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateCheckResponse {
    pub available: bool,
    pub latest_version: String,
    pub message: String,
}

#[tauri::command]
pub async fn get_settings(db: State<'_, Arc<Database>>) -> AppResult<AppSettings> {
    db.get_settings()
}

#[tauri::command]
pub async fn save_settings(
    db: State<'_, Arc<Database>>,
    queue: State<'_, Arc<DownloadQueueManager>>,
    mut settings: AppSettings,
) -> AppResult<AppSettings> {
    settings.max_concurrent_downloads = settings.max_concurrent_downloads.clamp(1, 8);
    db.save_settings(&settings)?;
    queue
        .update_concurrency(settings.max_concurrent_downloads)
        .await;
    Ok(settings)
}

#[tauri::command]
pub async fn check_for_updates() -> AppResult<UpdateCheckResponse> {
    let current = env!("CARGO_PKG_VERSION").to_string();
    Ok(UpdateCheckResponse {
        available: false,
        latest_version: current.clone(),
        message: format!("Nova Downloader v{current} is up to date."),
    })
}
