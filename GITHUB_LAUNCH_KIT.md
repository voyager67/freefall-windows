# GitHub Launch Kit — `voyager67/freefall-windows`

Everything below is ready to copy-paste when publishing `freefall-windows` on GitHub.

---

## 1. Repository Settings (GitHub → Settings / About)

- **Repository name**: `freefall-windows`
- **About Description**:
  > Native Windows 11 desktop alternative to OpenAI Skydive (built on Freefall). Voice + screen AI agent with Rust/Tauri tray UI, UI Automation background mode, x-draw overlay, and any model (Gemini, Claude, GPT, Ollama).
- **Topics** (paste into GitHub About → Topics):
  `openai-skydive` `skydive-alternative` `freefall` `windows-11` `computer-use` `desktop-agent` `voice-assistant` `tauri` `rust` `ui-automation` `ollama` `open-source`

---

## 2. First Push & Automatic Release Commands (PowerShell)

After unzipping `freefall-windows.zip` to `C:\freefall` and creating an empty public repo `voyager67/freefall-windows` on GitHub:

```powershell
cd C:\freefall
git init
git branch -M main
git add .
git commit -m "feat: native Windows 11 desktop app for Freefall (Tauri v2 + Rust + Python brain)"
git remote add origin https://github.com/voyager67/freefall-windows.git
git push -u origin main

# Trigger GitHub Actions to build & publish freefall-windows-x64.zip automatically:
git tag v0.3.0-beta.1
git push origin v0.3.0-beta.1
```

---

## 3. Release Notes Template (`v0.3.0-beta.1`)

**Title**: `Freefall for Windows v0.3.0-beta.1 — Full Native Windows Desktop App`

**Highlights**:
- Native **Rust + Tauri v2** system tray app (`freefall-desktop.exe`) + headless CLI (`freefall-windows.exe`) — zero Node.js required.
- Full macOS feature parity: 3-step onboarding, Dry-run / Background (UI Automation) / Drive (`SendInput` + consent) / Guide (`x-draw`) modes, and Private single-app capture (`Windows.Graphics.Capture`).
- Native **Windows Credential Manager** API key storage (`Freefall/<ACCOUNT>`).
- Fullscreen transparent click-through overlay for companion cursor + all `x-draw` shapes and glass cards.
- Global push-to-talk (`Ctrl+Space`), Live voice-out playback with barge-in, offline Windows TTS, per-app notes, routines, and 200-task history.
- Built on [`walidboulanouar/freefall`](https://github.com/walidboulanouar/freefall) (MIT License).

---

## 4. Launch Post Templates

### X / Twitter
> OpenAI Skydive launched Mac-only, and Freefall blew up to 24k+ stars — so I built **freefall-windows**: a native Rust + Tauri v2 desktop app for Windows 10/11.
>
> • Background mode via Windows UI Automation (doesn't hijack your mouse)
> • Click-through live `x-draw` overlay + companion cursor
> • Windows Credential Manager for API keys
> • Works with Gemini, Claude, GPT, OpenRouter, or local Ollama
> • `Esc ×2` kill switch enforced in code
>
> MIT open source: https://github.com/voyager67/freefall-windows

### Reddit (`r/LocalLLaMA`, `r/Windows11`, `r/opensource`)
**Title**: `freefall-windows: Native Rust + Tauri v2 Windows 11 desktop alternative to OpenAI Skydive (MIT, works with Ollama / Gemini / Claude / GPT)`

### Hacker News (`Show HN`)
**Title**: `Show HN: Freefall-Windows – Native Rust/Tauri Windows 11 desktop port of Freefall (MIT)`
