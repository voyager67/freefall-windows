# Freefall for Windows (`freefall-windows`)

**The native Windows 10/11 open-source alternative to OpenAI Skydive.**
Talk or type — Freefall sees your screen, clicks, types, scrolls, and draws live overlays across your Windows apps with **any AI model** (Gemini, Claude, GPT, OpenRouter, DeepSeek, ChatGPT Plan, or local Ollama).

[![Version: v0.3.0-beta.1](https://img.shields.io/badge/Release-v0.3.0--beta.1-f97316.svg)](#whats-new-in-v030-beta1)
[![License: MIT](https://img.shields.io/badge/License-MIT-orange.svg)](LICENSE)
[![Platform: Windows 10/11](https://img.shields.io/badge/Platform-Windows%2010%2F11%20x64-0078D6.svg)](#quick-start)
[![Built with Rust & Tauri v2](https://img.shields.io/badge/Desktop-Rust%20%2B%20Tauri%20v2-f97316.svg)](clients/windows-app/)
[![Python 3.11+](https://img.shields.io/badge/Brain-Python%203.11%2B-3776AB.svg)](pyproject.toml)

> Built on top of [`walidboulanouar/freefall`](https://github.com/walidboulanouar/freefall) (MIT License) with a complete native Windows desktop shell (`clients/windows-app/`), Windows Credential Manager integration, click-through `x-draw` overlay, Live voice I/O, and one-command Windows build automation.

<!-- Drop a 15-second Windows screen recording GIF here after your first local run:
![Freefall for Windows Demo](docs/demo-windows.gif)
-->

---

## What's New in `v0.3.0-beta.1` (Synced with Upstream `v0.3.0` + `67d3757`)

- **Faster Live voice & Full-duplex beta**: Default Live voice upgraded to `gemini-live:gemini-live-1` with a Settings toggle for full-duplex `gemini-duplex:gemini-live-duplex-1`.
- **HMAC-SHA256 brain ownership proof**: Managed local brains now verify `FREEFALL_OWNER_TOKEN` before sending a single screen frame.
- **Silent microphone warning**: Push-to-talk detects completely muted/silent Windows microphones and alerts you immediately.
- **Stronger Windows safety gate**: Sees through Windows shell obfuscation, asks before pressing `Return` in focused chat/text fields, guards browser password fields, stops after 3 fully-refused turns, and keeps Background `open` behind the active window.
- **Upgraded Local default model**: Ollama Local mode now defaults to `qwen3-vl:4b-instruct`.

---

## Why Freefall for Windows?

| Feature | Freefall for Windows (`freefall-windows`) | OpenAI Skydive |
| :--- | :--- | :--- |
| **Windows 10 / 11 Native App** | Yes (Rust + Tauri v2 tray app + WebView2) | macOS only at launch |
| **Model Choice** | Any model: OpenRouter, OpenAI, Anthropic, Gemini, DeepSeek, Ollama (local), ChatGPT Plan, or offline Demo | OpenAI models only |
| **Price & License** | Free, open-source (**MIT**) — BYOK or free local Ollama | Requires ChatGPT Pro (\$100+/mo) or Business |
| **Background Mode (No Cursor Hijack)** | Acts inside a target app via Windows **UI Automation** without moving your mouse | Foreground control |
| **Live On-Screen Drawing (`x-draw`)** | Fullscreen transparent click-through overlay (boxes, arrows, circles, steps, glass cards, companion cursor) | Built-in |
| **Safety Enforced in Code** | `Esc ×2` instant kill switch, mouse/keyboard takeover, confirmation gate for send/delete/pay/passwords | Model-side |
| **API Key Storage** | Native **Windows Credential Manager** (never plaintext on disk or WebSocket) | Managed account |

---

## Key Features

- **Native Windows System Tray & Popover**: Always-on-top compact UI with 3-step onboarding, mode switcher, Private app picker (`EnumWindows`), live step timeline with 6-clock timings, Routines, 200-task History, and Settings.
- **4 Operating Modes**:
  - **Dry-run** *(default)*: Plans steps and animates the orange companion cursor without posting input.
  - **Background**: Acts inside your chosen app via `IUIAutomation` without touching your real mouse cursor.
  - **Drive**: Full `SendInput` mouse & keyboard control (requires explicit consent modal).
  - **Guide**: Explains, points, and draws on screen without clicking anything.
- **Private Single-App Mode**: Capture and act only on one chosen window via `Windows.Graphics.Capture` + per-window masking.
- **Voice & Live Mode**:
  - Global push-to-talk (`Ctrl+Space`, fallback `Ctrl+Shift+Space`) with 24 kHz PCM16 mic capture.
  - Full **Live Mode** with `voice.out` 24 kHz PCM16 speaker playback and instant barge-in cancellation.
  - Offline Windows TTS (`Speak replies`) and optional local `whisper-local` STT.
- **Managed Local Brain**: Auto-starts `freefall serve` hidden in the background, injects only the needed Credential Manager keys into the child process environment, and exits cleanly when you quit the app (`FREEFALL_EXIT_WITH_APP=1`).
- **Per-App Notes & Reusable Routines**: Shared `~/.freefall/app-notes.json` (v1 schema) and one-click routine saving/re-running.

---

## Quick Start (Windows 10 / 11 x64)

### Prerequisites
- **Python 3.11+** on `PATH`
- **Rust 1.85+ (MSVC toolchain)** via [rustup.rs](https://rustup.rs) + Visual Studio C++ Build Tools (*Desktop development with C++*)
- **Microsoft Edge WebView2 Runtime** (pre-installed on Windows 11)
- *(No Node.js required — the UI is zero-bundler HTML/CSS/ES6)*

### Build & Launch (2 Commands)
Clone to a short path (e.g. `C:\freefall`) to avoid MSVC's 260-character path limit:

```powershell
git clone https://github.com/voyager67/freefall-windows.git C:\freefall
cd C:\freefall
pwsh scripts/build-windows.ps1
pwsh scripts/run-freefall-windows.ps1
```

Optional flags for `scripts/build-windows.ps1`:
- `-RunE2E` — Run the live Windows desktop E2E suite (`WGC` + `IUIAutomation` + `SendInput` + `Esc ×2` hooks) against the bundled Win32 `freefall-fixture` app.
- `-BuildMsi` — Build a WiX 5 `.msi` installer (`dotnet tool install --global wix`).

---

## Safety & Windows Notes

- **Press `Esc` twice** anywhere to stop all actions immediately, release held keys/buttons, and clear overlays.
- **Press `Esc` once** to clear on-screen drawings.
- **Move your mouse or type** during Drive mode to take over immediately.
- **Yellow border**: Windows displays a yellow capture border around the active screen/window while `Windows.Graphics.Capture` is active.
- **Elevated (Administrator) windows (UIPI)**: Windows blocks non-elevated keyboard hooks and `SendInput` when an elevated Administrator window is focused. Click a standard window first, or run Freefall elevated when automating admin tools.

---

## Documentation

- [`WINDOWS_HANDOFF_CHECKLIST.md`](WINDOWS_HANDOFF_CHECKLIST.md) — Full Windows build, E2E test, and manual smoke-test guide.
- [`clients/windows-app/README.md`](clients/windows-app/README.md) — Architecture of the Rust + Tauri v2 desktop app.

---

## Credits & License

- Built on [**Freefall**](https://github.com/walidboulanouar/freefall) by Walid Boulanouar and contributors.
- Released under the [**MIT License**](LICENSE). Not affiliated with OpenAI.
