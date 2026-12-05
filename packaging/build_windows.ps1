#requires -Version 5.1
<#
.SYNOPSIS
  Build the Tawadu Windows installer (NSIS) + a portable zip from the release binary.

.DESCRIPTION
  - cargo build --release --bin tawadu-app
  - reads the version from Cargo.toml (no hardcoding)
  - runs makensis -> dist\tawadu-<ver>-windows-x64-setup.exe
  - stages {exe, cities.db, LICENSE, assets/licenses\} and zips it ->
    dist\tawadu-<ver>-windows-x64.zip

  Requires NSIS 3.x (makensis) on PATH, or the standard install location.
  Run from the repo root:
    powershell -ExecutionPolicy Bypass -File packaging\build_windows.ps1

.NOTES
  Build artifacts land in dist/ (gitignored). The GitHub Release carries the
  installer + portable zip. macOS/Linux builds are separate scripts (unverified
  on this host — see docs/handoff/T2-6c-packaging.md).
#>
$ErrorActionPreference = "Stop"

$root = Split-Path -Parent $PSScriptRoot          # repo root
$version = (Select-String -Path (Join-Path $root "Cargo.toml") -Pattern '^version\s*=\s*"([^"]+)"' |
            Select-Object -First 1).Matches[0].Groups[1].Value
if (-not $version) { throw "Could not read version from Cargo.toml" }

$dist = Join-Path $root "dist"
New-Item -ItemType Directory -Force -Path $dist | Out-Null

$exe     = Join-Path $root "target\release\tawadu-app.exe"
$cities  = Join-Path $root "assets\cities.db"
$licDir  = Join-Path $root "assets\licenses"

if (-not (Test-Path $exe))    { throw "Release binary missing: $exe  (run: cargo build --release --bin tawadu-app)" }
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

Write-Host "==> Building release binary (cargo build --release --bin tawadu-app)"
Push-Location $root
cargo build --release --bin tawadu-app
Pop-Location
if (-not (Test-Path $exe)) { throw "cargo build did not produce $exe" }

$installer = Join-Path $dist "tawadu-$version-windows-x64-setup.exe"
$zip       = Join-Path $dist "tawadu-$version-windows-x64.zip"

Write-Host "==> Building NSIS installer -> $installer"
& $makensis /DAPP_VERSION=$version /DOUTFILE="$installer" (Join-Path $root "packaging\tawadu_installer.nsi")
if (-not (Test-Path $installer)) { throw "NSIS did not produce $installer" }

Write-Host "==> Staging portable bundle"
$stage = Join-Path $root "packaging\stage"
if (Test-Path $stage) { Remove-Item $stage -Recurse -Force }
New-Item -ItemType Directory -Force -Path $stage | Out-Null
Copy-Item $exe    $stage
Copy-Item $cities $stage
Copy-Item (Join-Path $root "LICENSE") $stage
Copy-Item $licDir $stage -Recurse

Write-Host "==> Portable zip -> $zip"
Compress-Archive -Path (Join-Path $stage "*") -DestinationPath $zip -Force

Write-Host ""
Write-Host "OK"
Write-Host "  installer: $installer"
Write-Host "  portable:  $zip"
Write-Host "  version:   $version"