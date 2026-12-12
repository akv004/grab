//! Global keyboard shortcut management
//!
//! Owns the global-shortcut plugin handler and re-registration so the user
//! can rebind shortcuts at runtime from the Settings UI.

use crate::commands;
use crate::error::{GrabError, GrabResult};
use crate::preferences::PreferencesStore;
use crate::types::ShortcutConfig;
use tauri::{AppHandle, Manager};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut, ShortcutState};

/// Build the global-shortcut plugin with the dispatch handler.
///
/// The handler re-parses the current preferences on every keypress so that
/// re-binding via `apply_shortcuts` takes effect immediately.
pub fn build_plugin() -> tauri::plugin::TauriPlugin<tauri::Wry> {
    tauri_plugin_global_shortcut::Builder::new()
        .with_handler(|app, shortcut, event| {
            if event.state() != ShortcutState::Pressed {
                return;
            }
            let prefs = app.state::<PreferencesStore>().get();

            if parses_to(&prefs.shortcuts.full_screen, shortcut) {
                let handle = app.clone();
                tauri::async_runtime::spawn(async move {
                    if let Err(e) = commands::trigger_capture_full_screen(&handle).await {
                        eprintln!("Full screen capture failed: {}", e);
                    }
                });
            } else if parses_to(&prefs.shortcuts.region, shortcut) {
                if let Some(window) = app.get_webview_window("overlay") {
                    window.show().ok();
                    window.set_focus().ok();
                }
            } else if parses_to(&prefs.shortcuts.window, shortcut) {
                let handle = app.clone();
                tauri::async_runtime::spawn(async move {
                    if let Err(e) = commands::trigger_capture_window(&handle).await {
                        eprintln!("Window capture failed: {}", e);
                    }
                });
            } else if let Some(number) = screen_number(&prefs.shortcuts, shortcut) {
                let handle = app.clone();
                tauri::async_runtime::spawn(async move {
                    if let Err(e) = commands::trigger_capture_screen(&handle, number).await {
                        eprintln!("Screen {} capture failed: {}", number, e);
                    }
                });
            }
        })
        .build()
}

fn parses_to(spec: &str, pressed: &Shortcut) -> bool {
    spec.parse::<Shortcut>().map(|s| &s == pressed).unwrap_or(false)
}

/// Which screen (1-based) the pressed combo is bound to, if any.
fn screen_number(cfg: &ShortcutConfig, pressed: &Shortcut) -> Option<usize> {
    [&cfg.screen1, &cfg.screen2]
        .iter()
        .position(|spec| parses_to(spec, pressed))
        .map(|i| i + 1)
}

fn bindings(cfg: &ShortcutConfig) -> [(&'static str, &str); 5] {
    [
        ("Full Screen", &cfg.full_screen),
        ("Region", &cfg.region),
        ("Window", &cfg.window),
        ("Screen 1", &cfg.screen1),
        ("Screen 2", &cfg.screen2),
    ]
}

/// Unregister all global shortcuts and re-register from current preferences.
///
/// Returns InvalidRequest if any combo fails to parse, or if the OS refuses
/// to register the combo (another app owns it).
pub fn apply_shortcuts(app: &AppHandle) -> GrabResult<()> {
    let prefs = app.state::<PreferencesStore>().get();
    apply_from_config(app, &prefs.shortcuts)
}

/// Same as `apply_shortcuts` but takes an explicit config (used before saving
/// to validate without mutating preferences).
pub fn apply_from_config(app: &AppHandle, cfg: &ShortcutConfig) -> GrabResult<()> {
    let parsed = bindings(cfg)
        .into_iter()
        .map(|(label, spec)| parse_or_err(label, spec).map(|shortcut| (label, spec, shortcut)))
        .collect::<GrabResult<Vec<_>>>()?;

    let _ = app.global_shortcut().unregister_all();

    let mut failures = Vec::new();
    for (label, spec, shortcut) in parsed {
        if let Err(e) = app.global_shortcut().register(shortcut) {
            failures.push(format!("{} ({}): {}", label, spec, e));
        }
    }
    if failures.is_empty() {
        Ok(())
    } else {
        Err(GrabError::InvalidRequest(format!(
            "Could not register shortcut(s) — another app may own them: {}",
            failures.join("; ")
        )))
    }
}

fn parse_or_err(label: &str, spec: &str) -> GrabResult<Shortcut> {
    spec.parse::<Shortcut>().map_err(|e| {
        GrabError::InvalidRequest(format!("{} shortcut '{}' is invalid: {}", label, spec, e))
    })
}
