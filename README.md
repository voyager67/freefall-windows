<div align="center">

<a href="https://github.com/voyager67/freefall-windows">
<img src="https://readme-typing-svg.demolab.com?font=Inter&weight=800&size=34&duration=2600&pause=900&color=FF6B00&center=true&vCenter=true&width=720&height=64&lines=%F0%9F%AA%82+Freefall+for+Windows;Talk%2C+It+Clicks.+Native+on+Windows+10%2F11.;Open-Source+OpenAI+Skydive+Alternative;Rust+%2B+Tauri+v2+%2B+Any+AI+Model" alt="Freefall for Windows" />
</a>

### **The #1 open-source alternative to OpenAI Skydive — now native on Windows 10 & 11.**

*Voice + screen AI desktop agent built with Rust, Tauri v2, and native Win32 APIs. Zero Electron bloat. Works with Gemini, OpenAI, Claude, OpenRouter & 100% free local Ollama.*

<p>
<a href="https://github.com/voyager67/freefall-windows/releases">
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
<a href="https://github.com/voyager67/freefall-windows/releases"><b>⬇️ Download v0.3.0-beta.1</b></a>
&nbsp;·&nbsp;
<a href="#-quick-start"><b>⚡ Quick Start</b></a>
&nbsp;·&nbsp;
<a href="#-full-macos-v030-parity-on-windows"><b>🖥️ macOS Parity</b></a>
&nbsp;·&nbsp;
<a href="#-models--free-local-ollama"><b>🧠 Free Local AI</b></a>
&nbsp;·&nbsp;
<a href="#-safety-first-architecture"><b>🛡️ Safety</b></a>
</p>

</div>

## 🎬 Live Demo on Windows 11

https://github.com/user-attachments/assets/c665db25-0a4a-426a-8726-0583258709b2

> *"Open Chrome and search for weather in Mumbai"* — Freefall captures your Windows 11 screen in **\~16 ms**, plans each step, launches Chrome, highlights targets with a click-through overlay, types, and executes hands-free.

## 🔥 Why Freefall for Windows?

Upstream [**walidboulanouar/freefall**](https://github.com/walidboulanouar/freefall) (39,000+ ⭐) became the breakout open-source alternative to OpenAI Skydive—but its full desktop app was built in **Apple Swift for macOS**.

**Freefall for Windows** brings the complete **`v0.3.0`** experience natively to **Windows 10 & 11**:

* ⚡ **Native Rust + Tauri v2 Desktop App** — tiny WebView2 floating popover + system tray icon (no 300 MB Electron app).

* 🪟 **True Win32 Native Engine** — Windows Graphics Capture (`WGC`, \~16 ms frames), Windows `UI Automation`, `SendInput` mouse/keyboard control, `ShellExecuteW` app launching, and click-through transparent `x-draw` overlays.

* 🎙️ **Voice + Gemini Live + Full-Duplex Beta** — push-to-talk hotkey (`Ctrl+Space`), 24 kHz PCM16 Live voice playback with barge-in, and silent-mic detection.

* 🔒 **Zero Lock-In, 100% Local-First** — API keys stay in **Windows Credential Manager**, your loopback brain is locked with **mutual HMAC-SHA256** (`FREEFALL_OWNER_TOKEN`), and you can run **100% offline for free** with Ollama.

## 🖥️ Full macOS `v0.3.0` Parity on Windows

| Feature | macOS Freefall `v0.3.0` | **Freefall for Windows `v0.3.0-beta.1`** | 
| ----- | ----- | ----- | 
| 🪟 Floating Tray App + Non-Intrusive Popover | SwiftUI / AppKit | **Rust + Tauri v2 (WebView2, non-maximizable)** | 
| 🎯 Click-Through Screen Highlight Overlay (`x-draw`) | Cocoa Overlay | **Transparent Win32 Click-Through Overlay** | 
| 📸 Low-Latency Screen Capture | ScreenCaptureKit | **Windows Graphics Capture (`WGC`, \~16 ms)** | 
| 🖱️ Real Mouse, Keyboard & UI Tree Control | CGEvent / AX | **Win32 `SendInput` + UI Automation** | 
| 🎙️ Push-to-Talk + Gemini Live + Full-Duplex Beta | ✅ | **✅ (24 kHz PCM16 + Barge-in)** | 
| 🛡️ All 4 Modes (`Dry-run`, `Guide`, `Background`, `Drive`) | ✅ | **✅ + Instant `Esc × 2` Kill-Switch** | 
| 🔐 Private Mode (Single-App Isolation) | ✅ | **✅ (`EnumWindows` Window Picker)** | 
| 🔑 Secure OS Credential Storage | macOS Keychain | **Windows Credential Manager** | 
| 🔏 Mutual HMAC-SHA256 Brain Lock (`v0.3.0`) | ✅ | **✅ (`FREEFALL_OWNER_TOKEN`)** | 
| 🔁 Routines, Per-App Notes & 200-Task History | ✅ | **✅** | 

## ⚡ Quick Start

### Option 1: Download Pre-Built Windows Binary *(Recommended)*

1. Download **`freefall-windows-x64.zip`** from [Releases](https://www.google.com/search?q=https%3A%2F%2Fgithub.com%2Fvoyager67%2Ffreefall-windows%2Freleases) and extract it.

2. Make sure **Python 3.11+** is installed, then install the local brain once in PowerShell:

   ```
   python -m venv .venv
   .\.venv\Scripts\python.exe -m pip install -e ".[voice]"
   
   ```

3. Run **`freefall-desktop.exe`** → open **Settings** → pick a provider (**Gemini**, **OpenAI**, **Anthropic**, **OpenRouter**, or **Local Ollama**) → save your key → click **Save & Restart Brain**.

4. Switch to **Drive** mode, type or speak any task, and watch Freefall work.

### Option 2: Build From Source on Windows 10 / 11

Requires **Python 3.11+**, **Rust 1.85+ (MSVC)**, and **Visual Studio C++ Build Tools**:

```
git clone https://github.com/voyager67/freefall-windows.git
cd freefall-windows
powershell -ExecutionPolicy Bypass -File scripts/build-windows.ps1
powershell -ExecutionPolicy Bypass -File scripts/run-freefall-windows.ps1

```

### Option 3: Pre-Built Windows App (No Rust Needed)

1. Download **`freefall-windows-x64.zip`** from [**Releases**](https://github.com/voyager67/freefall-windows/releases) and extract it.
2. Make sure [Python 3.11+](https://www.python.org/downloads/) is installed, then install the Freefall brain once in PowerShell:

   ```powershell
   pip install git+https://github.com/voyager67/freefall-windows.git
   ```

## 🧠 Models & Free Local Ollama

Freefall is **100% Bring-Your-Own-Key (BYOK) or Local**—no subscription, no middleman proxy:

| Provider | Default Model | Notes | 
| ----- | ----- | ----- | 
| **Google Gemini** | `gemini-3.5-flash-lite` | Free tier via [Google AI Studio](https://www.google.com/search?q=https%3A%2F%2Faistudio.google.com%2Fapikey) + powers **Gemini Live** voice | 
| **Local (Ollama)** | `qwen3-vl:4b-instruct` | **100% free & offline** — run `ollama pull qwen3-vl:4b-instruct` | 
| **OpenAI** | `gpt-6-luna` | Or any OpenAI vision model | 
| **Anthropic** | Claude vision models | Strong multi-step reasoning & UI accuracy | 
| **OpenRouter** | Any vision model | One API key for dozens of models | 

## 🛡️ Safety-First Architecture

Freefall is designed so **you are always in physical control**:

| Safety Layer | How It Protects You | 
| ----- | ----- | 
| **4 Execution Modes** | Start in **`Dry-run`** (plan only) or **`Guide`** (draw highlights only), or step up to **`Background`** (single-app UIA) and **`Drive`** (full mouse/keyboard). | 
| **Instant Physical Takeover** | Nudging your mouse, pressing a key, or tapping **`Esc` twice** aborts the active task immediately. | 
| **Risky-Action Confirmation** | Prompts with an interactive **Allow / Deny** banner before sending messages, deleting files, submitting forms, or touching password fields. | 
| **Zero Plaintext API Keys** | All keys are stored natively inside **Windows Credential Manager**. | 
| **Loopback Ownership Proof** | The managed Python brain (`127.0.0.1:8765`) enforces mutual HMAC-SHA256 authentication (`FREEFALL_OWNER_TOKEN`) so no other local process can hijack it. | 

## 🤝 Attribution & License

Built directly on top of the MIT-licensed [**walidboulanouar/freefall**](https://github.com/walidboulanouar/freefall) (`v0.3.0`) Python brain and Rust client core, with a native Windows 10/11 Tauri v2 desktop application layered cleanly on top.

Released under the [MIT License](https://www.google.com/search?q=LICENSE).

<div align="center">

### ⭐ Star History

<a href="https://star-history.com/#voyager67/freefall-windows&Date">
<img src="https://api.star-history.com/svg?repos=voyager67/freefall-windows&type=Date" alt="Star History Chart" width="600" />
</a>

<br /><br />

**If Freefall for Windows saved you time, drop a ⭐ on this repo so more Windows users can find it!**

</div>
