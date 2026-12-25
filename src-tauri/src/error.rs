use serde::Serialize;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum AppError {
    #[error("Invalid URL: {0}")]
    InvalidUrl(String),

    #[error("DRM-protected or restricted content is not supported")]
    DrmProtected,

    #[error("Duplicate download already exists in queue: {0}")]
    DuplicateDownload(String),

    #[error("Invalid input parameter: {0}")]
    InvalidInput(String),

    #[error("Sidecar binary not found or inaccessible: {0}")]
    SidecarMissing(String),

    #[error("Process execution failed: {0}")]
    ProcessFailed(String),

    #[error("Database error: {0}")]
    Database(#[from] rusqlite::Error),

    #[error("Filesystem error: {0}")]
    Io(#[from] std::io::Error),

    #[error("Serialization error: {0}")]
    Serde(#[from] serde_json::Error),

    #[error("Download item not found: {0}")]
    NotFound(String),

    #[error("Internal error: {0}")]
    Internal(String),
}

impl Serialize for AppError {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(&self.to_string())
    }
}

pub type AppResult<T> = Result<T, AppError>;
