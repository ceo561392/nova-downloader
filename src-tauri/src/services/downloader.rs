use std::path::PathBuf;
use std::sync::Arc;
use tauri::{AppHandle, Emitter};
use tauri_plugin_shell::process::{CommandChild, CommandEvent};
use tauri_plugin_shell::ShellExt;
use tokio::sync::Mutex;
use tracing::{error, info, warn};

use crate::error::{AppError, AppResult};
use crate::models::download::{DownloadItem, DownloadProgressEvent, DownloadStatus};
use crate::models::video::OutputFormat;
use crate::utils::filesystem::{ensure_output_dir, resolve_sidecar_path};
use crate::utils::validation::{sanitize_filename, validate_format_id, validate_media_url};

pub struct ActiveChildHandle {
    pub child: Mutex<Option<CommandChild>>,
    pub paused: Mutex<bool>,
    pub cancelled: Mutex<bool>,
}

impl ActiveChildHandle {
    pub fn new(child: CommandChild) -> Self {
        Self {
            child: Mutex::new(Some(child)),
            paused: Mutex::new(false),
            cancelled: Mutex::new(false),
        }
    }

    pub async fn terminate(&self, as_pause: bool) {
        if as_pause {
            *self.paused.lock().await = true;
        } else {
            *self.cancelled.lock().await = true;
        }
        if let Some(child) = self.child.lock().await.take() {
            let _ = child.kill();
        }
    }
}

/// Builds a safe argument array for `yt-dlp` (never passed through a shell).
pub fn build_yt_dlp_args(
    item: &DownloadItem,
    output_template: &str,
    bandwidth_limit_kbps: u64,
    ffmpeg_dir: Option<PathBuf>,
) -> AppResult<Vec<String>> {
    validate_media_url(&item.url)?;

    let mut args = vec![
        "--no-playlist".to_string(),
        "--newline".to_string(),
        "--continue".to_string(),
        "--no-warnings".to_string(),
        "--progress-template".to_string(),
        "NOVA_PROG|%(progress._percent_str)s|%(progress.speed)s|%(progress.eta)s|%(progress.downloaded_bytes)s|%(progress.total_bytes)s|%(progress.total_bytes_estimate)s".to_string(),
        "--print".to_string(),
        "after_move:NOVA_FILE|%(filepath)s".to_string(),
        "-o".to_string(),
        output_template.to_string(),
    ];

    if let Some(dir) = ffmpeg_dir {
        args.push("--ffmpeg-location".to_string());
        args.push(dir.to_string_lossy().to_string());
    }

    if bandwidth_limit_kbps > 0 {
        args.push("--limit-rate".to_string());
        args.push(format!("{bandwidth_limit_kbps}K"));
    }

    match item.format {
        OutputFormat::Mp3 => {
            args.extend([
                "-f".to_string(),
                "bestaudio/best".to_string(),
                "-x".to_string(),
                "--audio-format".to_string(),
                "mp3".to_string(),
                "--audio-quality".to_string(),
                "0".to_string(),
            ]);
        }
        OutputFormat::Wav => {
            args.extend([
                "-f".to_string(),
                "bestaudio/best".to_string(),
                "-x".to_string(),
                "--audio-format".to_string(),
                "wav".to_string(),
            ]);
        }
        OutputFormat::Mp4 | OutputFormat::Webm => {
            let selector = if let Some(ref fid) = item.format_id {
                let safe_fid = validate_format_id(fid)?;
                format!("{safe_fid}+bestaudio/best")
            } else {
                "bestvideo+bestaudio/best".to_string()
            };
            args.extend([
                "-f".to_string(),
                selector,
                "--merge-output-format".to_string(),
                item.format.as_str().to_string(),
            ]);
        }
    }

    // End of options delimiter prevents URLs from ever being parsed as flags
    args.push("--".to_string());
    args.push(item.url.clone());

    Ok(args)
}

/// Parses a single `NOVA_PROG|...` line emitted by yt-dlp.
pub fn parse_progress_line(line: &str) -> Option<(f64, u64, Option<u64>, u64, Option<u64>)> {
    let payload = line.strip_prefix("NOVA_PROG|")?;
    let parts: Vec<&str> = payload.split('|').collect();
    if parts.len() < 7 {
        return None;
    }

    let percent = parts[0]
        .trim()
        .trim_end_matches('%')
        .parse::<f64>()
        .unwrap_or(0.0)
        .clamp(0.0, 100.0);

    let speed = parts[1].trim().parse::<f64>().unwrap_or(0.0).max(0.0) as u64;
    let eta = parts[2].trim().parse::<f64>().ok().map(|v| v.max(0.0) as u64);
    let downloaded = parts[3].trim().parse::<f64>().unwrap_or(0.0).max(0.0) as u64;
    let total = parts[4]
        .trim()
        .parse::<f64>()
        .ok()
        .or_else(|| parts[5].trim().parse::<f64>().ok())
        .map(|v| v.max(0.0) as u64);

    Some((percent, speed, eta, downloaded, total))
}

/// Runs a real download job via `yt-dlp` sidecar and emits `download-progress` events.
pub async fn execute_download_process(
    app: &AppHandle,
    item: &DownloadItem,
    bandwidth_limit_kbps: u64,
    register_child: impl FnOnce(Arc<ActiveChildHandle>),
    mut on_progress: impl FnMut(&DownloadProgressEvent),
) -> AppResult<(DownloadStatus, Option<String>, u64)> {
    let dir = ensure_output_dir(&item.output_dir)?;
    let safe_title = sanitize_filename(&item.title);
    let output_template = dir
        .join(format!("{safe_title} [{}].%(ext)s", &item.id[..8.min(item.id.len())]))
        .to_string_lossy()
        .to_string();

    let ffmpeg_dir = resolve_sidecar_path("ffmpeg").and_then(|p| p.parent().map(|d| d.to_path_buf()));
    let args = build_yt_dlp_args(item, &output_template, bandwidth_limit_kbps, ffmpeg_dir)?;

    info!(id = %item.id, title = %item.title, "Spawning yt-dlp sidecar");

    let (mut rx, child) = app
        .shell()
        .sidecar("yt-dlp")
        .map_err(|e| AppError::SidecarMissing(format!("yt-dlp: {e}")))?
        .args(&args)
        .spawn()
        .map_err(|e| AppError::ProcessFailed(format!("Failed to spawn yt-dlp: {e}")))?;

    let handle = Arc::new(ActiveChildHandle::new(child));
    register_child(handle.clone());

    let mut final_file_path: Option<String> = None;
    let mut last_downloaded: u64 = item.downloaded_bytes;
    let mut last_total: Option<u64> = item.total_bytes;
    let mut last_stderr = String::new();
    let mut exit_code: Option<i32> = None;

    while let Some(event) = rx.recv().await {
        match event {
            CommandEvent::Stdout(bytes) => {
                let text = String::from_utf8_lossy(&bytes);
                for line in text.lines() {
                    let trimmed = line.trim();
                    if let Some((pct, speed, eta, downloaded, total)) = parse_progress_line(trimmed) {
                        last_downloaded = downloaded;
                        if total.is_some() {
                            last_total = total;
                        }
                        let evt = DownloadProgressEvent {
                            id: item.id.clone(),
                            status: DownloadStatus::Downloading,
                            progress: pct,
                            speed_bytes_per_sec: speed,
                            eta_seconds: eta,
                            downloaded_bytes: downloaded,
                            total_bytes: last_total,
                            file_path: None,
                            error_message: None,
                        };
                        on_progress(&evt);
                        let _ = app.emit("download-progress", &evt);
                    } else if let Some(path) = trimmed.strip_prefix("NOVA_FILE|") {
                        final_file_path = Some(path.trim().to_string());
                    } else if trimmed.contains("[Merger]") || trimmed.contains("[ExtractAudio]") {
                        let evt = DownloadProgressEvent {
                            id: item.id.clone(),
                            status: DownloadStatus::Merging,
                            progress: 99.0,
                            speed_bytes_per_sec: 0,
                            eta_seconds: Some(0),
                            downloaded_bytes: last_downloaded,
                            total_bytes: last_total,
                            file_path: None,
                            error_message: None,
                        };
                        on_progress(&evt);
                        let _ = app.emit("download-progress", &evt);
                    }
                }
            }
            CommandEvent::Stderr(bytes) => {
                let line = String::from_utf8_lossy(&bytes).trim().to_string();
                if !line.is_empty() {
                    warn!(id = %item.id, stderr = %line, "yt-dlp stderr");
                    last_stderr = line;
                }
            }
            CommandEvent::Terminated(payload) => {
                exit_code = payload.code;
            }
            _ => {}
        }
    }

    if *handle.paused.lock().await {
        return Ok((DownloadStatus::Paused, None, last_downloaded));
    }
    if *handle.cancelled.lock().await {
        return Ok((DownloadStatus::Cancelled, None, last_downloaded));
    }

    if exit_code == Some(0) {
        let final_size = final_file_path
            .as_deref()
            .and_then(|p| std::fs::metadata(p).ok())
            .map(|m| m.len())
            .unwrap_or(last_downloaded);

        Ok((DownloadStatus::Completed, final_file_path, final_size))
    } else {
        error!(id = %item.id, code = ?exit_code, stderr = %last_stderr, "yt-dlp failed");
        Err(AppError::ProcessFailed(if last_stderr.is_empty() {
            format!("Download exited with code {:?}", exit_code)
        } else {
            last_stderr
        }))
    }
}
