//! Grab - Screen Capture Application
//! Rust backend with Tauri
//!
//! Migrated from Electron to Tauri for better performance and smaller bundle size.

mod capture;
mod commands;
mod error;
mod history;
mod preferences;
mod shortcuts;
mod tray;
mod types;

use tauri::{Manager, RunEvent};
use tauri_plugin_global_shortcut::GlobalShortcutExt;

/// Configure and run the Tauri application
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let app = tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_clipboard_manager::init())
        .plugin(tauri_plugin_notification::init())
        .plugin(shortcuts::build_plugin())
        .plugin(tauri_plugin_os::init())
        .plugin(tauri_plugin_drag::init())
        .setup(|app| {
            // Initialize preferences
            let preferences = preferences::PreferencesStore::new(app.handle())?;

            // Initialize history
            let history_store = history::HistoryStore::new(app.handle())?;

            // Store state
            app.manage(preferences);
            app.manage(history_store);

            // Setup system tray
            tray::setup_tray(app.handle())?;

            // Register global shortcuts from current preferences
            if let Err(e) = shortcuts::apply_shortcuts(&app.handle().clone()) {
                eprintln!("Warning: failed to register global shortcuts: {}", e);
            }

            // Window visibility controlled by tauri.conf.json

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            // Capture commands
            commands::capture_full_screen,
            commands::capture_region,
            commands::capture_window,
            commands::get_screen_sources,
            commands::get_window_sources,
            // History commands
            commands::get_history,
            commands::remove_from_history,
            commands::scan_directory,
            // Preferences commands
            commands::get_preferences,
            commands::set_preferences,
            commands::update_shortcuts,
            commands::get_output_folder,
            commands::browse_folder,
            // Region capture
            commands::capture_screen_preview,
            commands::capture_region_from_preview,
            // File operations
            commands::save_image,
            commands::copy_to_clipboard,
            commands::copy_path_to_clipboard,
            commands::get_drag_icon_path,
            commands::delete_screenshot,
            commands::reveal_in_folder,
            commands::export_capture,
        ])
        .build(tauri::generate_context!())
        .expect("Error while building Tauri application");

    app.run(|app_handle, event| {
        match event {
            RunEvent::ExitRequested { .. } => {
                // Cleanup before exit
                if let Err(e) = cleanup_shortcuts(app_handle) {
                    eprintln!("Error cleaning up shortcuts: {}", e);
                }
            }
            _ => {}
        }
    });
}

/// Cleanup shortcuts on exit
fn cleanup_shortcuts(app_handle: &tauri::AppHandle) -> Result<(), Box<dyn std::error::Error>> {
    app_handle.global_shortcut().unregister_all()?;
    Ok(())
}
