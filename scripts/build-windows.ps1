#Requires -Version 5.1
<#
.SYNOPSIS
    One-command build & verification script for Freefall on Windows (Brain + CLI + Desktop App).
.EXAMPLE
    pwsh scripts/build-windows.ps1
    pwsh scripts/build-windows.ps1 -RunE2E
    pwsh scripts/build-windows.ps1 -BuildMsi
#>
param(
    [string]$Python = "python",
    [switch]$SkipBrain,
    [switch]$SkipTests,
    [switch]$RunE2E,
    [switch]$BuildMsi
)

$ErrorActionPreference = "Stop"
$RepoRoot = (Resolve-Path (Join-Path $PSScriptRoot "..")).Path
Set-Location $RepoRoot

function Assert-ExitOk([string]$Step) {
    if ($LASTEXITCODE -ne 0) {
        throw "$Step failed with exit code $LASTEXITCODE"
    }
}

Write-Host "==> Freefall for Windows Builder (Repo: $RepoRoot)" -ForegroundColor Cyan

# Avoid Windows 260-char MAX_PATH LNK1104 errors when nested deep
if (-not $env:CARGO_TARGET_DIR) {
    $env:CARGO_TARGET_DIR = "C:\ft"
    Write-Host "Using short CARGO_TARGET_DIR=$($env:CARGO_TARGET_DIR) to avoid MSVC MAX_PATH limits." -ForegroundColor DarkGray
}

# 1. Check prerequisites
foreach ($tool in @($Python, "cargo", "rustc")) {
    if (-not (Get-Command $tool -ErrorAction SilentlyContinue)) {
        throw "Required tool '$tool' not found on PATH. Install Python 3.11+ and Rust 1.85+ (https://rustup.rs)."
    }
}
Write-Host ("Python: " + (& $Python --version))
Write-Host ("Rust:   " + (& rustc --version))

# 2. Setup Python Brain in .venv
if (-not $SkipBrain) {
    Write-Host "`n==> Setting up Python brain (.venv)..." -ForegroundColor Cyan
    if (-not (Test-Path ".venv\Scripts\python.exe")) {
        & $Python -m venv .venv; Assert-ExitOk "python -m venv"
    }
    & ".venv\Scripts\python.exe" -m pip install --upgrade pip; Assert-ExitOk "pip upgrade"
    & ".venv\Scripts\python.exe" -m pip install -e ".[dev,voice]"; Assert-ExitOk "pip install freefall"
}

# 3. Run Rust & Python tests
if (-not $SkipTests) {
    Write-Host "`n==> Running Rust unit & protocol tests..." -ForegroundColor Cyan
    Push-Location "clients"
    cargo test -p freefall-protocol -p freefall-client-core -p freefall-windows; Assert-ExitOk "cargo test"
    Pop-Location
}

# 4. Build Headless Windows CLI (`freefall-windows.exe`) + Fixture (`freefall-fixture.exe`)
Write-Host "`n==> Building freefall-windows CLI (release)..." -ForegroundColor Cyan
Push-Location "clients"
cargo build --release -p freefall-windows --bins; Assert-ExitOk "cargo build freefall-windows"
Pop-Location

# 5. Build Full Windows Desktop Tray App (`freefall-desktop.exe`)
Write-Host "`n==> Building Freefall Desktop App for Windows (Tauri v2 release)..." -ForegroundColor Cyan
Push-Location "clients\windows-app\src-tauri"
cargo build --release; Assert-ExitOk "cargo build freefall-desktop"
Pop-Location

# 6. Optional real-desktop E2E test
if ($RunE2E) {
    Write-Host "`n==> Running live Windows desktop E2E test (freefall-fixture + UIA + WGC + hooks)..." -ForegroundColor Cyan
    $env:FREEFALL_WINDOWS_E2E = "1"
    Push-Location "clients"
    cargo test -p freefall-windows --test e2e_windows -- --nocapture; Assert-ExitOk "e2e_windows"
    Pop-Location
}

# 7. Optional MSI installer build
if ($BuildMsi) {
    Write-Host "`n==> Building WiX 5 MSI installer..." -ForegroundColor Cyan
    # build-msi.ps1 expects clients\target\release\freefall-windows.exe; temporarily clear CARGO_TARGET_DIR
    $PrevTargetDir = $env:CARGO_TARGET_DIR
    $env:CARGO_TARGET_DIR = $null
    try {
        & pwsh "clients\windows\packaging\build-msi.ps1" -HostPython $Python; Assert-ExitOk "build-msi"
    } finally {
        $env:CARGO_TARGET_DIR = $PrevTargetDir
    }
}

# Stage binaries inside <RepoRoot>\dist\ and record ~/.freefall/install.json so the app always finds .venv
$DistDir = Join-Path $RepoRoot "dist"
New-Item -ItemType Directory -Force -Path $DistDir | Out-Null
$BuiltDesktop = Join-Path $env:CARGO_TARGET_DIR "release\freefall-desktop.exe"
$BuiltCli     = Join-Path $env:CARGO_TARGET_DIR "release\freefall-windows.exe"
Copy-Item -Force $BuiltDesktop (Join-Path $DistDir "freefall-desktop.exe")
Copy-Item -Force $BuiltCli     (Join-Path $DistDir "freefall-windows.exe")

$FreefallHome = Join-Path $env:USERPROFILE ".freefall"
New-Item -ItemType Directory -Force -Path $FreefallHome | Out-Null
$InstallMeta = @{
    python = (Join-Path $RepoRoot ".venv\Scripts\python.exe")
    root   = $RepoRoot
} | ConvertTo-Json
Set-Content -Path (Join-Path $FreefallHome "install.json") -Value $InstallMeta -Encoding UTF8

$DesktopExe = Join-Path $DistDir "freefall-desktop.exe"
$CliExe     = Join-Path $DistDir "freefall-windows.exe"
Write-Host "`n==> Build complete!" -ForegroundColor Green
Write-Host "  Desktop App: $DesktopExe"
Write-Host "  Headless CLI: $CliExe"
Write-Host "`nLaunch the full Windows app with:" -ForegroundColor Yellow
Write-Host "  pwsh scripts/run-freefall-windows.ps1"
