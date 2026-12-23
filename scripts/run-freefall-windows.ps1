#Requires -Version 5.1
$ErrorActionPreference = "Stop"
$RepoRoot = (Resolve-Path (Join-Path $PSScriptRoot "..")).Path
$TargetDir = if ($env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR } else { "C:\ft" }
$Candidates = @(
    (Join-Path $RepoRoot "dist\freefall-desktop.exe"),
    (Join-Path $TargetDir "release\freefall-desktop.exe"),
    (Join-Path $RepoRoot "clients\windows-app\src-tauri\target\release\freefall-desktop.exe")
)
$Exe = $Candidates | Where-Object { Test-Path $_ } | Select-Object -First 1
if (-not $Exe) {
    throw "freefall-desktop.exe not found. Run 'powershell -ExecutionPolicy Bypass -File scripts/build-windows.ps1' first."
}
Write-Host "Starting Freefall Desktop ($Exe)..." -ForegroundColor Cyan
Start-Process -FilePath $Exe -WorkingDirectory $RepoRoot
