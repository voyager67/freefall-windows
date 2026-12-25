<div align="center">

<a href="https://github.com/voyager67/freefall-windows">
<img src="https://readme-typing-svg.demolab.com?font=Inter&weight=800&size=34&duration=2600&pause=900&color=FF6B00&center=true&vCenter=true&width=720&height=64&lines=%F0%9F%AA%82+Freefall+for+Windows;Talk%2C+It+Clicks.+Native+on+Windows+10%2F11.;Hands-Free+Autonomous+Voice+Control;Rust+%2B+Tauri+v2+%2B+Any+AI+Model" alt="Freefall for Windows" />
</a>

### **Hands-free open-source alternative to OpenAI Skydive — native on Windows 10 & 11.**
> **Community Edition:** Independent, unofficial Windows desktop edition built on top of [walidboulanouar/freefall](https://github.com/walidboulanouar/freefall) (MIT) — adding a native Tauri v2 GUI, 3-state floating pill, and hands-free VAD voice loop. For official upstream releases, see [walidboulanouar/freefall/releases](https://github.com/walidboulanouar/freefall/releases).

*Voice + screen AI desktop agent built with Rust, Tauri v2, and native Win32 APIs. Zero Electron bloat. Works with Gemini, OpenAI, Claude, DeepSeek, OpenRouter & 100% free local Ollama.*

<p>
<a href="https://github.com/voyager67/freefall-windows/releases/tag/v0.5.0-beta.1">
<img src="https://img.shields.io/github/v/release/voyager67/freefall-windows?include_prereleases&style=for-the-badge&color=ff6b00&logo=github" alt="Latest Release" />
</a>
<a href="https://github.com/voyager67/freefall-windows/actions/workflows/windows-desktop.yml">
<img src="https://img.shields.io/github/actions/workflow/status/voyager67/freefall-windows/windows-desktop.yml?branch=main&style=for-the-badge&label=Windows%20Build&logo=githubactions&logoColor=white" alt="Windows Build" />
</a>
<a href="https://github.com/voyager67/freefall-windows/stargazers">
<img src="https://img.shields.io/github/stars/voyager67/freefall-windows?style=for-the-badge&color=f59e0b&logo=github" alt="GitHub Stars" />
</a>
<a href="LICENSE">
<img src="https://img.shields.io/badge/License-MIT-22c55e?style=for-the-badge" alt="MIT License" />
</a>
<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0078D6?style=for-the-badge&logo=windows11&logoColor=white" alt="Windows 10 and 11" />
</p>

<p>
<a href="https://github.com/voyager67/freefall-windows/releases/tag/v0.5.0-beta.1"><b>⬇️ Download v0.5.0-beta.1</b></a>
&nbsp;·&nbsp;
<a href="#-whats-new-in-v050-beta1"><b>✨ What's New</b></a>
&nbsp;·&nbsp;
<a href="#-quick-start"><b>⚡ Quick Start</b></a>
&nbsp;·&nbsp;
<a href="#-models--free-local-ollama"><b>🧠 Free Local AI</b></a>
&nbsp;·&nbsp;
<a href="#-safety-first-architecture"><b>🛡️ Safety</b></a>
</p>

</div>

## 🎬 Live Multitasking Demo on Windows 11 (`v0.4.0-beta.1`)

https://github.com/user-attachments/assets/fc8f3cef-9fab-4e0d-88ab-1d7a57c70ee1

> *"Open Chrome, go to youtube.com and search for lofi beats, snap it left, and then open Notepad and type Built with Freefall v0.4 hands-free on Windows"* — Freefall chains multi-app tasks hands-free with **150 ms** fast settle, live **`Step N`** tracking, queued task handoff, and zero mid-task popups (**1.5× speed**).

## ✨ What's New in `v0.5.0-beta.1` (Live Talk-While-Acting & Autonomy Upgrade)

- **Adaptive Noise-Floor VAD + Held Interjection** — 3-second rolling ambient noise-floor calibration (7th-quietest frame) with keystroke-spike filtering and 280 ms pre-roll. Speak *while* Freefall is acting: audio smoothly ducks to 15% on onset (ignoring brief coughs) and immediately steers or interrupts the active task once sustained speech (`>= 220 ms`) is confirmed.
- **Live 5-Bar Mic Level Meter & Amber Hold Glow** — real-time microphone activity bars right inside the topbar and compact floating pill so you see Freefall hearing you live while it works.
- **Speculative Completion Audio Gate (`CompletionAudioGate`)** — bounded 2.5 s / 256 KiB buffer in Live Duplex mode so the assistant never speaks *"Done!"* before an `act()` call finishes, with instant purge on barge-in or spoken `"stop"`.
- **3-Level A-B-A-B Oscillation Reflection (`OscillationDetector`)** — catches two-step ping-pong loops across turns (not just identical repeats) with escalating self-healing strategy pivot hints before cleanly stopping as stuck.
- **128-Entry LIFO Deterministic `ActionJournal`** — records reversible actions (`scroll`, `type`, `zoom`, `snap`, `tab`, `media`) for zero-LLM undo synthesis.
- **Zero-API-Key Numbered Badges (`click 1..48`, `focus N`, `hide numbers`)** — deterministic UIA element-index commands plus high-contrast `[1..48]` overlay badge rendering (`overlay.js`).
- **Windows 11 Input & Takeover Hardening** — `LLMHF_INJECTED` vs `LLMHF_LOWER_IL_INJECTED` same-IL synthetic guard fixes Windows 11 scroll/touchpad false self-takeovers; gamepad VKs (`0xC3–0xDA`) filtered out so controller drift never interrupts typing.

### Earlier Release (`v0.4.0-beta.1`)

- 🎙️ **Hands-Free Voice Control (`Wake` + Auto-STT)** — Native WebAudio Voice Activity Detection (VAD) mic loop with 300 ms pre-roll, automatic send on pause, instant barge-in, Talk-Back ON by default, and automatic Speech-to-Text routing for **Gemini**, **OpenAI**, **DeepSeek**, and **local Whisper**.
- ⚡ **38 Instant `<5 ms` Zero-AI Windows Commands** — Snap left/right, maximize/minimize/fullscreen, switch/close window, show desktop, virtual desktops (`next/previous/new desktop`), tabs & zoom (`next/previous/close/reopen tab`, `address bar`, `zoom in/out/reset`), editing (`select all`, `copy`, `paste`, `cut`, `undo`, `redo`, `save`, `bold`, `italic`, `underline`), quick actions (`open files`, `open settings`, `take a screenshot`, `open task manager`), continuous scrolling, and media keys (`volume up/down`, `mute`, `play/pause`, `next/previous track`).
- 🧠 **Unlimited Autonomous Multitasking Brain** — Removed the 6-turn cap (`FREEFALL_UNLIMITED_TURNS=1`), cut inter-step settle lag from ~1.3s to **150 ms** (`fast_settle`), and added `StepScratchpad`, `TaskQueue`, compound task splitting (`"do X and then do Y"`), anti-self-click rules, and fast single-turn batching.
- 💊 **Collapsible 3-State Floating Pill (`▬`)** — Always-on-top compact bar (`380×72`) with blue **Listening** glow, green **Acting** glow, live **`Step N`** counter, queued-task badge, and 1-click **Stop**.
- 🛡️ **Upfront Autonomous Permissions** — Approve Drive mode once at session start for uninterrupted multitasking, while physical mouse/keyboard takeover, **`Esc` twice instant kill**, Rust-side chord checks, and optional per-action confirmation in Settings stay ready anytime.

## 🖥️ Full Feature Comparison

| Feature | macOS Freefall | **Freefall for Windows `v0.5.0-beta.1`** |
| ----- | ----- | ----- |
| 🪟 Floating Tray App + Compact Pill | SwiftUI / AppKit | **Rust + Tauri v2 (`380×72` 3-state pill)** |
| 🎯 Click-Through Screen Highlight Overlay (`x-draw`) | Cocoa Overlay | **Transparent Win32 Click-Through Overlay** |
| 📸 Low-Latency Screen Capture | ScreenCaptureKit | **Windows Graphics Capture (`WGC`, ~16 ms)** |
| 🖱️ Real Mouse, Keyboard & UI Tree Control | CGEvent / AX | **Win32 `SendInput` + UI Automation** |
| 🎙️ Hands-Free VAD Voice + Auto-STT + Live Duplex | ✅ | **✅ (Gemini / OpenAI / DeepSeek / Whisper)** |
| ⚡ Instant `<5 ms` Zero-AI OS & Media Commands | Basic | **38 Windows, Browser, Edit & Media Commands** |
| 🧠 Unlimited Multi-Step Task Queue + `150 ms` Settle | Standard | **✅ (`StepScratchpad` + Compound Chaining)** |
| 🛡️ All 4 Modes (`Dry-run`, `Guide`, `Background`, `Drive`) | ✅ | **✅ + Instant `Esc × 2` Kill-Switch** |
| 🔐 Private Mode & Secure Credential Storage | macOS Keychain | **Windows Credential Manager + HMAC-SHA256 Lock** |

## ⚡ Quick Start

### Option 1: Pre-Built Windows App *(Recommended — No Rust Needed)*

1. Download **`freefall-desktop.exe`** (or **`freefall-windows-x64.zip`**) from [**Releases**](https://github.com/voyager67/freefall-windows/releases/tag/v0.5.0-beta.1).
2. Make sure [**Python 3.11+**](https://www.python.org/downloads/) is installed, then install the Freefall brain once in PowerShell:

   ```powershell
   pip install git+https://github.com/voyager67/freefall-windows.git
   ```

3. Run **`freefall-desktop.exe`** *(if SmartScreen prompts, click **More info → Run anyway**)* → open **Settings** → pick a provider (**Gemini**, **OpenAI**, **Anthropic**, **DeepSeek**, **OpenRouter**, or **Local Ollama**) → save your key → click **Save & Restart Brain**.
4. Switch to **Drive** mode, tap **Wake** (blue glow) to talk hands-free, or click **`▬`** for the slim floating pill.

### Option 2: Build From Source on Windows 10 / 11

Requires **Python 3.11+**, **Rust 1.85+ (MSVC)**, and **Visual Studio C++ Build Tools**:

```powershell
git clone https://github.com/voyager67/freefall-windows.git
cd freefall-windows
python -m pip install -e .
cd clients\windows-app\src-tauri
cargo run
```

## 🧠 Models & Free Local Ollama

Freefall is **100% Bring-Your-Own-Key (BYOK) or Local** — no subscription, no middleman proxy:

| Provider | Default Model | Notes |
| ----- | ----- | ----- |
| **Google Gemini** | `gemini-3.5-flash-lite` | Free tier via [Google AI Studio](https://aistudio.google.com/apikey) + auto-STT & **Gemini Live** |
| **Local (Ollama)** | `qwen3-vl:4b-instruct` | **100% free & offline** — run `ollama pull qwen3-vl:4b-instruct` |
| **OpenAI** | `gpt-6-luna` | Or any OpenAI vision model |
| **Anthropic** | `claude-haiku-5-5` | Strong multi-step reasoning & UI accuracy |
| **DeepSeek** | `deepseek-flash` | Low-cost vision + built-in ASR |
| **OpenRouter** | Any vision model | One API key for dozens of models |

## 🛡️ Safety-First Architecture

Freefall is designed so **you are always in physical control**:

| Safety Layer | How It Protects You |
| ----- | ----- |
| **4 Execution Modes** | Start in **`Dry-run`** (plan only) or **`Guide`** (draw highlights only), or step up to **`Background`** (single-app UIA) and **`Drive`** (full mouse/keyboard). |
| **Instant Physical Takeover** | Nudging your mouse, pressing a key, clicking **Stop** on the pill, or tapping **`Esc` twice** aborts the active task immediately. |
| **Upfront or Per-Action Consent** | Drive mode uses one-time upfront approval for smooth multitasking; toggle **Ask before risky actions** ON in Settings anytime for per-action prompts. |
| **Zero Plaintext API Keys** | All keys are stored natively inside **Windows Credential Manager**. |
| **Loopback Ownership Proof** | The managed Python brain (`127.0.0.1:8765`) enforces mutual HMAC-SHA256 authentication (`FREEFALL_OWNER_TOKEN`) so no other local process can hijack it. |

## 📦 Release History

- **[`v0.5.0-beta.1`](https://github.com/voyager67/freefall-windows/releases/tag/v0.5.0-beta.1)** — Live talk-while-acting upgrade: adaptive noise-floor VAD, held interjection & audio ducking, live 5-bar mic meter, `CompletionAudioGate`, A-B-A-B oscillation reflection, 128-entry LIFO `ActionJournal`, zero-LLM numbered badge commands (`click 1..48`), and Windows 11 takeover hook hardening.
- **[`v0.4.0-beta.1`](https://github.com/voyager67/freefall-windows/releases/tag/v0.5.0-beta.1)** — Hands-free VAD voice, auto-STT (Gemini/OpenAI/DeepSeek/Whisper), 38 instant Windows commands, upfront autonomous permissions, unlimited turns + `150 ms` fast settle, `StepScratchpad` + `TaskQueue`, and 3-state floating pill.
- **[`v0.3.0-beta.1`](https://github.com/voyager67/freefall-windows/releases/tag/v0.3.0-beta.1)** — Initial native Windows 10/11 Tauri v2 + Rust desktop release with `WGC` capture, `UI Automation`, `SendInput`, click-through overlay, Windows Credential Manager, and HMAC-SHA256 brain lock.

## 🤝 Attribution & License

Built as a native Windows 10/11 port of [**walidboulanouar/freefall**](https://github.com/walidboulanouar/freefall) (MIT), with clean-room MIT implementations inspired by ideas from open ai skydivd).

Released under the [MIT License](LICENSE).

<div align="center">

### ⭐ Star History

<a href="https://star-history.com/#voyager67/freefall-windows&amp;Date">
<img src="https://api.star-history.com/svg?repos=voyager67/freefall-windows&amp;type=Date" alt="Star History Chart" width="600" />
</a>

<br /><br />

**If Freefall for Windows saved you time, drop a ⭐ on this repo so more Windows users can find it!**

</div>