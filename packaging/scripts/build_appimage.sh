#!/bin/sh
# packaging/scripts/build_appimage.sh
# Build a Linux AppImage from the release binary.
# Run from the repo root: sh packaging/scripts/build_appimage.sh
# Requires: a release build (cargo build --release -p tawadu-app) and linuxdeploy
# (the Linux AppImage tool, not the Qt variant).
set -euo pipefail

APP=tawadu-app
VERSION=$(grep -m1 '^version' Cargo.toml | cut -d'"' -f2)
RELEASE=target/release
DIST=dist/$APP-$VERSION-x86_64

mkdir -p "$DIST/assets"

# 1. Release binary
cp "$RELEASE/$APP" "$DIST/"

# 2. Bundled assets
cp -r assets/fonts assets/licenses "$DIST/assets/"

# 3. linuxdeploy (AppImage)
if ! command -v linuxdeploy &> /dev/null; then
    echo "ERROR: linuxdeploy not found. See https://github.com/linuxdeploy/linuxdeploy"
    exit 1
fi

linuxdeploy --appdir "$DIST" --output appimage

echo "AppImage built in dist/"
