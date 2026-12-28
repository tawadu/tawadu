#!/bin/sh
# packaging/scripts/build_linux_tarball.sh
# Build the Linux release archive from the release binary:
#   dist/tawadu-<version>-linux-x64.tar.gz
#
# Usage:
#   sh packaging/scripts/build_linux_tarball.sh [VERSION] [TARGET_TRIPLE]
#
#   VERSION        defaults to the tawadu-app version from `cargo metadata`
#                  (workspace truth; needs the pinned toolchain only then).
#   TARGET_TRIPLE  optional, or TAWADU_TARGET: read
#                  target/<triple>/release/tawadu-app instead of
#                  target/release/tawadu-app.
#
# Requires: a release build (cargo build --release --locked -p tawadu-app).
# Run from anywhere: sh packaging/scripts/build_linux_tarball.sh 0.2.0
#
# Archive layout (relocatable, run ./tawadu-app from the extracted folder):
#   tawadu-<version>-linux-x64/
#     tawadu-app     release binary (fonts, athkar, voice packs are embedded)
#     cities.db      the one runtime asset the app reads beside the exe
#     LICENSE
#     licenses/      per-asset attribution (Settings -> Credits)
#     tawadu.desktop app-menu entry (Exec=tawadu, Icon=tawadu)
#     tawadu.svg     the niche mark from design/logo-mark-green.svg
set -eu

ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/../.." && pwd)
cd "$ROOT"

APP=tawadu-app
VERSION=${1:-${TAWADU_VERSION:-}}
TARGET=${2:-${TAWADU_TARGET:-}}

if [ -z "$VERSION" ]; then
  VERSION=$(cargo metadata --no-deps --format-version 1 \
    | python3 -c 'import json,sys; pkgs=json.load(sys.stdin)["packages"]; print(next(p["version"] for p in pkgs if p["name"]=="tawadu-app"))')
fi
if [ -z "$VERSION" ]; then
  echo "ERROR: could not determine the tawadu-app version (pass VERSION or run where cargo metadata works)" >&2
  exit 1
fi
case "$VERSION" in
  *[!0-9A-Za-z.+-]*)
    echo "ERROR: unexpected version '$VERSION' (expected something like 0.2.0)" >&2
    exit 1
    ;;
esac

# The artifact is named linux-x64: only the x86_64 build is packaged here.
# TARGET, when given, only selects which build directory the binary comes from.
ARCH_TAG=linux-x64
case "$TARGET" in
  ''|x86_64*) ;;
  *)
    echo "ERROR: target '$TARGET' is not x86_64; this script names its artifact $ARCH_TAG" >&2
    exit 1
    ;;
esac

if [ -n "$TARGET" ]; then
  BIN="$ROOT/target/$TARGET/release/$APP"
else
  BIN="$ROOT/target/release/$APP"
fi
if [ ! -x "$BIN" ]; then
  echo "ERROR: $BIN not found or not executable — run: cargo build --release --locked -p tawadu-app${TARGET:+ --target $TARGET}" >&2
  exit 1
fi

for required in assets/cities.db LICENSE packaging/linux/tawadu.desktop packaging/linux/tawadu.svg; do
  if [ ! -e "$ROOT/$required" ]; then
    echo "ERROR: $required is missing from the repo" >&2
    exit 1
  fi
done
if [ ! -d "$ROOT/assets/licenses" ]; then
  echo "ERROR: assets/licenses is missing from the repo" >&2
  exit 1
fi

DIST="$ROOT/dist"
STAGE_NAME="tawadu-$VERSION-$ARCH_TAG"
STAGE="$DIST/$STAGE_NAME"
TARBALL="$DIST/$STAGE_NAME.tar.gz"

mkdir -p "$DIST"
rm -rf "$STAGE" "$TARBALL"
mkdir -p "$STAGE"

# 1. Release binary
cp "$BIN" "$STAGE/$APP"
chmod 755 "$STAGE/$APP"

# 2. Bundled assets. Fonts/athkar/voice packs are embedded in the binary;
#    cities.db is a RUNTIME asset the app loads beside the exe (city_db_path).
cp "$ROOT/assets/cities.db" "$STAGE/cities.db"

# 3. Licence + per-asset attribution (shown in Settings -> Credits).
cp "$ROOT/LICENSE" "$STAGE/LICENSE"
cp -R "$ROOT/assets/licenses" "$STAGE/licenses"

# 4. Desktop integration: app-menu entry + icon.
cp "$ROOT/packaging/linux/tawadu.desktop" "$STAGE/tawadu.desktop"
cp "$ROOT/packaging/linux/tawadu.svg" "$STAGE/tawadu.svg"

# 5. Archive. GNU tar gets deterministic ordering/ownership/mtime; other tars
#    (BSD) use plain flags — the extracted tree is identical either way.
if tar --version 2>/dev/null | grep -q 'GNU tar'; then
  (cd "$DIST" && tar --sort=name --owner=0 --group=0 --numeric-owner \
    --mtime='UTC 2020-01-01' -czf "$TARBALL" "$STAGE_NAME")
else
  (cd "$DIST" && tar -czf "$TARBALL" "$STAGE_NAME")
fi
rm -rf "$STAGE"

if [ ! -f "$TARBALL" ]; then
  echo "ERROR: tar did not produce $TARBALL" >&2
  exit 1
fi

echo "Linux tarball created at: $TARBALL (version $VERSION)"
