#requires -Version 5.1
<#
.SYNOPSIS
  Build the Tawadu Windows installer (NSIS) + a portable zip from the release binary.

.DESCRIPTION
  - cargo build --release --locked --bin tawadu-app
  - reads the version via `cargo metadata` (workspace truth, no regex on Cargo.toml)
  - runs makensis -> dist\tawadu-<ver>-windows-x64-setup.exe
  - stages {exe, cities.db, LICENSE, assets/licenses\} in dist\stage and zips it ->
    dist\tawadu-<ver>-windows-x64.zip (stage dir is removed afterwards)

  Requires NSIS 3.x (makensis) on PATH, or the standard install location.
  Run from anywhere:
    powershell -ExecutionPolicy Bypass -File packaging\build_windows.ps1

.NOTES
  Build artifacts land in dist/ (gitignored). The GitHub Release carries the
  installer + portable zip + the macOS and Linux archives + one SHA256SUMS.
  macOS has its own script (packaging/scripts/build_macos_app.sh) and Linux
  its own (packaging/scripts/build_linux_tarball.sh); see packaging/README.md.
#>
$ErrorActionPreference = "Stop"

$root = Split-Path -Parent $PSScriptRoot          # repo root
$manifest = Join-Path $root "Cargo.toml"

# --- Version: `cargo metadata`, never a regex on Cargo.toml -------------------
# Workspace members inherit `version.workspace = true`, and package tables can
# carry other top-level `version =` lines; cargo's resolved metadata is the
# single source of truth. --no-deps: no resolution/network needed.
$metaJson = & cargo metadata --no-deps --format-version 1 --manifest-path $manifest
if ($LASTEXITCODE -ne 0) { throw "cargo metadata failed (exit $LASTEXITCODE)" }
$meta = $metaJson | ConvertFrom-Json

$versions = @($meta.packages | ForEach-Object { $_.version } | Sort-Object -Unique)
if ($versions.Count -ne 1) {
  throw "Workspace packages disagree on a version: $($versions -join ', ')"
}
$version = $versions[0]
if ($version -notmatch '^\d+\.\d+\.\d+$') {
  throw "Unexpected version '$version' from cargo metadata (expected x.y.z)"
}

$dist = Join-Path $root "dist"
New-Item -ItemType Directory -Force -Path $dist | Out-Null

$exe     = Join-Path $root "target\release\tawadu-app.exe"
$cities  = Join-Path $root "assets\cities.db"
$licDir  = Join-Path $root "assets\licenses"

if (-not (Test-Path $cities)) { throw "cities.db missing: $cities" }
if (-not (Test-Path $licDir)) { throw "licenses dir missing: $licDir" }

# Resolve makensis (PATH or the standard NSIS install).
$makensis = (Get-Command makensis -ErrorAction SilentlyContinue).Source
if (-not $makensis) {
  foreach ($c in @(
    "C:\Program Files (x86)\NSIS\makensis.exe",
    "C:\Program Files\NSIS\makensis.exe"
  )) { if (Test-Path $c) { $makensis = $c; break } }
}
if (-not $makensis) { throw "makensis not found. Install NSIS 3.x (e.g. 'choco install nsis') and ensure it is on PATH." }

Write-Host "==> Building release binary (cargo build --release --locked --bin tawadu-app)"
Push-Location $root
try {
  cargo build --release --locked --bin tawadu-app
  if ($LASTEXITCODE -ne 0) { throw "cargo build failed (exit $LASTEXITCODE)" }
} finally {
  Pop-Location
}
if (-not (Test-Path $exe)) { throw "cargo build did not produce $exe" }

$installer = Join-Path $dist "tawadu-$version-windows-x64-setup.exe"
$zip       = Join-Path $dist "tawadu-$version-windows-x64.zip"

Write-Host "==> Building NSIS installer -> $installer"
& $makensis /DAPP_VERSION=$version /DOUTFILE="$installer" (Join-Path $root "packaging\tawadu_installer.nsi")
if ($LASTEXITCODE -ne 0) { throw "makensis failed (exit $LASTEXITCODE)" }
if (-not (Test-Path $installer)) { throw "NSIS did not produce $installer" }

# Portable bundle: staged under dist\stage (inside the gitignored dist/, never
# under packaging/) and removed again once zipped.
$stage = Join-Path $dist "stage"
try {
  Write-Host "==> Staging portable bundle -> $stage"
  if (Test-Path $stage) { Remove-Item $stage -Recurse -Force }
  New-Item -ItemType Directory -Force -Path $stage | Out-Null
  Copy-Item $exe    $stage
  Copy-Item $cities $stage
  Copy-Item (Join-Path $root "LICENSE") $stage
  Copy-Item $licDir $stage -Recurse

  Write-Host "==> Portable zip -> $zip"
  Compress-Archive -Path (Join-Path $stage "*") -DestinationPath $zip -Force
  if (-not (Test-Path $zip)) { throw "Compress-Archive did not produce $zip" }
} finally {
  if (Test-Path $stage) { Remove-Item $stage -Recurse -Force }
}

Write-Host ""
Write-Host "OK"
Write-Host "  installer: $installer"
Write-Host "  portable:  $zip"
Write-Host "  version:   $version"
