use serde::{Deserialize, Serialize};
use std::path::Path;
use tauri::{AppHandle, Emitter};
use tauri_plugin_shell::process::CommandEvent;
use tauri_plugin_shell::ShellExt;
use tracing::{info, warn};
use uuid::Uuid;

use crate::error::{AppError, AppResult};
use crate::models::settings::{HardwareCapabilities, HardwareEncoder};
use crate::utils::filesystem::{ensure_output_dir, unique_output_path};
use crate::utils::validation::validate_timestamp;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FfmpegProgressEvent {
    pub job_id: String,
    pub percent: f64,
    pub speed: String,
    pub status: String,
    pub output_path: Option<String>,
    pub error_message: Option<String>,
}

/// Probes available GPU encoders from the bundled FFmpeg sidecar.
pub async fn detect_hardware_encoders(app: &AppHandle) -> HardwareCapabilities {
    let output = app
        .shell()
        .sidecar("ffmpeg")
        .ok()
        .map(|cmd| cmd.args(["-hide_banner", "-encoders"]));

    let text = match output {
        Some(cmd) => match cmd.output().await {
            Ok(out) => String::from_utf8_lossy(&out.stdout).to_string(),
            Err(_) => String::new(),
        },
        None => String::new(),
    };

    let nvenc = text.contains("h264_nvenc");
    let qsv = text.contains("h264_qsv");
    let amf = text.contains("h264_amf");

    let recommended = if nvenc {
        HardwareEncoder::Nvenc
    } else if qsv {
        HardwareEncoder::Qsv
    } else if amf {
        HardwareEncoder::Amf
    } else {
        HardwareEncoder::Cpu
    };

    HardwareCapabilities {
        nvenc,
        qsv,
        amf,
        recommended,
    }
}

/// Resolves the FFmpeg `-c:v` codec name from user preference + detected hardware.
pub fn resolve_video_codec(
    preferred: &HardwareEncoder,
    caps: &HardwareCapabilities,
) -> &'static str {
    match preferred {
        HardwareEncoder::Nvenc if caps.nvenc => "h264_nvenc",
        HardwareEncoder::Qsv if caps.qsv => "h264_qsv",
        HardwareEncoder::Amf if caps.amf => "h264_amf",
        HardwareEncoder::Auto => match caps.recommended {
            HardwareEncoder::Nvenc => "h264_nvenc",
            HardwareEncoder::Qsv => "h264_qsv",
            HardwareEncoder::Amf => "h264_amf",
            _ => "libx264",
        },
        _ => "libx264",
    }
}

/// Builds FFmpeg filtergraph for 9:16, 1:1, or 16:9 aspect ratio conversion
/// with optional blurred background fill.
pub fn build_aspect_ratio_filter(aspect_ratio: &str, blurred_background: bool) -> AppResult<String> {
    let (w, h) = match aspect_ratio {
        "9:16" => (1080, 1920),
        "1:1" => (1080, 1080),
        "16:9" => (1920, 1080),
        other => {
            return Err(AppError::InvalidInput(format!(
                "Unsupported aspect ratio '{other}'"
            )));
        }
    };

    if blurred_background {
        Ok(format!(
            "[0:v]scale={w}:{h}:force_original_aspect_ratio=increase,crop={w}:{h},boxblur=20:5[bg];\
             [0:v]scale={w}:{h}:force_original_aspect_ratio=decrease[fg];\
             [bg][fg]overlay=(W-w)/2:(H-h)/2,format=yuv420p"
        ))
    } else {
        Ok(format!(
            "scale={w}:{h}:force_original_aspect_ratio=decrease,\
             pad={w}:{h}:(ow-iw)/2:(oh-ih)/2:black,format=yuv420p"
        ))
    }
}

/// Queries media duration in seconds via `ffprobe` for accurate progress percentage.
async fn probe_duration_seconds(app: &AppHandle, input_path: &str) -> Option<f64> {
    let out = app
        .shell()
        .sidecar("ffprobe")
        .ok()?
        .args([
            "-v",
            "error",
            "-show_entries",
            "format=duration",
            "-of",
            "default=noprint_wrappers=1:nokey=1",
            input_path,
        ])
        .output()
        .await
        .ok()?;

    String::from_utf8_lossy(&out.stdout)
        .trim()
        .parse::<f64>()
        .ok()
        .filter(|d| *d > 0.0)
}

async fn run_ffmpeg_job(
    app: &AppHandle,
    args: Vec<String>,
    duration_secs: Option<f64>,
    output_path: String,
) -> AppResult<String> {
    let job_id = Uuid::new_v4().to_string();
    info!(job_id = %job_id, output = %output_path, "Starting FFmpeg sidecar job");

    let mut full_args = vec![
        "-y".to_string(),
        "-hide_banner".to_string(),
        "-progress".to_string(),
        "pipe:1".to_string(),
        "-nostats".to_string(),
    ];
    full_args.extend(args);
    full_args.push(output_path.clone());

    let (mut rx, _child) = app
        .shell()
        .sidecar("ffmpeg")
        .map_err(|e| AppError::SidecarMissing(format!("ffmpeg: {e}")))?
        .args(&full_args)
        .spawn()
        .map_err(|e| AppError::ProcessFailed(format!("Failed to spawn ffmpeg: {e}")))?;

    let mut current_speed = "1.0x".to_string();
    let mut last_stderr = String::new();
    let mut exit_code: Option<i32> = None;

    while let Some(event) = rx.recv().await {
        match event {
            CommandEvent::Stdout(bytes) => {
                let text = String::from_utf8_lossy(&bytes);
                for line in text.lines() {
                    if let Some(speed) = line.strip_prefix("speed=") {
                        current_speed = speed.trim().to_string();
                    } else if let Some(us_str) = line.strip_prefix("out_time_us=") {
                        if let (Ok(us), Some(total)) = (us_str.trim().parse::<f64>(), duration_secs) {
                            let pct = ((us / 1_000_000.0) / total * 100.0).clamp(0.0, 99.5);
                            let _ = app.emit(
                                "ffmpeg-progress",
                                FfmpegProgressEvent {
                                    job_id: job_id.clone(),
                                    percent: pct,
                                    speed: current_speed.clone(),
                                    status: "running".into(),
                                    output_path: None,
                                    error_message: None,
                                },
                            );
                        }
                    }
                }
            }
            CommandEvent::Stderr(bytes) => {
                let line = String::from_utf8_lossy(&bytes).trim().to_string();
                if !line.is_empty() {
                    last_stderr = line;
                }
            }
            CommandEvent::Terminated(payload) => {
                exit_code = payload.code;
            }
            _ => {}
        }
    }

    if exit_code == Some(0) {
        let _ = app.emit(
            "ffmpeg-progress",
            FfmpegProgressEvent {
                job_id,
                percent: 100.0,
                speed: current_speed,
                status: "completed".into(),
                output_path: Some(output_path.clone()),
                error_message: None,
            },
        );
        Ok(output_path)
    } else {
        warn!(stderr = %last_stderr, "FFmpeg job failed");
        let _ = app.emit(
            "ffmpeg-progress",
            FfmpegProgressEvent {
                job_id,
                percent: 0.0,
                speed: "0x".into(),
                status: "failed".into(),
                output_path: None,
                error_message: Some(last_stderr.clone()),
            },
        );
        Err(AppError::ProcessFailed(if last_stderr.is_empty() {
            "FFmpeg processing failed".into()
        } else {
            last_stderr
        }))
    }
}

fn validate_existing_file(path: &str) -> AppResult<String> {
    let p = Path::new(path);
    if !p.is_file() {
        return Err(AppError::InvalidInput(format!(
            "Source file does not exist: {path}"
        )));
    }
    Ok(p.file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("video")
        .to_string())
}

pub async fn convert_video(
    app: &AppHandle,
    input_path: &str,
    output_dir: &str,
    target_format: &str,
    preferred_hw: &HardwareEncoder,
) -> AppResult<String> {
    let stem = validate_existing_file(input_path)?;
    let dir = ensure_output_dir(output_dir)?;
    let ext = match target_format.to_lowercase().as_str() {
        "mp4" | "webm" | "mkv" | "mov" => target_format.to_lowercase(),
        other => return Err(AppError::InvalidInput(format!("Unsupported format '{other}'"))),
    };

    let output = unique_output_path(&dir, &format!("{stem}_converted"), &ext);
    let duration = probe_duration_seconds(app, input_path).await;
    let caps = detect_hardware_encoders(app).await;
    let codec = if ext == "webm" {
        "libvpx-vp9"
    } else {
        resolve_video_codec(preferred_hw, &caps)
    };
    let acodec = if ext == "webm" { "libopus" } else { "aac" };

    let args = vec![
        "-i".into(),
        input_path.into(),
        "-c:v".into(),
        codec.into(),
        "-c:a".into(),
        acodec.into(),
    ];

    // Automatic CPU fallback if hardware encoder fails
    match run_ffmpeg_job(app, args, duration, output.to_string_lossy().to_string()).await {
        Ok(path) => Ok(path),
        Err(_) if codec != "libx264" && ext != "webm" => {
            warn!("Hardware encoder {codec} failed; falling back to libx264 CPU");
            let fallback_args = vec![
                "-i".into(),
                input_path.into(),
                "-c:v".into(),
                "libx264".into(),
                "-preset".into(),
                "medium".into(),
                "-c:a".into(),
                "aac".into(),
            ];
            run_ffmpeg_job(app, fallback_args, duration, output.to_string_lossy().to_string()).await
        }
        Err(e) => Err(e),
    }
}

pub async fn extract_audio(
    app: &AppHandle,
    input_path: &str,
    output_dir: &str,
    format: &str,
) -> AppResult<String> {
    let stem = validate_existing_file(input_path)?;
    let dir = ensure_output_dir(output_dir)?;
    let duration = probe_duration_seconds(app, input_path).await;

    let (ext, args) = match format.to_lowercase().as_str() {
        "mp3" => (
            "mp3",
            vec![
                "-i".into(),
                input_path.into(),
                "-vn".into(),
                "-c:a".into(),
                "libmp3lame".into(),
                "-q:a".into(),
                "0".into(),
            ],
        ),
        "wav" => (
            "wav",
            vec![
                "-i".into(),
                input_path.into(),
                "-vn".into(),
                "-c:a".into(),
                "pcm_s16le".into(),
            ],
        ),
        other => return Err(AppError::InvalidInput(format!("Unsupported audio format '{other}'"))),
    };

    let output = unique_output_path(&dir, &format!("{stem}_audio"), ext);
    run_ffmpeg_job(app, args, duration, output.to_string_lossy().to_string()).await
}

pub async fn trim_video(
    app: &AppHandle,
    input_path: &str,
    output_dir: &str,
    start_time: &str,
    end_time: &str,
) -> AppResult<String> {
    let stem = validate_existing_file(input_path)?;
    let start = validate_timestamp(start_time)?;
    let end = validate_timestamp(end_time)?;
    let dir = ensure_output_dir(output_dir)?;
    let duration = probe_duration_seconds(app, input_path).await;
    let output = unique_output_path(&dir, &format!("{stem}_trimmed"), "mp4");

    let args = vec![
        "-ss".into(),
        start,
        "-to".into(),
        end,
        "-i".into(),
        input_path.into(),
        "-c:v".into(),
        "libx264".into(),
        "-c:a".into(),
        "aac".into(),
        "-movflags".into(),
        "+faststart".into(),
    ];

    run_ffmpeg_job(app, args, duration, output.to_string_lossy().to_string()).await
}

pub async fn convert_aspect_ratio(
    app: &AppHandle,
    input_path: &str,
    output_dir: &str,
    aspect_ratio: &str,
    blurred_background: bool,
    preferred_hw: &HardwareEncoder,
) -> AppResult<String> {
    let stem = validate_existing_file(input_path)?;
    let filter = build_aspect_ratio_filter(aspect_ratio, blurred_background)?;
    let dir = ensure_output_dir(output_dir)?;
    let duration = probe_duration_seconds(app, input_path).await;
    let caps = detect_hardware_encoders(app).await;
    let codec = resolve_video_codec(preferred_hw, &caps);
    let safe_ratio = aspect_ratio.replace(':', "x");
    let output = unique_output_path(&dir, &format!("{stem}_{safe_ratio}"), "mp4");

    let filter_flag = if blurred_background {
        "-filter_complex"
    } else {
        "-vf"
    };

    let args = vec![
        "-i".into(),
        input_path.into(),
        filter_flag.into(),
        filter.clone(),
        "-c:v".into(),
        codec.into(),
        "-c:a".into(),
        "aac".into(),
        "-movflags".into(),
        "+faststart".into(),
    ];

    match run_ffmpeg_job(app, args, duration, output.to_string_lossy().to_string()).await {
        Ok(path) => Ok(path),
        Err(_) if codec != "libx264" => {
            warn!("Hardware encoder {codec} failed on aspect ratio conversion; falling back to CPU");
            let fallback = vec![
                "-i".into(),
                input_path.into(),
                filter_flag.into(),
                filter,
                "-c:v".into(),
                "libx264".into(),
                "-c:a".into(),
                "aac".into(),
                "-movflags".into(),
                "+faststart".into(),
            ];
            run_ffmpeg_job(app, fallback, duration, output.to_string_lossy().to_string()).await
        }
        Err(e) => Err(e),
    }
}

pub async fn compress_video(
    app: &AppHandle,
    input_path: &str,
    output_dir: &str,
    crf: u8,
) -> AppResult<String> {
    let stem = validate_existing_file(input_path)?;
    let clamped_crf = crf.clamp(18, 36);
    let dir = ensure_output_dir(output_dir)?;
    let duration = probe_duration_seconds(app, input_path).await;
    let output = unique_output_path(&dir, &format!("{stem}_compressed"), "mp4");

    let args = vec![
        "-i".into(),
        input_path.into(),
        "-c:v".into(),
        "libx264".into(),
        "-crf".into(),
        clamped_crf.to_string(),
        "-preset".into(),
        "medium".into(),
        "-c:a".into(),
        "aac".into(),
        "-b:a".into(),
        "128k".into(),
        "-movflags".into(),
        "+faststart".into(),
    ];

    run_ffmpeg_job(app, args, duration, output.to_string_lossy().to_string()).await
}

pub async fn merge_video_and_audio(
    app: &AppHandle,
    video_path: &str,
    audio_path: &str,
    output_dir: &str,
) -> AppResult<String> {
    let stem = validate_existing_file(video_path)?;
    validate_existing_file(audio_path)?;
    let dir = ensure_output_dir(output_dir)?;
    let duration = probe_duration_seconds(app, video_path).await;
    let output = unique_output_path(&dir, &format!("{stem}_merged"), "mp4");

    let args = vec![
        "-i".into(),
        video_path.into(),
        "-i".into(),
        audio_path.into(),
        "-c:v".into(),
        "copy".into(),
        "-c:a".into(),
        "aac".into(),
        "-shortest".into(),
    ];

    run_ffmpeg_job(app, args, duration, output.to_string_lossy().to_string()).await
}
