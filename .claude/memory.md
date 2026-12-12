# grab — Project Memory

## Stack
- **Tauri 2** (Rust) backend in `src-tauri/`, **React + Vite + TS** UI in `src-ui/`
- Migrated from Electron. Old Electron tree (`src/main/`, `src/renderer/`, `src/shared/`) still in repo — **dead code, don't edit**. Mac MacBook commits sometimes still hit this old tree (e.g. `09a36dc`).
- Project status per global config: **maintenance mode**

## Linux runtime — critical gotcha
Release binary at `/usr/bin/grab` **crashes on startup** on dual-GPU systems (RTX 5090 box) with `libEGL warning: failed to create dri2 screen / EGL_NOT_INITIALIZED. Aborting...` unless these env vars are set **in the parent process before launch**:
```
LIBGL_ALWAYS_SOFTWARE=1
__GLX_VENDOR_LIBRARY_NAME=mesa
WEBKIT_DISABLE_COMPOSITING_MODE=1
WEBKIT_DISABLE_DMABUF_RENDERER=1
```
Setting them inside `lib.rs::run()` does **not work** — GL libs init before `main()`. The fix lives in two places:
- `scripts/dev.sh` exports them for `npm run dev`
- `scripts/install-linux.sh` writes a wrapper at `~/.local/bin/grab` and an autostart `.desktop` at `~/.config/autostart/grab.desktop`, both with env vars baked in

Tray icon registration depends on the binary not crashing — if there's no AppIndicator on D-Bus, that's why.

## Dev workflow
- `npm run dev` → calls `./scripts/dev.sh` (sets env vars + runs `cargo tauri dev`). Don't call `cargo tauri dev` directly.
- Release: `cargo tauri build --bundles deb` → `src-tauri/target/release/bundle/deb/grab_*_amd64.deb`
- Post-install on Linux: `sudo dpkg -i ... && ./scripts/install-linux.sh`

## Tray quirks
- `tauri.conf.json::trayIcon.iconPath` is **ignored** because `tray.rs::setup_tray()` builds via `TrayIconBuilder::new().icon(default_window_icon)` — the actual tray icon is `bundle.icon[0]` (`assets/icon.png`).
- Linux: `iconAsTemplate(false)` is mandatory or icon renders invisible.
- Ubuntu GNOME 24.04: `gnome-shell-extension-appindicator` must be enabled (default on Ubuntu).

## Data locations
- Screenshots: `~/Pictures/Grab Captures/` (overridable via UI)
- Preferences: `~/.local/share/com.akv004.grab-screenshot/preferences.json` — has `outputFolder` field
- History: `~/.local/share/com.akv004.grab-screenshot/history.json` — JSON array sorted **newest-first**, `[{id, filePath, timestamp}]`. Use this if tooling needs the latest screenshot.

## Package name collision
`Cargo.toml::package.name = "grab"` and `tauri.conf.json::productName = "grab"` collide with Ubuntu's `grab 3.0.1-3build1` system package. `dpkg -i` warns about a downgrade and `apt upgrade` may try to revert. **Pending rename:** `grab-screenshot` in both files.

## Window startup
`tauri.conf.json::app.windows[0].visible = false` — main window starts hidden. App is tray-only by default; click tray to open editor. Good for autostart.

## Capture pipeline
- Three modes: full-screen (primary monitor), region, window — bound to global shortcuts (`Ctrl+Shift+1/2/3`).
- Per-screen capture (2026-12-11): `Alt+Shift+1` / `Alt+Shift+2` grab screen 1 / 2, numbered left to right by x position (`capture::ordered_monitors`), not xcap order. Tray "Display N" uses the same order. `Ctrl+Alt+1/2` was rejected as the default because Tilix uses it for session switching.
- New `ShortcutConfig` fields need `#[serde(default = ...)]`, or an older `preferences.json` fails to parse and every setting resets to defaults (guarded by a test in `types.rs`).
- Region capture (in this session reworked): hide window → capture full virtual desktop → show window as fullscreen overlay → user drags selection → crop from preview, save.
- Save → emit events → optional clipboard write → optional notification. See `[PERF]` eprintln in `commands.rs` for breakdown.

## Share-to-CLI features (added in commit `a939b31`)
- **Editor "Path" button** → `copy_path_to_clipboard` writes file path as text (paste into terminal/Claude Code).
- **Sidebar copy button** (hover-reveal) → copies **image** to clipboard.
- **Sidebar drag-out** (HTML5 dragstart → `startDrag` from `@crabnebula/tauri-plugin-drag`) → drop file into Slack, browser, file manager.
