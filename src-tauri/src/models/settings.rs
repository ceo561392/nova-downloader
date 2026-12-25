use serde::{Deserialize, Serialize};
use crate::models::video::OutputFormat;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum HardwareEncoder {
    Auto,
    Nvenc,
    Qsv,
    Amf,
    Cpu,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppSettings {
    pub default_download_dir: String,
    pub default_quality: String,
    pub default_format: OutputFormat,
    pub max_concurrent_downloads: u32,
    pub bandwidth_limit_kbps: u64,
    pub theme: String,
    pub language: String,
    pub hardware_acceleration: HardwareEncoder,
    pub clipboard_detection: bool,
    pub minimize_to_tray: bool,
}

impl Default for AppSettings {
    fn default() -> Self {
        let default_dir = dirs::download_dir()
            .or_else(dirs::home_dir)
            .map(|p| p.join("NovaDownloader").to_string_lossy().to_string())
            .unwrap_or_else(|| "Downloads".to_string());

        Self {
            default_download_dir: default_dir,
            default_quality: "1080p".to_string(),
            default_format: OutputFormat::Mp4,
            max_concurrent_downloads: 3,
            bandwidth_limit_kbps: 0,
            theme: "dark".to_string(),
            language: "th".to_string(),
            hardware_acceleration: HardwareEncoder::Auto,
            clipboard_detection: true,
            minimize_to_tray: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HardwareCapabilities {
    pub nvenc: bool,
    pub qsv: bool,
    pub amf: bool,
    pub recommended: HardwareEncoder,
}
