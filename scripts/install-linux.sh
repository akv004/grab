#!/bin/bash
# Post-install setup for Linux: wrapper script + autostart entry.
#
# Why a wrapper: WebKitGTK on dual-GPU Linux systems crashes during EGL init
# unless software rendering is forced via env vars. These vars must be set in
# the parent process, before the binary loads its GL/EGL libraries — too
# late if set from inside main(). The wrapper sets them, then execs the binary.
#
# Run this once after installing the .deb:
#   sudo dpkg -i grab-screenshot_*_amd64.deb
#   ./scripts/install-linux.sh

set -e

WRAPPER="$HOME/.local/bin/grab-screenshot"
AUTOSTART="$HOME/.config/autostart/grab-screenshot.desktop"

mkdir -p "$(dirname "$WRAPPER")" "$(dirname "$AUTOSTART")"

cat > "$WRAPPER" <<'EOF'
#!/bin/bash
export LIBGL_ALWAYS_SOFTWARE=1
export __GLX_VENDOR_LIBRARY_NAME=mesa
export WEBKIT_DISABLE_COMPOSITING_MODE=1
export WEBKIT_DISABLE_DMABUF_RENDERER=1
exec /usr/bin/grab-screenshot "$@"
EOF
chmod +x "$WRAPPER"

cat > "$AUTOSTART" <<'EOF'
[Desktop Entry]
Type=Application
Name=Grab
Comment=Screen capture — start in tray
Exec=env LIBGL_ALWAYS_SOFTWARE=1 __GLX_VENDOR_LIBRARY_NAME=mesa WEBKIT_DISABLE_COMPOSITING_MODE=1 WEBKIT_DISABLE_DMABUF_RENDERER=1 /usr/bin/grab-screenshot
Icon=grab-screenshot
Terminal=false
StartupWMClass=grab-screenshot
X-GNOME-Autostart-enabled=true
NoDisplay=false
EOF

# Clean up old entries from the pre-rename "grab" package
OLD_WRAPPER="$HOME/.local/bin/grab"
OLD_AUTOSTART="$HOME/.config/autostart/grab.desktop"
if [ -f "$OLD_WRAPPER" ] && grep -q 'grab-screenshot\|/usr/bin/grab' "$OLD_WRAPPER" 2>/dev/null; then
    rm -f "$OLD_WRAPPER"
    echo "Removed old wrapper: $OLD_WRAPPER"
fi
if [ -f "$OLD_AUTOSTART" ] && grep -q '/usr/bin/grab' "$OLD_AUTOSTART" 2>/dev/null; then
    rm -f "$OLD_AUTOSTART"
    echo "Removed old autostart: $OLD_AUTOSTART"
fi

echo "Wrapper:    $WRAPPER"
echo "Autostart:  $AUTOSTART"
echo
echo "Done. The tray icon will appear on next login, or run 'grab-screenshot' now to test."
echo "GNOME users: ensure the AppIndicator extension is enabled (it is, by default, on Ubuntu)."
