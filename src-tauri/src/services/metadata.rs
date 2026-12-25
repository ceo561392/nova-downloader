use serde_json::Value;
use std::collections::BTreeMap;
use tauri::AppHandle;
use tauri_plugin_shell::ShellExt;
use tracing::{info, warn};

use crate::error::{AppError, AppResult};
use crate::models::video::{OutputFormat, QualityOption, VideoMetadata};
use crate::utils::validation::validate_media_url;

const SUPPORTED_HEIGHTS: &[u32] = &[360, 480, 720, 1080, 1440, 2160];

/// Fetches metadata via the bundled `yt-dlp` sidecar using an explicit argument array.
/// Only exposes formats/resolutions actually present in the media manifest and blocks DRM streams.
pub async fn fetch_metadata(app: &AppHandle, raw_url: &str) -> AppResult<VideoMetadata> {
    let parsed_url = validate_media_url(raw_url)?;
    let url_str = parsed_url.as_str().to_string();

    info!(url = %url_str, "Fetching video metadata via yt-dlp sidecar");

    let output = app
        .shell()
        .sidecar("yt-dlp")
        .map_err(|e| AppError::SidecarMissing(format!("yt-dlp: {e}")))?
        .args([
            "--dump-single-json",
            "--no-playlist",
            "--no-warnings",
            "--skip-download",
            "--no-check-formats",
            "--",
            &url_str,
        ])
        .output()
        .await
        .map_err(|e| AppError::ProcessFailed(format!("Failed to execute yt-dlp: {e}")))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        if stderr.to_lowercase().contains("drm") {
            warn!(url = %url_str, "Blocked DRM-protected media");
            return Err(AppError::DrmProtected);
        }
        return Err(AppError::ProcessFailed(
            stderr.lines().last().unwrap_or("Metadata extraction failed").to_string(),
        ));
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    let json: Value = serde_json::from_str(&stdout)?;

    parse_yt_dlp_json(&url_str, &json)
}

/// Pure parser function (also covered by unit tests) that converts yt-dlp JSON into `VideoMetadata`.
pub fn parse_yt_dlp_json(url: &str, json: &Value) -> AppResult<VideoMetadata> {
    let is_drm = json
        .get("_has_drm")
        .and_then(|v| v.as_bool())
        .unwrap_or(false);

    if is_drm {
        return Err(AppError::DrmProtected);
    }

    let id = json
        .get("id")
        .and_then(|v| v.as_str())
        .unwrap_or("unknown")
        .to_string();

    let title = json
        .get("title")
        .and_then(|v| v.as_str())
        .unwrap_or("Untitled Media")
        .to_string();

    let channel = json
        .get("channel")
        .or_else(|| json.get("uploader"))
        .and_then(|v| v.as_str())
        .unwrap_or("Unknown Channel")
        .to_string();

    let duration_seconds = json.get("duration").and_then(|v| v.as_f64()).map(|d| d.max(0.0) as u64);

    let thumbnail_url = json
        .get("thumbnail")
        .and_then(|v| v.as_str())
        .map(|s| s.to_string());

    let formats = json
        .get("formats")
        .and_then(|v| v.as_array())
        .cloned()
        .unwrap_or_default();

    // Find best audio size for realistic combined size estimates
    let best_audio_size: u64 = formats
        .iter()
        .filter(|f| {
            f.get("vcodec").and_then(|v| v.as_str()) == Some("none")
                && f.get("acodec").and_then(|v| v.as_str()) != Some("none")
        })
        .filter_map(|f| {
            f.get("filesize")
                .or_else(|| f.get("filesize_approx"))
                .and_then(|v| v.as_u64())
        })
        .max()
        .unwrap_or(0);

    let mut best_by_height: BTreeMap<u32, QualityOption> = BTreeMap::new();
    let mut has_mp4 = false;
    let mut has_webm = false;
    let mut has_audio = false;

    for fmt in &formats {
        if fmt.get("has_drm").and_then(|v| v.as_bool()).unwrap_or(false) {
            continue;
        }

        let ext = fmt.get("ext").and_then(|v| v.as_str()).unwrap_or("");
        let vcodec = fmt.get("vcodec").and_then(|v| v.as_str()).unwrap_or("none");
        let acodec = fmt.get("acodec").and_then(|v| v.as_str()).unwrap_or("none");

        if acodec != "none" {
            has_audio = true;
        }
        if ext == "mp4" || ext == "m4v" {
            has_mp4 = true;
        }
        if ext == "webm" {
            has_webm = true;
        }

        if vcodec == "none" {
            continue;
        }

        let height = match fmt.get("height").and_then(|v| v.as_u64()) {
            Some(h) => h as u32,
            None => continue,
        };

        // Match only standard quality tiers that actually exist in the stream
        let matched_tier = match SUPPORTED_HEIGHTS.iter().copied().find(|&tier| tier == height) {
            Some(tier) => tier,
            None => continue,
        };

        let format_id = match fmt.get("format_id").and_then(|v| v.as_str()) {
            Some(fid) => fid.to_string(),
            None => continue,
        };

        let raw_size = fmt
            .get("filesize")
            .or_else(|| fmt.get("filesize_approx"))
            .and_then(|v| v.as_u64());

        let combined_size = raw_size.map(|s| if acodec == "none" { s + best_audio_size } else { s });
        let fps = fmt.get("fps").and_then(|v| v.as_f64()).map(|f| f.round() as u32);

        let candidate = QualityOption {
            label: format!("{matched_tier}p"),
            height: matched_tier,
            format_id,
            ext: ext.to_string(),
            estimated_size_bytes: combined_size,
            fps,
            vcodec: Some(vcodec.to_string()),
        };

        // Prefer higher fps or mp4 container for the same height tier
        let replace = match best_by_height.get(&matched_tier) {
            None => true,
            Some(existing) => {
                let c_score = (candidate.fps.unwrap_or(0) * 10) + u32::from(candidate.ext == "mp4");
                let e_score = (existing.fps.unwrap_or(0) * 10) + u32::from(existing.ext == "mp4");
                c_score > e_score
            }
        };

        if replace {
            best_by_height.insert(matched_tier, candidate);
        }
    }

    // Return highest resolution first
    let mut available_qualities: Vec<QualityOption> = best_by_height.into_values().collect();
    available_qualities.reverse();

    let mut available_formats = Vec::new();
    if has_mp4 || !available_qualities.is_empty() {
        available_formats.push(OutputFormat::Mp4);
    }
    if has_webm || !available_qualities.is_empty() {
        available_formats.push(OutputFormat::Webm);
    }
    if has_audio || !available_qualities.is_empty() {
        available_formats.push(OutputFormat::Mp3);
        available_formats.push(OutputFormat::Wav);
    }

    Ok(VideoMetadata {
        url: url.to_string(),
        id,
        title,
        channel,
        duration_seconds,
        thumbnail_url,
        available_qualities,
        available_formats,
        is_drm_protected: false,
    })
}
