use tauri::AppHandle;

use crate::error::AppResult;
use crate::models::video::{SidecarIntegrityStatus, VideoMetadata};
use crate::services::metadata;
use crate::utils::filesystem::inspect_sidecars;

#[tauri::command]
pub async fn fetch_video_metadata(app: AppHandle, url: String) -> AppResult<VideoMetadata> {
    metadata::fetch_metadata(&app, &url).await
}

#[tauri::command]
pub async fn verify_sidecar_integrity() -> AppResult<Vec<SidecarIntegrityStatus>> {
    Ok(inspect_sidecars())
}
