#requires -Version 5.1
<#
.SYNOPSIS
  Remove Tawadu build residue. DRY RUN by default.

.DESCRIPTION
  Usage:
    powershell -ExecutionPolicy Bypass -File scripts\clean.ps1          # dry run
    powershell -ExecutionPolicy Bypass -File scripts\clean.ps1 -Apply   # delete
    (alias: -Yes)

  Only these paths are ever touched (all gitignored, regenerable):
    dist\            release installers + portable zips (packaging\build_windows.ps1)
    packaging\stage\ portable staging dir
    artifacts\       internal build outputs / session residue
    scratch\bench_*  benchmark logs + throwaway profiles (scripts\bench_*.py)

  Safe to run from any directory; targets resolve against the repo root.
#>
param(
  [switch]$Apply,
  [switch]$Yes,
  [switch]$Help
)

$ErrorActionPreference = "Stop"

if ($Help) {
  Write-Host "usage: scripts\clean.ps1 [-Apply|-Yes]   (dry run unless -Apply)"
  exit 0
}

$root = (Resolve-Path (Join-Path $PSScriptRoot "..")).Path

$targets = New-Object System.Collections.Generic.List[string]
foreach ($rel in @("dist", "packaging\stage", "artifacts")) {
  $p = Join-Path $root $rel
  if (Test-Path -LiteralPath $p) { $targets.Add($p) }
}
$scratch = Join-Path $root "scratch"
if (Test-Path -LiteralPath $scratch) {
  Get-ChildItem -LiteralPath $scratch -Filter "bench_*" -Force | ForEach-Object {
    $targets.Add($_.FullName)
  }
}

if ($targets.Count -eq 0) {
  Write-Host "nothing to clean (no dist\, packaging\stage\, artifacts\ or scratch\bench_*)"
  exit 0
}

$doApply = $Apply -or $Yes
foreach ($path in $targets) {
  $full = [System.IO.Path]::GetFullPath($path)
  if (-not $full.StartsWith($root + [System.IO.Path]::DirectorySeparatorChar, [System.StringComparison]::OrdinalIgnoreCase)) {
    Write-Warning "refusing path outside repo: $full"
    continue
  }
  $rel = $full.Substring($root.Length + 1)
  if ($doApply) {
    Remove-Item -LiteralPath $full -Recurse -Force
    Write-Host "removed  $rel"
  } else {
    Write-Host "would remove  $rel"
  }
}

if ($doApply) {
  Write-Host "clean: removed $($targets.Count) path(s)"
} else {
  Write-Host "clean: dry run - $($targets.Count) path(s) listed, nothing deleted. Re-run with -Apply to delete."
}
