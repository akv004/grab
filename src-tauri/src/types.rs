//! Shared types and data structures for Grab
//!
//! These types mirror the TypeScript types from the original Electron app.

use serde::{Deserialize, Serialize};

/// Supported capture modes
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "kebab-case")]
pub enum CaptureMode {
    FullScreen,
    Display,
    Window,
    Region,
}

impl Default for CaptureMode {
    fn default() -> Self {
        CaptureMode::FullScreen
    }
}

/// Region bounds for capture
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RegionBounds {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
}

/// Request to initiate a capture
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CaptureRequest {
    pub mode: CaptureMode,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub window_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub region: Option<RegionBounds>,
    #[serde(default)]
    pub copy_to_clipboard: bool,
    #[serde(default = "default_true")]
    pub save_to_disk: bool,
}

fn default_true() -> bool {
    true
}

/// Metadata accompanying a capture result
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CaptureMetadata {
    pub mode: CaptureMode,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub window_id: Option<String>,
    pub bounds: RegionBounds,
    pub timestamp: String,
    pub scale_factor: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub file_name: Option<String>,
}

/// Result of a capture operation
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CaptureResult {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub file_path: Option<String>,
    pub metadata: CaptureMetadata,
    pub copied_to_clipboard: bool,
}

/// Display/source information for capture
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CaptureSource {
    pub id: String,
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub thumbnail: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub app_icon: Option<String>,
}

/// Keyboard shortcut configuration
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ShortcutConfig {
    pub full_screen: String,
    pub region: String,
    pub window: String,
    /// Screens are counted left to right; see `capture::capture_screen_number`.
    #[serde(default = "default_screen1_shortcut")]
    pub screen1: String,
    #[serde(default = "default_screen2_shortcut")]
    pub screen2: String,
}

fn default_screen1_shortcut() -> String {
    "Alt+Shift+1".to_string()
}

fn default_screen2_shortcut() -> String {
    "Alt+Shift+2".to_string()
}

impl Default for ShortcutConfig {
    fn default() -> Self {
        ShortcutConfig {
            full_screen: "CommandOrControl+Shift+1".to_string(),
            region: "CommandOrControl+Shift+2".to_string(),
            window: "CommandOrControl+Shift+3".to_string(),
            screen1: default_screen1_shortcut(),
            screen2: default_screen2_shortcut(),
        }
    }
}

/// User preferences for capture behavior
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CapturePreferences {
    pub output_folder: String,
    pub copy_to_clipboard: bool,
    pub save_to_disk: bool,
    pub default_mode: CaptureMode,
    pub naming_template: String,
    pub shortcuts: ShortcutConfig,
    #[serde(default)]
    pub open_editor_after_capture: bool,
    #[serde(default)]
    pub hide_editor_during_capture: bool,
    #[serde(default = "default_true")]
    pub show_notifications: bool,
}

impl Default for CapturePreferences {
    fn default() -> Self {
        CapturePreferences {
            output_folder: String::new(), // Will be set to default on init
            copy_to_clipboard: true,
            save_to_disk: true,
            default_mode: CaptureMode::FullScreen,
            naming_template: "grab-{date}-{time}-{mode}".to_string(),
            shortcuts: ShortcutConfig::default(),
            open_editor_after_capture: false,
            hide_editor_during_capture: false,
            show_notifications: true,
        }
    }
}

/// History item for tracking recent captures
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HistoryItem {
    pub id: String,
    pub file_path: String,
    pub timestamp: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub thumbnail: Option<String>,
}

/// Capture error codes
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum CaptureErrorCode {
    PermissionDenied,
    SourceNotFound,
    CaptureFailed,
    ExportFailed,
    ClipboardFailed,
    InvalidRequest,
    Cancelled,
}

/// Capture error with code and message
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CaptureError {
    pub code: CaptureErrorCode,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub details: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A preferences.json written before the per-screen shortcuts existed must
    /// load with the user's bindings intact, not fall back to all defaults.
    #[test]
    fn preferences_without_screen_shortcuts_keep_existing_bindings() {
        let saved = r#"{
            "outputFolder": "/tmp/captures",
            "copyToClipboard": false,
            "saveToDisk": true,
            "defaultMode": "full-screen",
            "namingTemplate": "grab-{date}-{time}-{mode}",
            "shortcuts": {
                "fullScreen": "CommandOrControl+Shift+9",
                "region": "CommandOrControl+Shift+2",
                "window": "F8"
            },
            "openEditorAfterCapture": false,
            "hideEditorDuringCapture": false,
            "showNotifications": true
        }"#;

        let prefs: CapturePreferences = serde_json::from_str(saved).unwrap();

        assert_eq!(prefs.output_folder, "/tmp/captures");
        assert!(!prefs.copy_to_clipboard);
        assert_eq!(prefs.shortcuts.full_screen, "CommandOrControl+Shift+9");
        assert_eq!(prefs.shortcuts.window, "F8");
        assert_eq!(prefs.shortcuts.screen1, "Alt+Shift+1");
        assert_eq!(prefs.shortcuts.screen2, "Alt+Shift+2");
    }

    #[test]
    fn screen_shortcuts_round_trip_as_camel_case() {
        let mut cfg = ShortcutConfig::default();
        cfg.screen2 = "F9".to_string();

        let json = serde_json::to_value(&cfg).unwrap();
        assert_eq!(json["screen1"], "Alt+Shift+1");
        assert_eq!(json["screen2"], "F9");
        assert_eq!(serde_json::from_value::<ShortcutConfig>(json).unwrap(), cfg);
    }
}
