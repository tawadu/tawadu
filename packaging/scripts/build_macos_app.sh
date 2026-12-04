#!/bin/sh
# packaging/scripts/build_macos_app.sh
# Build a macOS .app bundle from the release binary.
# Run from the repo root: sh packaging/scripts/build_macos_app.sh
# Requires: a release build (cargo build --release -p tawadu-app).
set -euo pipefail

APP=tawadu-app
VERSION=$(grep -m1 '^version' Cargo.toml | cut -d'"' -f2)
RELEASE=target/release
DIST=dist/$APP.app

mkdir -p "$DIST/Contents/MacOS" "$DIST/Contents/Resources"

# 1. Release binary
cp "$RELEASE/$APP" "$DIST/Contents/MacOS/$APP"

# 2. Bundled assets (fonts + licences; cities.db is compiled in / embedded)
cp -r assets/fonts "$DIST/Contents/Resources/"
cp -r assets/licenses "$DIST/Contents/Resources/"

# 3. Info.plist
cp packaging/templates/Info.plist "$DIST/Contents/Info.plist"

echo "macOS .app created at: $DIST"

# Optional: notarise (requires Developer ID + Apple account — user decision)
echo "To notarise: xcrun notarytool submit ... ; stapler staple after notarisation."
