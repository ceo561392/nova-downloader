use chrono::Utc;
use rusqlite::{params, Connection, OptionalExtension};
use std::path::Path;
use std::sync::Mutex;

use crate::database::migrations::run_migrations;
use crate::error::{AppError, AppResult};
use crate::models::download::{DashboardStats, DownloadItem, DownloadStatus, HistoryItem};
use crate::models::settings::AppSettings;
use crate::models::video::OutputFormat;

pub struct Database {
    conn: Mutex<Connection>,
}

impl Database {
    pub fn open(path: &Path) -> AppResult<Self> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let conn = Connection::open(path)?;
        run_migrations(&conn)?;
        Ok(Self {
            conn: Mutex::new(conn),
        })
    }

    pub fn open_in_memory() -> AppResult<Self> {
        let conn = Connection::open_in_memory()?;
        run_migrations(&conn)?;
        Ok(Self {
            conn: Mutex::new(conn),
        })
    }

    fn lock(&self) -> AppResult<std::sync::MutexGuard<'_, Connection>> {
        self.conn
            .lock()
            .map_err(|_| AppError::Internal("Database mutex poisoned".into()))
    }

    // --- Downloads ---

    pub fn has_active_duplicate(&self, url: &str, quality: &str, format: &OutputFormat) -> AppResult<bool> {
        let conn = self.lock()?;
        let count: i64 = conn.query_row(
            "SELECT COUNT(1) FROM downloads
             WHERE url = ?1 AND quality = ?2 AND format = ?3
             AND status IN ('queued', 'downloading', 'merging', 'paused')",
            params![url, quality, format.as_str()],
            |row| row.get(0),
        )?;
        Ok(count > 0)
    }

    pub fn insert_download(&self, item: &DownloadItem) -> AppResult<()> {
        let conn = self.lock()?;
        conn.execute(
            "INSERT INTO downloads (
                id, url, title, channel, thumbnail_url, quality, format_id, format,
                status, progress, speed_bytes_per_sec, eta_seconds, downloaded_bytes,
                total_bytes, output_dir, file_path, error_message, created_at, updated_at
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?18, ?19)",
            params![
                item.id,
                item.url,
                item.title,
                item.channel,
                item.thumbnail_url,
                item.quality,
                item.format_id,
                item.format.as_str(),
                item.status.as_str(),
                item.progress,
                item.speed_bytes_per_sec as i64,
                item.eta_seconds.map(|v| v as i64),
                item.downloaded_bytes as i64,
                item.total_bytes.map(|v| v as i64),
                item.output_dir,
                item.file_path,
                item.error_message,
                item.created_at,
                item.updated_at,
            ],
        )?;
        Ok(())
    }

    pub fn update_download_state(
        &self,
        id: &str,
        status: &DownloadStatus,
        progress: f64,
        speed: u64,
        eta: Option<u64>,
        downloaded: u64,
        total: Option<u64>,
        file_path: Option<&str>,
        error_message: Option<&str>,
    ) -> AppResult<()> {
        let conn = self.lock()?;
        let now = Utc::now().to_rfc3339();
        conn.execute(
            "UPDATE downloads SET
                status = ?2,
                progress = ?3,
                speed_bytes_per_sec = ?4,
                eta_seconds = ?5,
                downloaded_bytes = ?6,
                total_bytes = COALESCE(?7, total_bytes),
                file_path = COALESCE(?8, file_path),
                error_message = ?9,
                updated_at = ?10
             WHERE id = ?1",
            params![
                id,
                status.as_str(),
                progress,
                speed as i64,
                eta.map(|v| v as i64),
                downloaded as i64,
                total.map(|v| v as i64),
                file_path,
                error_message,
                now,
            ],
        )?;
        Ok(())
    }

    pub fn get_download(&self, id: &str) -> AppResult<Option<DownloadItem>> {
        let conn = self.lock()?;
        let item = conn
            .query_row(
                "SELECT id, url, title, channel, thumbnail_url, quality, format_id, format,
                        status, progress, speed_bytes_per_sec, eta_seconds, downloaded_bytes,
                        total_bytes, output_dir, file_path, error_message, created_at, updated_at
                 FROM downloads WHERE id = ?1",
                params![id],
                Self::map_download_row,
            )
            .optional()?;
        Ok(item)
    }

    pub fn list_downloads(&self) -> AppResult<Vec<DownloadItem>> {
        let conn = self.lock()?;
        let mut stmt = conn.prepare(
            "SELECT id, url, title, channel, thumbnail_url, quality, format_id, format,
                    status, progress, speed_bytes_per_sec, eta_seconds, downloaded_bytes,
                    total_bytes, output_dir, file_path, error_message, created_at, updated_at
             FROM downloads ORDER BY created_at DESC",
        )?;
        let rows = stmt.query_map([], Self::map_download_row)?;
        let mut items = Vec::new();
        for row in rows {
            items.push(row?);
        }
        Ok(items)
    }

    pub fn delete_download(&self, id: &str) -> AppResult<()> {
        let conn = self.lock()?;
        conn.execute("DELETE FROM downloads WHERE id = ?1", params![id])?;
        Ok(())
    }

    /// Marks any interrupted `downloading` or `merging` jobs from a previous run as `paused`
    /// so the user can cleanly resume them after restart.
    pub fn recover_unfinished_downloads(&self) -> AppResult<usize> {
        let conn = self.lock()?;
        let now = Utc::now().to_rfc3339();
        let affected = conn.execute(
            "UPDATE downloads
             SET status = 'paused', speed_bytes_per_sec = 0, eta_seconds = NULL, updated_at = ?1
             WHERE status IN ('downloading', 'merging', 'queued')",
            params![now],
        )?;
        Ok(affected)
    }

    fn map_download_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<DownloadItem> {
        let fmt_str: String = row.get(7)?;
        let status_str: String = row.get(8)?;
        Ok(DownloadItem {
            id: row.get(0)?,
            url: row.get(1)?,
            title: row.get(2)?,
            channel: row.get(3)?,
            thumbnail_url: row.get(4)?,
            quality: row.get(5)?,
            format_id: row.get(6)?,
            format: OutputFormat::from_str_safe(&fmt_str),
            status: DownloadStatus::from_str_safe(&status_str),
            progress: row.get(9)?,
            speed_bytes_per_sec: row.get::<_, i64>(10)?.max(0) as u64,
            eta_seconds: row.get::<_, Option<i64>>(11)?.map(|v| v.max(0) as u64),
            downloaded_bytes: row.get::<_, i64>(12)?.max(0) as u64,
            total_bytes: row.get::<_, Option<i64>>(13)?.map(|v| v.max(0) as u64),
            output_dir: row.get(14)?,
            file_path: row.get(15)?,
            error_message: row.get(16)?,
            created_at: row.get(17)?,
            updated_at: row.get(18)?,
        })
    }

    // --- History ---

    pub fn insert_history(&self, item: &HistoryItem) -> AppResult<()> {
        let conn = self.lock()?;
        conn.execute(
            "INSERT OR REPLACE INTO history (
                id, url, title, channel, thumbnail_url, quality, format,
                file_size_bytes, file_path, completed_at
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
            params![
                item.id,
                item.url,
                item.title,
                item.channel,
                item.thumbnail_url,
                item.quality,
                item.format.as_str(),
                item.file_size_bytes as i64,
                item.file_path,
                item.completed_at,
            ],
        )?;
        Ok(())
    }

    pub fn list_history(&self, search: Option<&str>) -> AppResult<Vec<HistoryItem>> {
        let conn = self.lock()?;
        let mut items = Vec::new();
        if let Some(q) = search.map(str::trim).filter(|s| !s.is_empty()) {
            let pattern = format!("%{q}%");
            let mut stmt = conn.prepare(
                "SELECT id, url, title, channel, thumbnail_url, quality, format,
                        file_size_bytes, file_path, completed_at
                 FROM history
                 WHERE title LIKE ?1 OR channel LIKE ?1
                 ORDER BY completed_at DESC",
            )?;
            let rows = stmt.query_map(params![pattern], Self::map_history_row)?;
            for row in rows {
                items.push(row?);
            }
        } else {
            let mut stmt = conn.prepare(
                "SELECT id, url, title, channel, thumbnail_url, quality, format,
                        file_size_bytes, file_path, completed_at
                 FROM history
                 ORDER BY completed_at DESC",
            )?;
            let rows = stmt.query_map([], Self::map_history_row)?;
            for row in rows {
                items.push(row?);
            }
        }
        Ok(items)
    }

    pub fn delete_history_item(&self, id: &str) -> AppResult<()> {
        let conn = self.lock()?;
        conn.execute("DELETE FROM history WHERE id = ?1", params![id])?;
        Ok(())
    }

    pub fn clear_history(&self) -> AppResult<()> {
        let conn = self.lock()?;
        conn.execute("DELETE FROM history", [])?;
        Ok(())
    }

    fn map_history_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<HistoryItem> {
        let fmt_str: String = row.get(6)?;
        Ok(HistoryItem {
            id: row.get(0)?,
            url: row.get(1)?,
            title: row.get(2)?,
            channel: row.get(3)?,
            thumbnail_url: row.get(4)?,
            quality: row.get(5)?,
            format: OutputFormat::from_str_safe(&fmt_str),
            file_size_bytes: row.get::<_, i64>(7)?.max(0) as u64,
            file_path: row.get(8)?,
            completed_at: row.get(9)?,
        })
    }

    // --- Dashboard Stats ---

    pub fn get_dashboard_stats(&self) -> AppResult<DashboardStats> {
        let conn = self.lock()?;
        let active_downloads: i64 = conn.query_row(
            "SELECT COUNT(1) FROM downloads WHERE status IN ('queued', 'downloading', 'merging')",
            [],
            |r| r.get(0),
        )?;
        let completed_downloads: i64 = conn.query_row(
            "SELECT COUNT(1) FROM history",
            [],
            |r| r.get(0),
        )?;
        let total_downloaded_bytes: i64 = conn.query_row(
            "SELECT COALESCE(SUM(file_size_bytes), 0) FROM history",
            [],
            |r| r.get(0),
        )?;
        let non_completed_downloads: i64 = conn.query_row(
            "SELECT COUNT(1) FROM downloads WHERE status != 'completed'",
            [],
            |r| r.get(0),
        )?;

        Ok(DashboardStats {
            total_downloads: (completed_downloads + non_completed_downloads).max(0) as u64,
            active_downloads: active_downloads.max(0) as u64,
            completed_downloads: completed_downloads.max(0) as u64,
            total_downloaded_bytes: total_downloaded_bytes.max(0) as u64,
        })
    }

    // --- Settings ---

    pub fn get_settings(&self) -> AppResult<AppSettings> {
        let conn = self.lock()?;
        let json: Option<String> = conn
            .query_row(
                "SELECT value FROM settings WHERE key = 'app_settings'",
                [],
                |r| r.get(0),
            )
            .optional()?;

        match json {
            Some(raw) => Ok(serde_json::from_str(&raw).unwrap_or_default()),
            None => Ok(AppSettings::default()),
        }
    }

    pub fn save_settings(&self, settings: &AppSettings) -> AppResult<()> {
        let conn = self.lock()?;
        let serialized = serde_json::to_string(settings)?;
        conn.execute(
            "INSERT OR REPLACE INTO settings (key, value) VALUES ('app_settings', ?1)",
            params![serialized],
        )?;
        Ok(())
    }
}
