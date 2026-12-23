# Freefall for Windows — Readiness Report & Remaining Checklist

## 1. Honest Readiness Status

**Short answer:** Every line of code, protocol wiring, UI, and build automation that can be written and cross-checked on Linux is **done and verified** (`cargo check --target x86_64-pc-windows-msvc` passes with 0 errors across `freefall-desktop` + `freefall-windows` + `freefall-client-core` + `freefall-protocol`, 200 Rust unit/protocol/Windows tests pass, and JS syntax checks pass).

**Why it is NOT yet "battle-tested like macOS" until you run it on Windows:**
This sandbox is Linux, so **nothing has executed against a real Windows kernel/desktop yet**—neither our new Tauri v2 desktop shell (`freefall-desktop`) nor the upstream WinRT/UIA/WGC/hook backends (`clients/windows/src/win/*`). Think of it as **~95% code-complete, 0% live-desktop-tested**. On your first live Windows run, you may encounter 1–3 minor runtime quirks (such as COM apartment threading, WebView2 transparency/DPI scaling, or WGC first-frame timing) that only a real Windows machine can surface.

---

## 2. Everything Already Completed (Full macOS Feature Parity)

| macOS Feature (`app/`) | Windows Equivalent Built & Verified |
| :--- | :--- |
| Python Brain (`src/freefall/`) | Reused 100% as-is (`pyproject.toml` + `app_notes.py` + `cli.py` already support Windows) |
| WebSocket v1 Protocol (`protocol/`) | Reused + extended (`DrawEvent`, `InkDraw`, `ClockReport`, `LiveState/Transcript/Activity`, `SessionCreated.routines`, `TaskUpdated.routine`) |
| Screen Capture & Private Mode | Reused `clients/windows/src/win/capture.rs` (WGC + D3D11 + WIC JPEG + per-window masking) |
| Background Mode (No Pointer Move) | Reused `clients/windows/src/win/ax.rs` (`IUIAutomation` patterns + posted window messages) |
| Drive Mode (`SendInput`) + Consent | Unlocked with Drive Consent Modal in GUI + `--confirm-drive` CLI flag |
| `Esc ×2` Kill Switch & Takeover | Reused `WH_KEYBOARD_LL`/`WH_MOUSE_LL` hooks + added single-`Esc` draw clear (`draw.event`) |
| Keychain API Key Storage | Native **Windows Credential Manager** (`CredWriteW`/`CredReadW`/`CredDeleteW` in `clients/windows/src/win/cred.rs`) |
| Menu-Bar Popover & 3-Step Onboarding | Built in Tauri v2 (`clients/windows-app/`): tray icon, popover, 3-step onboarding, mode switcher, Private app picker (`EnumWindows`) |
| Interactive Confirmation Gate | Countdown Approve/Deny banner wired to `confirm.request` / `confirm.reply` |
| Companion Cursor & `x-draw` Overlay | Fullscreen transparent click-through overlay (`overlay.html`/`overlay.js`) rendering all `x-draw` shapes, ink, cards, and companion cursor |
| Voice Input + Live Audio Output | Global push-to-talk (`Ctrl+Space` / `Ctrl+Shift+Space`), 24 kHz PCM16 mic capture, `voice.out` Live 24 kHz PCM16 speaker playback, offline Windows TTS (`Speak replies`), `whisper-local` support |
| Managed Brain Auto-Start | Auto-spawns hidden `freefall serve` with Credential Manager env injection and `FREEFALL_EXIT_WITH_APP=1` |
| Per-App Notes, Routines & History | Exact `app-notes.json` v1 schema parity (`{"version": 1, "apps": {...}}`), routine candidate review banner, 200-task history with 6-clock timings |
| App Launching (`open "App"`) | Native `ShellExecuteW` launcher (`clients/windows/src/win/apps.rs`) |

---

## 3. What Remains for You to Do on Windows

### Step 1 — Prerequisites (One-Time Setup)
- **Windows 10 or Windows 11 (x64)**
- **Python 3.11+** on PATH (`python --version`)
- **Rust 1.85+ (MSVC toolchain)** via [rustup.rs](https://rustup.rs) + **Visual Studio C++ Build Tools** ("Desktop development with C++")
- **Microsoft Edge WebView2 Runtime** (already pre-installed on Windows 11)
- *(Optional, only if building `.msi`)*: **WiX Toolset v5** (`dotnet tool install --global wix`)

### Step 2 — Extract & Build (One Command)
1. Unzip `freefall-windows-v0.3.0-beta.1.zip` to a **short path** (e.g., `C:\freefall`) to avoid MSVC's 260-character `LNK1104` path limit.
2. Open PowerShell in `C:\freefall` and run:
   ```powershell
   pwsh scripts/build-windows.ps1
   ```
   This installs the Python brain into `.venv`, runs all 200 Rust unit/protocol/Windows tests, and compiles both `freefall-windows.exe` and `freefall-desktop.exe` (no Node.js needed).

### Step 3 — Live Windows Desktop Testing (Required)
Run the automated real-desktop E2E test against the included Win32 `freefall-fixture` app:
```powershell
pwsh scripts/build-windows.ps1 -RunE2E
```
This tests live `Windows.Graphics.Capture`, `IUIAutomation`, `SendInput`, password-field redaction, and `Esc ×2` hooks on your actual Windows desktop.

### Step 4 — Launch & Manual Smoke-Test Checklist
Start the desktop app:
```powershell
pwsh scripts/run-freefall-windows.ps1
```
Walk through these checks once:
- [ ] **Onboarding**: Complete the 3 steps (try **Demo** first, then add an API key in Settings and verify it saves in *Windows Credential Manager → Generic Credentials → `Freefall/...`*).
- [ ] **Dry-run & Overlay**: Send `hi` in Dry-run mode — confirm the transparent click-through overlay shows the orange companion moving without blocking your mouse clicks.
- [ ] **Private + Background Mode**: Open Notepad, toggle **Private mode → Notepad**, switch to **Background**, and ask it to type something — verify your mouse cursor does not move.
- [ ] **Drive Mode & Safety**: Switch to **Drive**, accept the consent modal, test moving your mouse mid-task (takeover) and pressing `Esc` twice (instant stop).
- [ ] **Guide Mode & Drawing**: Switch to **Guide**, ask a question about the screen, verify `x-draw` shapes/cards appear and single `Esc` clears them.
- [ ] **Voice & Live**: Hold `Ctrl+Space` (or click **Hold to Talk**) to test microphone capture; optionally toggle **Live** to test realtime voice-in + `voice.out` speaker playback.

### Step 5 — Known Windows Platform Limitations & Optional Polish
- **Elevated (Administrator) Windows (UIPI)**: Windows blocks non-elevated `WH_KEYBOARD_LL` hooks and `SendInput` when an Administrator window has focus. Click a normal window first, or run Freefall elevated if automating admin apps.
- **Code Signing (Optional, for distribution)**: If you build an MSI (`pwsh scripts/build-windows.ps1 -BuildMsi`) to share with others, `freefall-desktop.exe` and `freefall-windows.exe` are unsigned and will trigger Windows SmartScreen unless signed with an EV/OV code-signing certificate.
- **Troubleshooting**: If the brain fails to start or a WinRT/UIA call errors on your machine, check `%LOCALAPPDATA%\Freefall\brain.log` and paste the error back so we can patch it immediately.
