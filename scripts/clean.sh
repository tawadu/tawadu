#!/bin/sh
# scripts/clean.sh — remove Tawadu build residue. DRY RUN by default.
#
# Usage:
#   scripts/clean.sh            # list what would be removed, delete nothing
#   scripts/clean.sh --apply    # actually delete (alias: --yes, -y)
#
# Only these paths are ever touched (all gitignored, regenerable):
#   dist/            release installers + portable zips (packaging/build_windows.ps1)
#   packaging/stage/ portable staging dir
#   artifacts/       internal build outputs / session residue
#   scratch/bench_*  benchmark logs + throwaway profiles (scripts/bench_*.py)
#
# Safe to run from any cwd; targets resolve against the repo root.
set -eu

ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)

apply=0
for arg in "$@"; do
  case "$arg" in
    --apply|--yes|-y) apply=1 ;;
    -h|--help)
      echo "usage: scripts/clean.sh [--apply|--yes]   (dry run unless --apply)"
      exit 0
      ;;
    *)
      echo "clean.sh: unknown argument: $arg" >&2
      echo "usage: scripts/clean.sh [--apply|--yes]" >&2
      exit 2
      ;;
  esac
done

# Collect existing targets: the three fixed dirs, then scratch/bench_*.
targets=""
add_target() {
  [ -e "$1" ] || return 0
  # Never allow a target that resolves outside the repo root.
  case "$1" in
    "$ROOT"/*) ;;
    *) echo "clean.sh: refusing path outside repo: $1" >&2; return 0 ;;
  esac
  targets="$targets$1
"
}

add_target "$ROOT/dist"
add_target "$ROOT/packaging/stage"
add_target "$ROOT/artifacts"
for f in "$ROOT"/scratch/bench_*; do
  [ -e "$f" ] || continue
  add_target "$f"
done

if [ -z "$targets" ]; then
  echo "nothing to clean (no dist/, packaging/stage/, artifacts/ or scratch/bench_*)"
  exit 0
fi

printf '%s' "$targets" | while IFS= read -r path; do
  [ -n "$path" ] || continue
  rel=${path#"$ROOT"/}
  if [ "$apply" -eq 1 ]; then
    rm -rf -- "$path"
    echo "removed  $rel"
  else
    echo "would remove  $rel"
  fi
done
count=$(printf '%s' "$targets" | grep -c . || true)

if [ "$apply" -eq 1 ]; then
  echo "clean: removed $count path(s)"
else
  echo "clean: dry run — $count path(s) listed, nothing deleted. Re-run with --apply to delete."
fi
