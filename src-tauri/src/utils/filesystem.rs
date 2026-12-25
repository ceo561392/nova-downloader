use sha2::{Digest, Sha256};
use std::fs::{self, File};
use std::io::Read;
use std::path::{Path, PathBuf};

use crate::error::{AppError, AppResult};
use crate::models::video::SidecarIntegrityStatus;
use crate::utils::validation::sanitize_filename;

/// Ensures the target directory exists and is a valid directory path.
pub fn ensure_output_dir(dir: &str) -> AppResult<PathBuf> {
    let trimmed = dir.trim();
    let path = if trimmed.is_empty() {
        dirs::download_dir()
            .or_else(dirs::home_dir)
            .ok_or_else(|| AppError::InvalidInput("Unable to resolve default download directory".into()))?
            .join("NovaDownloader")
    } else {
        PathBuf::from(trimmed)
    };

    if !path.exists() {
        fs::create_dir_all(&path)?;
    }

    if !path.is_dir() {
        return Err(AppError::InvalidInput(format!(
            "Target path is not a directory: {}",
            path.display()
        )));
    }

    Ok(path)
}

/// Generates a non-colliding output file path inside `dir`.
pub fn unique_output_path(dir: &Path, base_name: &str, ext: &str) -> PathBuf {
    let safe_stem = sanitize_filename(base_name);
    let safe_ext = ext.trim_start_matches('.').to_lowercase();
    let mut candidate = dir.join(format!("{safe_stem}.{safe_ext}"));
    let mut counter = 1u32;

    while candidate.exists() {
        candidate = dir.join(format!("{safe_stem} ({counter}).{safe_ext}"));
        counter += 1;
    }

    candidate
}

/// Computes the lowercase hex SHA-256 hash of a file on disk.
pub fn compute_file_sha256(path: &Path) -> AppResult<String> {
    let mut file = File::open(path)?;
    let mut hasher = Sha256::new();
    let mut buffer = [0u8; 64 * 1024];

    loop {
        let bytes_read = file.read(&mut buffer)?;
        if bytes_read == 0 {
            break;
        }
        hasher.update(&buffer[..bytes_read]);
    }

    let digest = hasher.finalize();
    Ok(digest.iter().map(|b| format!("{b:02x}")).collect())
}

/// Resolves the directory containing bundled Tauri sidecars next to the current executable.
pub fn resolve_sidecar_path(binary_name: &str) -> Option<PathBuf> {
    let exe_dir = std::env::current_exe().ok()?.parent()?.to_path_buf();

    #[cfg(target_os = "windows")]
    let candidates = [
        exe_dir.join(format!("{binary_name}.exe")),
        exe_dir.join(format!("{binary_name}-x86_64-pc-windows-msvc.exe")),
        exe_dir
            .join("binaries")
            .join(format!("{binary_name}-x86_64-pc-windows-msvc.exe")),
    ];

    #[cfg(not(target_os = "windows"))]
    let candidates = [
        exe_dir.join(binary_name),
        exe_dir.join("binaries").join(binary_name),
    ];

    candidates.into_iter().find(|p| p.is_file())
}

/// Verifies presence and SHA-256 digests of all required sidecar binaries.
pub fn inspect_sidecars() -> Vec<SidecarIntegrityStatus> {
    let names = ["yt-dlp", "ffmpeg", "ffprobe"];
    names
        .iter()
        .map(|name| match resolve_sidecar_path(name) {
            Some(path) => {
                let sha = compute_file_sha256(&path).ok();
                SidecarIntegrityStatus {
                    name: (*name).to_string(),
                    found: true,
                    sha256: sha,
                    version: None,
                }
            }
            None => SidecarIntegrityStatus {
                name: (*name).to_string(),
                found: false,
                sha256: None,
                version: None,
            },
        })
        .collect()
}
