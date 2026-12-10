#!/bin/sh
# femmeSoul installer for Linux: downloads the latest release, adds a menu entry and starts it.
#   curl -fsSL https://raw.githubusercontent.com/snake7071/code-or-puke/main/install.sh | sh
# Uninstall: turn off "Connected to Claude Code" in the settings, then
#   rm -r ~/.local/bin/femmesoul ~/.local/share/femmesoul ~/.local/share/applications/femmesoul.desktop
set -eu

REPO="${FEMMESOUL_REPO:-snake7071/code-or-puke}"
DATA="${XDG_DATA_HOME:-$HOME/.local/share}"
BIN_DIR="$HOME/.local/bin"
INSTALL_DIR="$DATA/femmesoul"
APP_DIR="$DATA/applications"
ICON_DIR="$DATA/icons/hicolor/128x128/apps"

case "$(uname -m)" in
  x86_64 | amd64) ;;
  *) echo "Only x86_64 builds are published for now. Build from source: https://github.com/$REPO" >&2; exit 1 ;;
esac

tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT

if [ -n "${FEMMESOUL_APPIMAGE:-}" ]; then
  cp "$FEMMESOUL_APPIMAGE" "$tmp/femmesoul.AppImage" # local file instead of downloading
else
  echo "Looking up the latest release of $REPO..."
  url=$(curl -fsSL "https://api.github.com/repos/$REPO/releases/latest" |
    grep -o '"browser_download_url": *"[^"]*\.AppImage"' | head -n1 | sed 's/.*"\(https[^"]*\)"/\1/')
  [ -n "$url" ] || { echo "No AppImage found in the latest release." >&2; exit 1; }
  echo "Downloading $url"
  curl -fL --progress-bar -o "$tmp/femmesoul.AppImage" "$url"
fi
chmod +x "$tmp/femmesoul.AppImage"

# Unpack once: works without FUSE and starts faster (Claude Code runs the hook a lot)
(cd "$tmp" && ./femmesoul.AppImage --appimage-extract >/dev/null)
mkdir -p "$INSTALL_DIR" "$BIN_DIR" "$APP_DIR" "$ICON_DIR"
rm -rf "$INSTALL_DIR/app"
mv "$tmp/squashfs-root" "$INSTALL_DIR/app"

# AppRun locates its files relative to itself, so a wrapper script instead of a symlink
printf '#!/bin/sh\nexec "%s/app/AppRun" "$@"\n' "$INSTALL_DIR" > "$BIN_DIR/femmesoul"
chmod +x "$BIN_DIR/femmesoul"
cp "$INSTALL_DIR/app/femmesoul.png" "$ICON_DIR/femmesoul.png" 2>/dev/null || true

cat > "$APP_DIR/femmesoul.desktop" <<EOF
[Desktop Entry]
Type=Application
Name=femmeSoul
Comment=A desktop companion for Claude Code
Exec=$BIN_DIR/femmesoul
Icon=femmesoul
Categories=Utility;
Terminal=false
EOF

echo "Installed to $INSTALL_DIR (command: $BIN_DIR/femmesoul)."
if [ -z "${FEMMESOUL_NO_START:-}" ]; then
  nohup "$BIN_DIR/femmesoul" >/dev/null 2>&1 &
  echo "femmeSoul is starting. On first start it connects itself to Claude Code; settings are in the tray icon."
fi
