use serde::Deserialize;
use std::sync::Arc;
use tauri::{AppHandle, State};

use crate::database::connection::Database;
use crate::error::AppResult;
use crate::models::settings::HardwareCapabilities;
use crate::services::ffmpeg;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ConvertVideoRequest {
    pub input_path: String,
    pub output_dir: String,
    pub target_format: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExtractAudioRequest {
    pub input_path: String,
    pub output_dir: String,
    pub format: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TrimVideoRequest {
    pub input_path: String,
    pub output_dir: String,
    pub start_time: String,
    pub end_time: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AspectRatioRequest {
    pub input_path: String,
    pub output_dir: String,
    pub aspect_ratio: String,
    pub blurred_background: bool,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CompressVideoRequest {
    pub input_path: String,
    pub output_dir: String,
    pub crf: u8,
}

#[tauri::command]
pub async fn detect_hardware_encoders(app: AppHandle) -> AppResult<HardwareCapabilities> {
    Ok(ffmpeg::detect_hardware_encoders(&app).await)
}

#[tauri::command]
pub async fn convert_video(
    app: AppHandle,
    db: State<'_, Arc<Database>>,
    request: ConvertVideoRequest,
) -> AppResult<String> {
    let settings = db.get_settings()?;
    ffmpeg::convert_video(
        &app,
        &request.input_path,
        &request.output_dir,
        &request.target_format,
        &settings.hardware_acceleration,
    )
    .await
}

#[tauri::command]
pub async fn extract_audio(app: AppHandle, request: ExtractAudioRequest) -> AppResult<String> {
    ffmpeg::extract_audio(&app, &request.input_path, &request.output_dir, &request.format).await
}

#[tauri::command]
pub async fn trim_video(app: AppHandle, request: TrimVideoRequest) -> AppResult<String> {
    ffmpeg::trim_video(
        &app,
        &request.input_path,
        &request.output_dir,
        &request.start_time,
        &request.end_time,
    )
    .await
}

#[tauri::command]
pub async fn convert_aspect_ratio(
    app: AppHandle,
    db: State<'_, Arc<Database>>,
    request: AspectRatioRequest,
) -> AppResult<String> {
    let settings = db.get_settings()?;
    ffmpeg::convert_aspect_ratio(
        &app,
        &request.input_path,
        &request.output_dir,
        &request.aspect_ratio,
        request.blurred_background,
        &settings.hardware_acceleration,
    )
    .await
}

#[tauri::command]
pub async fn compress_video(app: AppHandle, request: CompressVideoRequest) -> AppResult<String> {
    ffmpeg::compress_video(&app, &request.input_path, &request.output_dir, request.crf).await
}
