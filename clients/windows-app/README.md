# Freefall Desktop for Windows

Full macOS-parity Windows desktop application for Freefall, built with **Tauri v2** + **Rust** directly on top of `freefall-windows`, `freefall-client-core`, `freefall-protocol`, and the Python brain (`src/freefall/`).

**Zero Node.js/npm required to build:** the UI (`ui/`) is pure HTML5/CSS3/ES6 served directly by Windows WebView2.

## macOS Parity Features Included

- **System Tray + Always-on-Top Popover**: Ask field, Dry-run / Background / Drive / Guide mode switch, Live toggle, Private mode app picker (`EnumWindows`), active task steps with 6-clock latency breakdown, and Stop (`Esc ×2`) button.
- **3-Step Onboarding**: Windows environment/Python check, model & API key setup (saved in **Windows Credential Manager**, never plaintext files), and safe Dry-run first launch.
- **Drive Mode Consent Flow**: Explicit consent modal before enabling real mouse/keyboard `SendInput` control.
- **Interactive Safety Confirmations**: Countdown approval banner on `confirm.request` before sends, deletes, payments, or password entry.
- **Transparent Click-Through Companion & `x-draw` Overlay**: Fullscreen topmost click-through overlay (`overlay.html` / `overlay.js`) animating the orange Freefall companion and rendering all `x-draw` commands (`box`/`highlight`, `circle`, `ellipse`, `line`, `arrow`, `stroke`, `step`, `label`, `card`, `text`, `pen`/`marker`, `answer`, `erase`, `clear`).
- **Voice & Spoken Replies**: Global push-to-talk hotkey (`Ctrl+Space`, fallback `Ctrl+Shift+Space`), 24 kHz PCM16 Web Audio capture, local `whisper.cpp` support, and offline Windows TTS (`Speak replies`).
- **Managed Python Brain**: Auto-starts `freefall serve` on loopback with Credential Manager secrets injected only into the child process environment (`FREEFALL_EXIT_WITH_APP=1`, hidden console window, logs at `%LOCALAPPDATA%\Freefall\brain.log`).
- **Per-App Notes, Saved Routines & History**: Syncs `~/.freefall/app-notes.json` with the CLI, manages saved routines, and retains 200 task records.

## Build & Run on Windows

Prerequisites: **Windows 10/11 (x64)**, **Python 3.11+**, **Rust 1.85+ (MSVC toolchain)**, and **Microsoft Edge WebView2** (pre-installed on Windows 11).

```powershell
# 1. Build brain (.venv) + freefall-windows CLI + freefall-desktop GUI
pwsh scripts/build-windows.ps1

# 2. Launch the desktop app (auto-starts the local brain)
pwsh scripts/run-freefall-windows.ps1

# Optional: Run the real Windows desktop E2E test (WGC + UIA + hooks)
pwsh scripts/build-windows.ps1 -RunE2E
```
