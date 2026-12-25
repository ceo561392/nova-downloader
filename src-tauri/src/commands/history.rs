use std::sync::Arc;
use tauri::State;

use crate::database::connection::Database;
use crate::error::AppResult;
use crate::models::download::{DashboardStats, HistoryItem};

#[tauri::command]
pub async fn list_history(
    db: State<'_, Arc<Database>>,
    search: Option<String>,
) -> AppResult<Vec<HistoryItem>> {
    db.list_history(search.as_deref())
}

#[tauri::command]
pub async fn delete_history_item(db: State<'_, Arc<Database>>, id: String) -> AppResult<()> {
    db.delete_history_item(&id)
}

#[tauri::command]
pub async fn clear_history(db: State<'_, Arc<Database>>) -> AppResult<()> {
    db.clear_history()
}

#[tauri::command]
pub async fn get_dashboard_stats(db: State<'_, Arc<Database>>) -> AppResult<DashboardStats> {
    db.get_dashboard_stats()
}
