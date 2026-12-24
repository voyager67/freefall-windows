&lt;div align=&quot;center&quot;&gt;

&lt;a href=&quot;https://github.com/voyager67/freefall-windows&quot;&gt;
&lt;img src=&quot;https://readme-typing-svg.demolab.com?font=Inter&amp;weight=800&amp;size=34&amp;duration=2600&amp;pause=900&amp;color=FF6B00&amp;center=true&amp;vCenter=true&amp;width=720&amp;height=64&amp;lines=%F0%9F%AA%82+Freefall+for+Windows;Talk%2C+It+Clicks.+Native+on+Windows+10%2F11.;Hands-Free+Autonomous+Voice+Control;Rust+%2B+Tauri+v2+%2B+Any+AI+Model&quot; alt=&quot;Freefall for Windows&quot; /&gt;
&lt;/a&gt;

### **Hands-free open-source alternative to OpenAI Skydive — native on Windows 10 & 11.**

*Voice + screen AI desktop agent built with Rust, Tauri v2, and native Win32 APIs. Zero Electron bloat. Works with Gemini, OpenAI, Claude, DeepSeek, OpenRouter & 100% free local Ollama.*

&lt;p&gt;
&lt;a href=&quot;https://github.com/voyager67/freefall-windows/releases/tag/v0.4.0-beta.1&quot;&gt;
&lt;img src=&quot;https://img.shields.io/github/v/release/voyager67/freefall-windows?include_prereleases&amp;style=for-the-badge&amp;color=ff6b00&amp;logo=github&quot; alt=&quot;Latest Release&quot; /&gt;
&lt;/a&gt;
&lt;a href=&quot;https://github.com/voyager67/freefall-windows/actions/workflows/windows-desktop.yml&quot;&gt;
&lt;img src=&quot;https://img.shields.io/github/actions/workflow/status/voyager67/freefall-windows/windows-desktop.yml?branch=main&amp;style=for-the-badge&amp;label=Windows%20Build&amp;logo=githubactions&amp;logoColor=white&quot; alt=&quot;Windows Build&quot; /&gt;
&lt;/a&gt;
&lt;a href=&quot;https://github.com/voyager67/freefall-windows/stargazers&quot;&gt;
&lt;img src=&quot;https://img.shields.io/github/stars/voyager67/freefall-windows?style=for-the-badge&amp;color=f59e0b&amp;logo=github&quot; alt=&quot;GitHub Stars&quot; /&gt;
&lt;/a&gt;
&lt;a href=&quot;LICENSE&quot;&gt;
&lt;img src=&quot;https://img.shields.io/badge/License-MIT-22c55e?style=for-the-badge&quot; alt=&quot;MIT License&quot; /&gt;
&lt;/a&gt;
&lt;img src=&quot;https://img.shields.io/badge/Windows-10%20%7C%2011-0078D6?style=for-the-badge&amp;logo=windows11&amp;logoColor=white&quot; alt=&quot;Windows 10 and 11&quot; /&gt;
&lt;/p&gt;

&lt;p&gt;
&lt;a href=&quot;https://github.com/voyager67/freefall-windows/releases/tag/v0.4.0-beta.1&quot;&gt;&lt;b&gt;⬇️ Download v0.4.0-beta.1&lt;/b&gt;&lt;/a&gt;
&amp;nbsp;·&amp;nbsp;
&lt;a href=&quot;#-whats-new-in-v040-beta1&quot;&gt;&lt;b&gt;✨ What&#39;s New&lt;/b&gt;&lt;/a&gt;
&amp;nbsp;·&amp;nbsp;
&lt;a href=&quot;#-quick-start&quot;&gt;&lt;b&gt;⚡ Quick Start&lt;/b&gt;&lt;/a&gt;
&amp;nbsp;·&amp;nbsp;
&lt;a href=&quot;#-models--free-local-ollama&quot;&gt;&lt;b&gt;🧠 Free Local AI&lt;/b&gt;&lt;/a&gt;
&amp;nbsp;·&amp;nbsp;
&lt;a href=&quot;#-safety-first-architecture&quot;&gt;&lt;b&gt;🛡️ Safety&lt;/b&gt;&lt;/a&gt;
&lt;/p&gt;

&lt;/div&gt;

## 🎬 Live Multitasking Demo on Windows 11 (`v0.4.0-beta.1`)

https://github.com/user-attachments/assets/fc8f3cef-9fab-4e0d-88ab-1d7a57c70ee1

> *"Open Chrome, go to youtube.com and search for lofi beats, snap it left, and then open Notepad and type Built with Freefall v0.4 hands-free on Windows"* — Freefall chains multi-app tasks hands-free with **150 ms** fast settle, live **`Step N`** tracking, queued task handoff, and zero mid-task popups (**1.5× speed**).

## ✨ What's New in `v0.4.0-beta.1`

- 🎙️ **Hands-Free Voice Control (`Wake` + Auto-STT)** — Native WebAudio Voice Activity Detection (VAD) mic loop with 300 ms pre-roll, automatic send on pause, instant barge-in, Talk-Back ON by default, and automatic Speech-to-Text routing for **Gemini**, **OpenAI**, **DeepSeek**, and **local Whisper**.
- ⚡ **38 Instant `<5 ms` Zero-AI Windows Commands** — Snap left/right, maximize/minimize/fullscreen, switch/close window, show desktop, virtual desktops (`next/previous/new desktop`), tabs & zoom (`next/previous/close/reopen tab`, `address bar`, `zoom in/out/reset`), editing (`select all`, `copy`, `paste`, `cut`, `undo`, `redo`, `save`, `bold`, `italic`, `underline`), quick actions (`open files`, `open settings`, `take a screenshot`, `open task manager`), continuous scrolling, and media keys (`volume up/down`, `mute`, `play/pause`, `next/previous track`).
- 🧠 **Unlimited Autonomous Multitasking Brain** — Removed the 6-turn cap (`FREEFALL_UNLIMITED_TURNS=1`), cut inter-step settle lag from ~1.3s to **150 ms** (`fast_settle`), and added `StepScratchpad`, `TaskQueue`, compound task splitting (`"do X and then do Y"`), anti-self-click rules, and fast single-turn batching.
- 💊 **Collapsible 3-State Floating Pill (`▬`)** — Always-on-top compact bar (`380×72`) with blue **Listening** glow, green **Acting** glow, live **`Step N`** counter, queued-task badge, and 1-click **Stop**.
- 🛡️ **Upfront Autonomous Permissions** — Approve Drive mode once at session start for uninterrupted multitasking, while physical mouse/keyboard takeover, **`Esc` twice instant kill**, Rust-side chord checks, and optional per-action confirmation in Settings stay ready anytime.

## 🖥️ Full Feature Comparison

| Feature | macOS Freefall | **Freefall for Windows `v0.4.0-beta.1`** |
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

1. Download **`freefall-desktop.exe`** (or **`freefall-windows-x64.zip`**) from [Releases](https://www.google.com/search?q=https%3A%2F%2Fgithub.com%2Fvoyager67%2Ffreefall-windows%2Freleases%2Ftag%2Fv0.4.0-beta.1).
2. Make sure [Python 3.11+](https://www.google.com/search?q=https%3A%2F%2Fwww.python.org%2Fdownloads%2F) is installed, then install the Freefall brain once in PowerShell:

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
| **Google Gemini** | `gemini-3.5-flash-lite` | Free tier via [Google AI Studio](https://www.google.com/search?q=https%3A%2F%2Faistudio.google.com%2Fapikey) + auto-STT & **Gemini Live** |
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

- **[v0.4.0-beta.1](https://www.google.com/search?q=https%3A%2F%2Fgithub.com%2Fvoyager67%2Ffreefall-windows%2Freleases%2Ftag%2Fv0.4.0-beta.1)** — Hands-free VAD voice, auto-STT (Gemini/OpenAI/DeepSeek/Whisper), 38 instant Windows commands, upfront autonomous permissions, unlimited turns + `150 ms` fast settle, `StepScratchpad` + `TaskQueue`, and 3-state floating pill.
- **[v0.3.0-beta.1](https://www.google.com/search?q=https%3A%2F%2Fgithub.com%2Fvoyager67%2Ffreefall-windows%2Freleases%2Ftag%2Fv0.3.0-beta.1)** — Initial native Windows 10/11 Tauri v2 + Rust desktop release with `WGC` capture, `UI Automation`, `SendInput`, click-through overlay, Windows Credential Manager, and HMAC-SHA256 brain lock.

## 🤝 Attribution & License

Built as a native Windows 10/11 port of [**walidboulanouar/freefall**](https://github.com/walidboulanouar/freefall) (MIT), with clean-room MIT implementations inspired by ideas from [RandoTechNerd/Bubbl](https://www.google.com/search?q=https%3A%2F%2Fgithub.com%2FRandoTechNerd%2FBubbl), [`saadkamal/opensky`](https://github.com/saadkamal/opensky), [`lymvista/DeskDive`](https://github.com/lymvista/DeskDive), [web-casa/divemakeup](https://www.google.com/search?q=https%3A%2F%2Fgithub.com%2Fweb-casa%2Fdivemakeup), [`simular-ai/agent-s`](https://github.com/simular-ai/agent-s), [`Jeomon/Windows-Use`](https://github.com/Jeomon/Windows-Use), and [`colonelpanic8/freefall`](https://github.com/colonelpanic8/freefall).

Released under the [MIT License](https://www.google.com/search?q=LICENSE).

&lt;div align=&quot;center&quot;&gt;

### ⭐ Star History

&lt;a href=&quot;https://star-history.com/#voyager67/freefall-windows&amp;amp;Date&quot;&gt;
&lt;img src=&quot;https://api.star-history.com/svg?repos=voyager67/freefall-windows&amp;amp;type=Date&quot; alt=&quot;Star History Chart&quot; width=&quot;600&quot; /&gt;
&lt;/a&gt;

&lt;br /&gt;&lt;br /&gt;

**If Freefall for Windows saved you time, drop a ⭐ on this repo so more Windows users can find it!**

&lt;/div&gt;
