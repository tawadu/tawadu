#!/bin/sh
# packaging/scripts/build_macos_app.sh
# Build a macOS .app bundle from the release binary.
# Run from anywhere: sh packaging/scripts/build_macos_app.sh
# Requires: a release build (cargo build --release --locked -p tawadu-app) and
# the pinned toolchain from rust-toolchain.toml (for `cargo metadata`).
set -eu

ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/../.." && pwd)
cd "$ROOT"

APP=tawadu-app
RELEASE=target/release
DIST="dist/$APP.app"
ICON_NAME=AppIcon
# Icon source: a square PNG/SVG. Override with TAWADU_ICON_SRC=<path>.
ICON_SRC=${TAWADU_ICON_SRC:-design/logo-mark.svg}

# Version from `cargo metadata` (workspace truth) — never a grep on Cargo.toml.
VERSION=$(cargo metadata --no-deps --format-version 1 \
  | python3 -c 'import json,sys; pkgs=json.load(sys.stdin)["packages"]; print(next(p["version"] for p in pkgs if p["name"]=="tawadu-app"))')
if [ -z "$VERSION" ]; then
  echo "ERROR: could not read the tawadu-app version from cargo metadata" >&2
  exit 1
fi

if [ ! -x "$RELEASE/$APP" ]; then
  echo "ERROR: $RELEASE/$APP not found — run: cargo build --release --locked -p tawadu-app" >&2
  exit 1
fi

rm -rf "$DIST"
mkdir -p "$DIST/Contents/MacOS" "$DIST/Contents/Resources"

# 1. Release binary
cp "$RELEASE/$APP" "$DIST/Contents/MacOS/$APP"

# 2. Bundled assets. Fonts/licences are embedded in the binary, but cities.db is a
#    RUNTIME asset the app loads beside the exe (city_db_path) — ship it in
#    Contents/MacOS so the installed .app can resolve it.
cp -r assets/fonts "$DIST/Contents/Resources/"
cp -r assets/licenses "$DIST/Contents/Resources/"
cp assets/cities.db "$DIST/Contents/MacOS/cities.db"

# 3. Info.plist from the template, with the __VERSION__ placeholders replaced
#    (the template carries no real version — sed avoids BSD/GNU -i differences).
PLIST="$DIST/Contents/Info.plist"
sed "s/__VERSION__/$VERSION/g" packaging/templates/Info.plist > "$PLIST"

# 4. AppIcon.icns: rendered from a source PNG/SVG when a rasteriser is
#    available (rsvg-convert, ImageMagick, inkscape) plus sips/iconutil. When
#    no icon can be produced, the CFBundleIconFile key is dropped instead of
#    pointing at a missing file (Finder would show a blank icon).
make_icns() {
  src=$1
  out=$2
  [ -f "$src" ] || return 1
  command -v sips >/dev/null 2>&1 || return 1
  command -v iconutil >/dev/null 2>&1 || return 1
  tmp=$(mktemp -d)
  iconset="$tmp/AppIcon.iconset"
  mkdir -p "$iconset"
  png="$tmp/icon-1024.png"
  case "$src" in
    *.svg)
      if command -v rsvg-convert >/dev/null 2>&1; then
        rsvg-convert -w 1024 -h 1024 "$src" -o "$png" >/dev/null 2>&1
      elif command -v magick >/dev/null 2>&1; then
        magick -background none -density 384 "$src" -resize 1024x1024 "$png" >/dev/null 2>&1
      elif command -v inkscape >/dev/null 2>&1; then
        inkscape "$src" --export-type=png --export-width=1024 --export-filename="$png" >/dev/null 2>&1
      else
        rm -rf "$tmp"
        return 1
      fi
      ;;
    *)
      cp "$src" "$png" || { rm -rf "$tmp"; return 1; }
      ;;
  esac
  [ -f "$png" ] || { rm -rf "$tmp"; return 1; }
  for size in 16 32 128 256 512; do
    double=$((size * 2))
    sips -z "$size" "$size" "$png" --out "$iconset/icon_${size}x${size}.png" >/dev/null 2>&1 || { rm -rf "$tmp"; return 1; }
    sips -z "$double" "$double" "$png" --out "$iconset/icon_${size}x${size}@2x.png" >/dev/null 2>&1 || { rm -rf "$tmp"; return 1; }
  done
  iconutil -c icns "$iconset" -o "$out" >/dev/null 2>&1 || { rm -rf "$tmp"; return 1; }
  rm -rf "$tmp"
  return 0
}

if make_icns "$ICON_SRC" "$DIST/Contents/Resources/$ICON_NAME.icns"; then
  echo "icon: $ICON_NAME.icns generated from $ICON_SRC"
else
  echo "icon: no icon produced (no source image or conversion tool) — dropping CFBundleIconFile"
  grep -v -e '<key>CFBundleIconFile</key>' -e '<string>AppIcon</string>' "$PLIST" > "$PLIST.tmp"
  mv "$PLIST.tmp" "$PLIST"
fi

if command -v plutil >/dev/null 2>&1; then
  plutil -lint "$PLIST" >/dev/null
fi

# 5. Ad-hoc signature: no Developer ID needed for local runs, but an unsigned
#    bundle is refused by Gatekeeper once quarantined. Replace `-` with a
#    Developer ID for a notarised release.
if command -v codesign >/dev/null 2>&1; then
  codesign --force --deep --sign - "$DIST"
  echo "codesign: ad-hoc signed ($DIST)"
else
  echo "codesign not available — bundle left unsigned" >&2
fi

echo "macOS .app created at: $DIST (version $VERSION)"

# Optional: notarise (requires Developer ID + Apple account — user decision)
echo "To notarise: xcrun notarytool submit ... ; stapler staple after notarisation."
