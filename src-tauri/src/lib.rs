pub mod commands;
pub mod database;
pub mod error;
pub mod models;
pub mod services;
pub mod utils;

use std::sync::Arc;
use tauri::menu::{Menu, MenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{Manager, WindowEvent};
use tracing::info;
use tracing_subscriber::EnvFilter;

use crate::database::connection::Database;
use crate::services::queue::DownloadQueueManager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| EnvFilter::new("nova_downloader_lib=info,tauri=warn")),
        )
        .init();

    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_clipboard_manager::init())
        .plugin(tauri_plugin_notification::init())
        .setup(|app| {
            let app_data_dir = app
                .path()
                .app_data_dir()
                .expect("failed to resolve app data directory");
            let db_path = app_data_dir.join("nova_downloader.db");

            let db = Arc::new(Database::open(&db_path).expect("failed to initialize SQLite database"));
            let recovered = db.recover_unfinished_downloads().unwrap_or(0);
            if recovered > 0 {
                info!(recovered, "Recovered unfinished downloads into paused state");
            }

            let settings = db.get_settings().unwrap_or_default();
            let queue = Arc::new(DownloadQueueManager::new(
                Arc::clone(&db),
                settings.max_concurrent_downloads,
            ));

            app.manage(Arc::clone(&db));
            app.manage(Arc::clone(&queue));

            // System Tray setup for background downloads
            let show_item = MenuItem::with_id(app, "show", "Show Nova Downloader", true, None::<&str>)?;
            let quit_item = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&show_item, &quit_item])?;

            let mut tray_builder = TrayIconBuilder::new()
                .menu(&menu)
                .tooltip("Nova Downloader")
                .on_menu_event(|app_handle, event| match event.id.as_ref() {
                    "show" => {
                        if let Some(window) = app_handle.get_webview_window("main") {
                            let _ = window.show();
                            let _ = window.set_focus();
                        }
                    }
                    "quit" => {
                        let queue_state = app_handle.state::<Arc<DownloadQueueManager>>().inner().clone();
                        let handle = app_handle.clone();
                        tauri::async_runtime::spawn(async move {
                            queue_state.shutdown_all().await;
                            handle.exit(0);
                        });
                    }
                    _ => {}
                })
                .on_tray_icon_event(|tray, event| {
                    if let TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    } = event
                    {
                        if let Some(window) = tray.app_handle().get_webview_window("main") {
                            let _ = window.show();
                            let _ = window.set_focus();
                        }
                    }
                });

            if let Some(icon) = app.default_window_icon().cloned() {
                tray_builder = tray_builder.icon(icon);
            }
            let _ = tray_builder.build(app)?;

            Ok(())
        })
        .on_window_event(|window, event| {
            if let WindowEvent::CloseRequested { api, .. } = event {
                let db = window.state::<Arc<Database>>();
                let minimize_to_tray = db
                    .get_settings()
                    .map(|s| s.minimize_to_tray)
                    .unwrap_or(true);

                if minimize_to_tray {
                    api.prevent_close();
                    let _ = window.hide();
                } else {
                    let queue = window.state::<Arc<DownloadQueueManager>>().inner().clone();
                    tauri::async_runtime::block_on(async move {
                        queue.shutdown_all().await;
                    });
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            commands::media::fetch_video_metadata,
            commands::media::verify_sidecar_integrity,
            commands::downloads::enqueue_download,
            commands::downloads::list_downloads,
            commands::downloads::pause_download,
            commands::downloads::resume_download,
            commands::downloads::cancel_download,
            commands::downloads::retry_download,
            commands::downloads::remove_download,
            commands::history::list_history,
            commands::history::delete_history_item,
            commands::history::clear_history,
            commands::history::get_dashboard_stats,
            commands::settings::get_settings,
            commands::settings::save_settings,
            commands::settings::check_for_updates,
            commands::converter::detect_hardware_encoders,
            commands::converter::convert_video,
            commands::converter::extract_audio,
            commands::converter::trim_video,
            commands::converter::convert_aspect_ratio,
            commands::converter::compress_video,
        ])
        .run(tauri::generate_context!())
        .expect("error while running Nova Downloader");
}
