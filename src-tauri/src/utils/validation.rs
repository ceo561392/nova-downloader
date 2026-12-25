use regex::Regex;
use std::net::IpAddr;
use std::sync::OnceLock;
use url::Url;

use crate::error::{AppError, AppResult};

const MAX_URL_LENGTH: usize = 2048;

const WINDOWS_RESERVED_NAMES: &[&str] = &[
    "CON", "PRN", "AUX", "NUL", "COM1", "COM2", "COM3", "COM4", "COM5", "COM6", "COM7", "COM8",
    "COM9", "LPT1", "LPT2", "LPT3", "LPT4", "LPT5", "LPT6", "LPT7", "LPT8", "LPT9",
];

/// Validates that a media URL is a well-formed public http/https URL
/// and cannot be used for argument injection or local-network SSRF.
pub fn validate_media_url(raw: &str) -> AppResult<Url> {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed.len() > MAX_URL_LENGTH {
        return Err(AppError::InvalidUrl(
            "URL is empty or exceeds maximum length".into(),
        ));
    }

    // Reject control chars or leading dashes that could confuse external CLI flags
    if trimmed.starts_with('-') || trimmed.chars().any(|c| c.is_control()) {
        return Err(AppError::InvalidUrl(
            "URL contains forbidden control characters or flag prefix".into(),
        ));
    }

    let parsed = Url::parse(trimmed)
        .map_err(|e| AppError::InvalidUrl(format!("Malformed URL: {e}")))?;

    match parsed.scheme() {
        "http" | "https" => {}
        other => {
            return Err(AppError::InvalidUrl(format!(
                "Unsupported URL scheme '{other}'; only http and https are permitted"
            )));
        }
    }

    let host = parsed
        .host_str()
        .ok_or_else(|| AppError::InvalidUrl("URL is missing a host".into()))?
        .to_lowercase();

    if host == "localhost" || host.ends_with(".local") || host.ends_with(".internal") {
        return Err(AppError::InvalidUrl(
            "Local or internal network hosts are not allowed".into(),
        ));
    }

    if let Ok(ip) = host.parse::<IpAddr>() {
        if is_private_ip(ip) {
            return Err(AppError::InvalidUrl(
                "Private or loopback IP addresses are not allowed".into(),
            ));
        }
    }

    Ok(parsed)
}

fn is_private_ip(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => {
            v4.is_loopback()
                || v4.is_private()
                || v4.is_link_local()
                || v4.is_unspecified()
                || v4.is_broadcast()
        }
        IpAddr::V6(v6) => v6.is_loopback() || v6.is_unspecified(),
    }
}

/// Sanitizes a title into a Windows-safe filename stem without path traversal
/// or reserved device names.
pub fn sanitize_filename(input: &str) -> String {
    let cleaned: String = input
        .chars()
        .map(|c| match c {
            '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*' => '_',
            c if c.is_control() => '_',
            c => c,
        })
        .collect();

    let collapsed = cleaned
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .trim_matches(|c| c == '.' || c == ' ')
        .to_string();

    let mut stem = if collapsed.is_empty() {
        "nova_media".to_string()
    } else {
        collapsed.chars().take(140).collect()
    };

    if WINDOWS_RESERVED_NAMES
        .iter()
        .any(|reserved| stem.eq_ignore_ascii_case(reserved))
    {
        stem = format!("_{stem}");
    }

    stem
}

/// Validates FFmpeg timestamp format `HH:MM:SS` or `HH:MM:SS.mmm`.
pub fn validate_timestamp(ts: &str) -> AppResult<String> {
    static RE: OnceLock<Regex> = OnceLock::new();
    let re = RE.get_or_init(|| {
        Regex::new(r"^\d{2}:\d{2}:\d{2}(\.\d{1,3})?$").expect("valid timestamp regex")
    });

    let trimmed = ts.trim();
    if !re.is_match(trimmed) {
        return Err(AppError::InvalidInput(format!(
            "Invalid timestamp '{trimmed}': expected HH:MM:SS"
        )));
    }
    Ok(trimmed.to_string())
}

/// Validates that a yt-dlp format_id contains only safe alphanumeric, `+`, `-`, `_` chars.
pub fn validate_format_id(format_id: &str) -> AppResult<String> {
    let trimmed = format_id.trim();
    if trimmed.is_empty()
        || trimmed.len() > 64
        || !trimmed
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '-' | '_' | '.'))
    {
        return Err(AppError::InvalidInput(format!(
            "Invalid format identifier '{trimmed}'"
        )));
    }
    Ok(trimmed.to_string())
}
