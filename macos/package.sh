#!/usr/bin/env bash
# Build a macOS .app bundle from the release binary and wrap it in a .dmg.
# Usage: macos/package.sh <version> <output.dmg>
set -euo pipefail

VERSION="${1#v}"
OUT="$2"
BIN=lasergraph-show-control
APP_NAME="LaserGraph Show Control"
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
WORK="$(mktemp -d)"
APP="$WORK/dmg/$APP_NAME.app"

mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources"
cp "$ROOT/target/release/$BIN" "$APP/Contents/MacOS/$BIN"
sed "s/@VERSION@/$VERSION/g" "$ROOT/macos/Info.plist" > "$APP/Contents/Info.plist"

# App icon: build an .icns from the 256 px PNG.
ICONSET="$WORK/AppIcon.iconset"
mkdir "$ICONSET"
for size in 16 32 128 256; do
  sips -z "$size" "$size" "$ROOT/assets/icon.png" --out "$ICONSET/icon_${size}x${size}.png" >/dev/null
  double=$((size * 2))
  if [ "$double" -le 256 ]; then
    sips -z "$double" "$double" "$ROOT/assets/icon.png" --out "$ICONSET/icon_${size}x${size}@2x.png" >/dev/null
  fi
done
iconutil -c icns "$ICONSET" -o "$APP/Contents/Resources/AppIcon.icns"

# Ad-hoc signature, required for arm64 binaries after bundling.
codesign --force --deep --sign - "$APP"

ln -s /Applications "$WORK/dmg/Applications"
hdiutil create -volname "$APP_NAME" -srcfolder "$WORK/dmg" -ov -format UDZO "$OUT"
