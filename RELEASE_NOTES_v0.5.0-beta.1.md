# Freefall for Windows `v0.5.0-beta.1` — Live Talk-While-Acting & Autonomy Upgrade

> **Community Edition:** Independent, unofficial Windows desktop edition built on top of [walidboulanouar/freefall](https://github.com/walidboulanouar/freefall) (MIT).

## What's New in `v0.5.0-beta.1`

### 🎙️ Live Talk-While-Acting & Adaptive Voice
- **Adaptive Noise-Floor VAD (`AdaptiveRoomVad`)**: Calibrates continuously to your room's ambient noise floor (3-second rolling ring buffer using the 7th-quietest frame) with keystroke-spike rejection and 280 ms pre-roll — no more static threshold false triggers from typing or fan noise.
- **Held Interjection & Backchannel Audio Ducking**: Speak naturally *while* Freefall is acting or talking. On speech onset, playback smoothly ducks to 15% and the floating pill glows amber (`Listening (hold)`) without killing your task on a cough or background noise. Once sustained speech (`>= 220 ms`) is confirmed, Freefall interrupts and immediately steers to your new instruction.
- **Live 5-Bar Mic Level Meter**: Visualizes live voice pickup right inside the topbar and compact floating pill.
- **Speculative Completion Audio Gate (`CompletionAudioGate`)**: Buffers outgoing Live Duplex TTS audio/transcript (capped at 2.5 s / 256 KiB) while `act()` is in-flight so Freefall never says *"Done!"* before an action completes, dropping cleanly on barge-in or spoken `"stop"`.

### 🧠 Deeper Autonomy & Zero-API-Key Controls
- **3-Level A-B-A-B Oscillation Reflection (`OscillationDetector`)**: Detects alternating ping-pong loops across turns (not just identical repeats) with escalating self-healing strategy-pivot hints before stopping cleanly as stuck.
- **128-Entry LIFO Deterministic `ActionJournal`**: Tracks reversible desktop commands (`scroll`, `type`, `zoom`, `snap`, `tab`, `media`) for zero-LLM deterministic undo synthesis.
- **Zero-LLM Numbered Badge Commands (`click 1..48`, `focus N`, `hide numbers`)**: Instant element-index commands routed through Freefall's UI Automation element table + high-contrast `[1..48]` Set-of-Marks badge rendering in `overlay.js`.

### 🛡️ Windows 11 Input & Takeover Hardening
- **Windows 11 Scroll/Touchpad Self-Takeover Fix**: Uses `LLMHF_INJECTED` vs `LLMHF_LOWER_IL_INJECTED` with an armed `SyntheticGuard` around `SendInput` so Windows 11 drivers that strip `dwExtraInfo` never cause false self-interruptions, while lower-IL / external input always triggers takeover.
- **Gamepad VK Filtering (`0xC3–0xDA`)**: Controller drift or background gamepad input never interrupts desktop typing or acting.

## Verification
- `cargo test --locked -p freefall-protocol -p freefall-client-core -p freefall-windows` — **0 failures**
- `RUSTFLAGS="-D warnings" cargo check --locked --target x86_64-pc-windows-msvc` (both `clients/` workspace and `freefall-desktop v0.5.0-beta.1`) — **0 errors, 0 warnings**
- `pytest` (`test_v05_autonomy.py`, `test_instant.py`, `test_version.py`, `test_live.py`, `test_brain.py`) — **100% passing**
- `node --check` on `app.js` & `overlay.js` — **0 syntax errors**
