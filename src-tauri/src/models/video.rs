use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum OutputFormat {
    Mp4,
    Webm,
    Mp3,
    Wav,
}

impl OutputFormat {
    pub fn as_str(&self) -> &'static str {
        match self {
            OutputFormat::Mp4 => "mp4",
            OutputFormat::Webm => "webm",
            OutputFormat::Mp3 => "mp3",
            OutputFormat::Wav => "wav",
        }
    }

    pub fn from_str_safe(s: &str) -> Self {
        match s.to_lowercase().as_str() {
            "webm" => OutputFormat::Webm,
            "mp3" => OutputFormat::Mp3,
            "wav" => OutputFormat::Wav,
            _ => OutputFormat::Mp4,
        }
    }

    pub fn is_audio(&self) -> bool {
        matches!(self, OutputFormat::Mp3 | OutputFormat::Wav)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct QualityOption {
    pub label: String,
    pub height: u32,
    pub format_id: String,
    pub ext: String,
    pub estimated_size_bytes: Option<u64>,
    pub fps: Option<u32>,
    pub vcodec: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VideoMetadata {
    pub url: String,
    pub id: String,
    pub title: String,
    pub channel: String,
    pub duration_seconds: Option<u64>,
    pub thumbnail_url: Option<String>,
    pub available_qualities: Vec<QualityOption>,
    pub available_formats: Vec<OutputFormat>,
    pub is_drm_protected: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SidecarIntegrityStatus {
    pub name: String,
    pub found: bool,
    pub sha256: Option<String>,
    pub version: Option<String>,
}
