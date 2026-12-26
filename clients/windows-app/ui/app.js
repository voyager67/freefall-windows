// Freefall Desktop App for Windows — Main Popover, Onboarding, Voice, History, Routines & Settings

const invoke = (cmd, args = {}) => window.__TAURI__.core.invoke(cmd, args);
const listen = (ev, cb) => window.__TAURI__.event.listen(ev, cb);

const $ = (id) => document.getElementById(id);
function escHtml(v) {
  return String(v ?? "")
    .replace(/&/g, "&amp;")
    .replace(/</g, "&lt;")
    .replace(/>/g, "&gt;")
    .replace(/"/g, "&quot;")
    .replace(/'/g, "&#39;");
}

let appState = {
  settings: null,
  providers: [],
  keys_saved: {},
  app_notes: {},
  routines: [],
  history: [],
  brain_log_path: "",
  activeTask: null,
  stepsById: new Map(),
  connected: false,
  liveOn: false,
  taskStartedMs: null,
  confirmId: null,
  confirmTimer: null,
  pendingRoutine: null,
};

// ------------------------------------------------------------------ Web Audio 24 kHz PCM16 Mic Capture
let micStream = null;
let audioCtx = null;
let processor = null;
let isRecording = false;
let micStarting = false;
let micPeak = 0;
let micStartedMs = 0;

function downsampleTo24kPcm16(float32, inputRate) {
  const targetRate = 24000;
  const ratio = inputRate / targetRate;
  const newLen = Math.max(1, Math.floor(float32.length / ratio));
  const pcm = new Int16Array(newLen);
  for (let i = 0; i < newLen; i++) {
    const idx = Math.min(float32.length - 1, Math.floor(i * ratio));
    const s = Math.max(-1, Math.min(1, float32[idx]));
    pcm[i] = s < 0 ? s * 0x8000 : s * 0x7fff;
  }
  return Array.from(new Uint8Array(pcm.buffer));
}

async function startMic() {
  if (isRecording || micStarting) return;
  micStarting = true;
  try {
    if (!appState.connected) {
      const note = await invoke("connect_session");
      appendLog(note);
      await new Promise((r) => setTimeout(r, 250));
    }
    micStream = await navigator.mediaDevices.getUserMedia({
      audio: {
        echoCancellation: true,
        noiseSuppression: true,
        autoGainControl: true,
      },
    });
    audioCtx = new (window.AudioContext || window.webkitAudioContext)();
    if (audioCtx.state === "suspended") await audioCtx.resume();
    const src = audioCtx.createMediaStreamSource(micStream);
    processor = audioCtx.createScriptProcessor(4096, 1, 1);
    micPeak = 0;
    micStartedMs = Date.now();
    processor.onaudioprocess = (e) => {
      if (!isRecording) return;
      const samples = e.inputBuffer.getChannelData(0);
      for (let i = 0; i < samples.length; i += 8) {
        const a = Math.abs(samples[i]);
        if (a > micPeak) micPeak = a;
      }
      const bytes = downsampleTo24kPcm16(samples, audioCtx.sampleRate);
      invoke("send_audio_chunk", { pcm: bytes }).catch(() => {});
    };
    const silentSink = audioCtx.createGain();
    silentSink.gain.value = 0;
    src.connect(processor);
    processor.connect(silentSink);
    silentSink.connect(audioCtx.destination);
    isRecording = true;
    $("btn-ptt").classList.add("recording");
    $("btn-ptt").textContent = "🎤 Listening...";
    setActivity("Listening", true);
    window.speechSynthesis?.cancel();
  } catch (err) {
    appendLog(`Microphone error: ${err.message || err}`);
  } finally {
    micStarting = false;
  }
}

async function stopMic(sendEnd = true) {
  if (!isRecording) return;
  isRecording = false;
  $("btn-ptt").classList.remove("recording");
  $("btn-ptt").textContent = "🎤 Hold to Talk";
  if (processor) { processor.disconnect(); processor = null; }
  if (audioCtx) { await audioCtx.close().catch(() => {}); audioCtx = null; }
  if (micStream) { micStream.getTracks().forEach((t) => t.stop()); micStream = null; }
  if (Date.now() - micStartedMs > 1000 && micPeak < 0.0005) {
    appendLog("Microphone appears silent — check Windows microphone privacy settings or input device.");
  }
  if (sendEnd) {
    invoke("send_audio_end").catch((e) => appendLog(`audio end: ${e}`));
  }
}

let playbackCtx = null;
let playbackGain = null;
let nextPlayTime = 0;

function stopVoiceOut() {
  if (playbackCtx) {
    playbackCtx.close().catch(() => {});
    playbackCtx = null;
    playbackGain = null;
    nextPlayTime = 0;
  }
}

function duckVoiceOut(ducked) {
  if (!playbackCtx || !playbackGain) return;
  try {
    const target = ducked ? 0.15 : 1.0;
    playbackGain.gain.setTargetAtTime(target, playbackCtx.currentTime, 0.03);
  } catch (_) {}
}

function playVoiceOutPcm(bytes) {
  if (!bytes || bytes.length < 2) return;
  try {
    if (!playbackCtx) {
      playbackCtx = new (window.AudioContext || window.webkitAudioContext)({ sampleRate: 24000 });
      playbackGain = playbackCtx.createGain();
      playbackGain.gain.value = 1.0;
      playbackGain.connect(playbackCtx.destination);
      nextPlayTime = playbackCtx.currentTime;
    }
    if (playbackCtx.state === "suspended") {
      playbackCtx.resume().catch(() => {});
    }
    const u8 = new Uint8Array(bytes);
    const samples = Math.floor(u8.byteLength / 2);
    const dv = new DataView(u8.buffer, u8.byteOffset, u8.byteLength);
    const buf = playbackCtx.createBuffer(1, samples, 24000);
    const ch = buf.getChannelData(0);
    for (let i = 0; i < samples; i++) {
      ch[i] = dv.getInt16(i * 2, true) / 32768.0;
    }
    const src = playbackCtx.createBufferSource();
    src.buffer = buf;
    src.connect(playbackGain || playbackCtx.destination);
    const startAt = Math.max(playbackCtx.currentTime, nextPlayTime);
    src.start(startAt);
    nextPlayTime = startAt + buf.duration;
  } catch (_) {}
}

function speakText(text) {
  if (!appState.settings?.speak_replies || !window.speechSynthesis || !text) return;
  window.speechSynthesis.cancel();
  const u = new SpeechSynthesisUtterance(text);
  window.speechSynthesis.speak(u);
}

// ------------------------------------------------------------------ UI Helpers
function setActivity(label, active = false) {
  const pill = $("activity-pill");
  pill.textContent = label;
  pill.classList.toggle("active", active);
}

function appendLog(msg) {
  const box = $("log-box");
  const line = document.createElement("div");
  line.textContent = `[${new Date().toLocaleTimeString()}] ${msg}`;
  box.prepend(line);
  while (box.children.length > 30) box.lastChild.remove();
}

function switchTab(name) {
  document.querySelectorAll(".tab").forEach((b) => b.classList.toggle("active", b.dataset.tab === name));
  ["popover", "routines", "history", "settings"].forEach((t) => {
    $(`tab-${t}`).classList.toggle("hidden", t !== name);
  });
}

function renderProviders(selectEl, selected) {
  selectEl.innerHTML = "";
  for (const p of appState.providers) {
    const opt = document.createElement("option");
    opt.value = p.name;
    opt.textContent = p.name;
    if (p.name === selected) opt.selected = true;
    selectEl.appendChild(opt);
  }
}

function providerMeta(name) {
  return appState.providers.find((p) => p.name === name) || appState.providers[0];
}

function cleanApiKey(raw) {
  return (raw || "").trim().replace(/^["']+|["']+$/g, "").trim();
}

function renderKeysList() {
  const wrap = $("keys-list");
  // Preserve any unsaved text the user typed into key inputs across re-renders.
  const drafts = {};
  wrap.querySelectorAll("input[data-acc]").forEach((inp) => {
    if (inp.value) drafts[inp.dataset.acc] = inp.value;
  });
  wrap.innerHTML = "";
  for (const p of appState.providers) {
    if (!p.key_account) continue;
    const saved = !!appState.keys_saved[p.key_account];
    const row = document.createElement("div");
    row.className = "row gap";
    row.innerHTML = `
      <span style="width:90px;font-weight:600;">${p.name}</span>
      <input type="password" placeholder="${saved ? "•••••••• (Saved in Windows Credential Manager)" : p.key_hint}" class="grow" data-acc="${p.key_account}" />
      ${saved ? `<span class="small" style="color:#4ade80;font-weight:600;">Saved ✓</span>` : ""}
      <button class="btn ghost small" data-save="${p.key_account}">Save</button>
      ${saved ? `<button class="btn ghost small" data-del="${p.key_account}">✕</button>` : ""}
    `;
    const inp = row.querySelector("input[data-acc]");
    if (inp && drafts[p.key_account]) inp.value = drafts[p.key_account];
    wrap.appendChild(row);
  }
  wrap.querySelectorAll("[data-save]").forEach((btn) => {
    btn.addEventListener("click", async () => {
      const acc = btn.dataset.save;
      const input = wrap.querySelector(`input[data-acc="${acc}"]`);
      const val = cleanApiKey(input.value);
      if (!val) return;
      try {
        appState.keys_saved = await invoke("save_api_key", { account: acc, secret: val });
        input.value = "";
        await refreshStateFromBackend();
        appendLog(`Saved ${acc} in Windows Credential Manager.`);
      } catch (e) {
        appendLog(`Key save failed: ${e}`);
      }
    });
  });
  wrap.querySelectorAll("[data-del]").forEach((btn) => {
    btn.addEventListener("click", async () => {
      const acc = btn.dataset.del;
      appState.keys_saved = await invoke("delete_api_key", { account: acc });
      renderKeysList();
      appendLog(`Removed ${acc} from Windows Credential Manager.`);
    });
  });
}

function renderAppNotes() {
  const wrap = $("notes-list");
  wrap.innerHTML = "";
  const entries = Object.entries(appState.app_notes || {});
  if (!entries.length) {
    wrap.innerHTML = `<div class="muted small">No per-app notes saved.</div>`;
    return;
  }
  for (const [appName, list] of entries) {
    list.forEach((note, idx) => {
      const row = document.createElement("div");
      row.className = "row gap";
      row.innerHTML = `<span class="pill">${escHtml(appName)}</span><span class="grow small">${escHtml(note)}</span><button class="btn ghost small">✕</button>`;
      row.querySelector("button").addEventListener("click", async () => {
        appState.app_notes = await invoke("remove_app_note", { appName, index: idx });
        renderAppNotes();
      });
      wrap.appendChild(row);
    });
  }
}

function renderRoutines() {
  const wrap = $("routines-list");
  wrap.innerHTML = "";
  if (!appState.routines.length) {
    wrap.innerHTML = `<div class="muted small">No saved routines yet.</div>`;
    return;
  }
  for (const r of appState.routines) {
    const card = document.createElement("div");
    card.className = "card-box";
    card.innerHTML = `
      <div class="row gap">
        <strong class="grow">${escHtml(r.name)}</strong>
        ${r.app ? `<span class="pill">${escHtml(r.app)}</span>` : ""}
        <button class="btn primary small" data-run>Run</button>
        <button class="btn ghost small" data-del>✕</button>
      </div>
    `;
    card.querySelector("[data-run]").addEventListener("click", () => {
      switchTab("popover");
      dispatchRequest(`run ${r.name}`, true, false);
    });
    card.querySelector("[data-del]").addEventListener("click", async () => {
      appState.routines = await invoke("delete_routine", { name: r.name });
      renderRoutines();
    });
    wrap.appendChild(card);
  }
}

function renderHistory() {
  const wrap = $("history-list");
  wrap.innerHTML = "";
  if (!appState.history.length) {
    wrap.innerHTML = `<div class="muted small">No tasks recorded yet.</div>`;
    return;
  }
  for (const h of appState.history.slice(0, 50)) {
    const card = document.createElement("div");
    card.className = "card-box";
    const when = new Date(h.started_ms).toLocaleTimeString();
    card.innerHTML = `
      <div class="row gap">
        <strong class="grow">${escHtml(h.title || "(untitled)")}</strong>
        <span class="pill">${escHtml(h.state)}</span>
        <button class="btn ghost small" data-replay title="Replay task">↻</button>
      </div>
      <div class="muted small">${escHtml(h.mode)} · ${escHtml(when)} · ${(h.steps || []).length} steps</div>
    `;
    card.querySelector("[data-replay]").addEventListener("click", () => {
      switchTab("popover");
      dispatchRequest(h.title, false, true);
    });
    wrap.appendChild(card);
  }
}

function renderSteps() {
  const wrap = $("steps-list");
  wrap.innerHTML = "";
  for (const s of appState.stepsById.values()) {
    const el = document.createElement("div");
    el.className = `step-item ${s.ok === true ? "ok" : s.ok === false ? "err" : ""}`;
    const clocks = s.clock
      ? `see ${ms(s.clock.obs)} · think ${ms(s.clock.inf)} · act ${ms(s.clock.disp)} · fb ${ms(s.clock.fb)}`
      : s.via || "running...";
    el.innerHTML = `
      <div class="step-line">${escHtml(s.line || s.cmd_id)}</div>
      <div class="step-meta"><span>${escHtml(s.error || clocks)}</span><span>${s.ok === true ? "✓" : s.ok === false ? "✕" : "…"}</span></div>
    `;
    wrap.appendChild(el);
  }
}

function ms(v) {
  return typeof v === "number" ? `${Math.round(v)}ms` : "–";
}

async function refreshRunningApps() {
  const apps = await invoke("list_running_apps");
  const sel = $("sel-target-app");
  sel.innerHTML = "";
  if (!apps.length) {
    sel.innerHTML = `<option value="">No visible windows found</option>`;
    return;
  }
  for (const a of apps) {
    const opt = document.createElement("option");
    opt.value = a.exe;
    opt.textContent = `${a.display_name} (${a.exe}.exe)`;
    if (appState.settings?.target_app?.toLowerCase() === a.exe.toLowerCase()) opt.selected = true;
    sel.appendChild(opt);
  }
  if (!appState.settings.target_app && apps.length) {
    appState.settings.target_app = apps[0].exe;
  }
}

function applySettingsToUI() {
  const s = appState.settings;
  document.querySelectorAll("#mode-switch .seg").forEach((b) => {
    b.classList.toggle("active", b.dataset.mode === s.mode);
  });
  $("demo-banner").classList.toggle("hidden", s.provider !== "Demo");
  $("chk-private").checked = !!s.private_mode;
  $("private-picker").classList.toggle("hidden", !s.private_mode);

  renderProviders($("set-provider"), s.provider);
  $("set-model").value = s.model || "";
  $("set-speak").checked = !!s.speak_replies;
  if ($("set-wake-word")) $("set-wake-word").checked = !!s.wake_word_enabled;
  if ($("set-unlimited-turns")) $("set-unlimited-turns").checked = s.unlimited_turns !== false;
  if ($("set-fast-settle")) $("set-fast-settle").checked = !!s.fast_settle;
  $("set-stt-mode").value = s.stt_mode || "cloud";
  $("set-stt-lang").value = s.stt_language || "";
  $("set-confirm-risky").checked = !!s.confirm_risky;
  $("set-drive-consent").checked = !!s.drive_consent;
  $("set-app-notes-en").checked = !!s.app_notes_enabled;
  $("set-autostart").checked = !!s.auto_start_brain;
  $("set-brain-url").value = s.brain_url || "";
  $("set-live-provider").value = s.live_provider || "";
  $("set-live-duplex").checked = !!s.live_duplex;
  $("brain-log-path").textContent = `Brain log: ${appState.brain_log_path}`;
  renderKeysList();
  renderAppNotes();
  renderRoutines();
  renderHistory();
}

// ------------------------------------------------------------------ Onboarding
function showOnboarding(show) {
  $("onboarding-view").classList.toggle("hidden", !show);
  $("main-tabs").classList.toggle("hidden", show);
  if (show) {
    ["popover", "routines", "history", "settings"].forEach((t) => $(`tab-${t}`).classList.add("hidden"));
    setOnbStep(1);
    invoke("run_doctor_check").then((d) => {
      $("doctor-box").innerHTML = `
        <div><strong>Python brain:</strong> <code>${escHtml(d.python_path)}</code></div>
        <div><strong>Loopback brain:</strong> ${d.brain_reachable ? "Running ✓" : "Will auto-start on launch"}</div>
      `;
    });
    renderProviders($("onb-provider"), appState.settings.provider);
    syncOnbProviderFields();
  } else {
    switchTab("popover");
  }
}

function setOnbStep(n) {
  [1, 2, 3].forEach((i) => {
    $(`onb-step-${i}`).classList.toggle("hidden", i !== n);
    $(`sdot-${i}`).classList.toggle("active", i <= n);
  });
}

function syncOnbProviderFields() {
  const p = providerMeta($("onb-provider").value);
  $("onb-model").value = p.default_model;
  $("onb-key-wrap").classList.toggle("hidden", !p.key_account);
  if (p.key_account) {
    $("onb-key-label").textContent = `${p.name} API Key (${p.key_account})`;
    $("onb-key-hint").textContent = p.key_hint;
  }
}

async function refreshStateFromBackend() {
  const init = await invoke("get_initial_state");
  appState.settings = init.settings;
  appState.providers = init.providers;
  appState.keys_saved = init.keys_saved;
  appState.app_notes = init.app_notes;
  appState.routines = init.routines;
  appState.history = init.history;
  appState.brain_log_path = init.brain_log_path;
  applySettingsToUI();
}

// ------------------------------------------------------------------ Event Listeners & Bootstrap
async function boot() {
  await refreshStateFromBackend();
  await refreshRunningApps();

  // Tabs
  document.querySelectorAll(".tab").forEach((b) => b.addEventListener("click", () => switchTab(b.dataset.tab)));
  $("link-pick-model").addEventListener("click", (e) => { e.preventDefault(); switchTab("settings"); });

  // Onboarding
  $("onb-provider").addEventListener("change", syncOnbProviderFields);
  $("onb-next-1").addEventListener("click", () => setOnbStep(2));
  $("onb-back-2").addEventListener("click", () => setOnbStep(1));
  $("onb-next-2").addEventListener("click", async () => {
    const pName = $("onb-provider").value;
    const p = providerMeta(pName);
    appState.settings.provider = pName;
    appState.settings.model = $("onb-model").value.trim() || p.default_model;
    await invoke("save_settings", { newSettings: appState.settings, restartBrain: false });
    const keyVal = $("onb-key-input").value.trim();
    if (p.key_account && keyVal) {
      appState.keys_saved = await invoke("save_api_key", { account: p.key_account, secret: keyVal });
    }
    setOnbStep(3);
  });
  $("onb-back-3").addEventListener("click", () => setOnbStep(2));
  $("onb-finish").addEventListener("click", async () => {
    appState.settings.onboarding_done = true;
    await invoke("save_settings", { newSettings: appState.settings, restartBrain: false });
    showOnboarding(false);
    applySettingsToUI();
    try {
      const note = await invoke("connect_session");
      appendLog(note);
      setTimeout(() => invoke("send_request", { text: "hi", routineOnly: false, replay: false }), 600);
    } catch (e) {
      appendLog(`Connect error: ${e}`);
    }
  });
  $("btn-reopen-onb").addEventListener("click", () => showOnboarding(true));

  // Mode switcher (with Drive Consent Modal)
  document.querySelectorAll("#mode-switch .seg").forEach((btn) => {
    btn.addEventListener("click", async () => {
      const targetMode = btn.dataset.mode;
      if (targetMode === "drive" && !appState.settings.drive_consent) {
        $("drive-modal").classList.remove("hidden");
        return;
      }
      appState.settings.mode = targetMode;
      applySettingsToUI();
      await invoke("save_settings", { newSettings: appState.settings, restartBrain: false });
      invoke("connect_session").catch((e) => appendLog(`Reconnect: ${e}`));
    });
  });

  $("btn-drive-cancel").addEventListener("click", () => $("drive-modal").classList.add("hidden"));
  $("btn-drive-accept").addEventListener("click", async () => {
    $("drive-modal").classList.add("hidden");
    appState.settings.drive_consent = true;
    appState.settings.mode = "drive";
    applySettingsToUI();
    await invoke("save_settings", { newSettings: appState.settings, restartBrain: false });
    invoke("connect_session").catch((e) => appendLog(`Reconnect: ${e}`));
  });

  // Private mode toggle
  $("chk-private").addEventListener("change", async () => {
    appState.settings.private_mode = $("chk-private").checked;
    if (appState.settings.private_mode) await refreshRunningApps();
    appState.settings.target_app = $("sel-target-app").value || null;
    applySettingsToUI();
    await invoke("save_settings", { newSettings: appState.settings, restartBrain: false });
    invoke("connect_session").catch((e) => appendLog(`Reconnect: ${e}`));
  });
  $("sel-target-app").addEventListener("change", async () => {
    appState.settings.target_app = $("sel-target-app").value || null;
    await invoke("save_settings", { newSettings: appState.settings, restartBrain: false });
    invoke("connect_session").catch(() => {});
  });
  $("btn-refresh-apps").addEventListener("click", refreshRunningApps);

  // Ask form, PTT, Stop, Clear, Live, Reconnect
  $("ask-form").addEventListener("submit", async (e) => {
    e.preventDefault();
    const text = $("ask-input").value.trim();
    if (!text) return;
    $("ask-input").value = "";
    enqueueOrDispatch(text);
  });
  $("ask-input").addEventListener("keydown", (e) => {
    if (e.key === "Enter" && !e.shiftKey) {
      e.preventDefault();
      $("ask-form").requestSubmit();
    }
  });
  $("btn-ptt").addEventListener("mousedown", startMic);
  $("btn-ptt").addEventListener("mouseup", () => stopMic(true));
  $("btn-ptt").addEventListener("mouseleave", () => { if (isRecording) stopMic(true); });
  $("btn-stop").addEventListener("click", () => {
    hardStopLocalLoops("stop button");
    invoke("stop_session");
  });
  $("btn-clear-draw").addEventListener("click", () => invoke("clear_drawings"));
  $("btn-reconnect").addEventListener("click", () => {
    invoke("connect_session").then(appendLog).catch((e) => appendLog(`Connect failed: ${e}`));
  });
  $("btn-live").addEventListener("click", async () => {
    const nextOn = !appState.liveOn;
    try {
      if (nextOn && !appState.connected) {
        const note = await invoke("connect_session");
        appendLog(note);
        await new Promise((r) => setTimeout(r, 300));
      }
      appState.liveOn = nextOn;
      if (appState.liveOn && v04State.wakeOn) {
        await setWakeWord(false);
      }
      $("btn-live").classList.toggle("live-on", appState.liveOn);
      await invoke("set_live_mode", { on: appState.liveOn });
      if (appState.liveOn) startMic();
      else {
        stopMic(false);
        stopVoiceOut();
      }
    } catch (e) {
      appState.liveOn = false;
      $("btn-live").classList.remove("live-on");
      appendLog(`Live error: ${e}`);
    }
  });

  // Routine candidate banner
  $("btn-routine-dismiss").addEventListener("click", () => {
    appState.pendingRoutine = null;
    $("routine-banner").classList.add("hidden");
  });
  $("btn-routine-save").addEventListener("click", async () => {
    if (!appState.pendingRoutine) return;
    const { title, plan } = appState.pendingRoutine;
    appState.routines = await invoke("save_routine", {
      routine: { name: title.slice(0, 60), app: appState.settings.target_app || null, plan },
    });
    appState.pendingRoutine = null;
    $("routine-banner").classList.add("hidden");
    renderRoutines();
    appendLog(`Saved routine "${title.slice(0, 60)}".`);
  });

  // Confirmation banner
  $("btn-confirm-approve").addEventListener("click", () => finishConfirm(true));
  $("btn-confirm-deny").addEventListener("click", () => finishConfirm(false));

  // Settings save
  $("set-provider").addEventListener("change", () => {
    const p = providerMeta($("set-provider").value);
    $("set-model").value = p.default_model;
  });
  $("btn-save-settings").addEventListener("click", async () => {
    appState.settings.provider = $("set-provider").value;
    appState.settings.model = $("set-model").value.trim();
    appState.settings.speak_replies = $("set-speak").checked;
    if ($("set-wake-word")) appState.settings.wake_word_enabled = $("set-wake-word").checked;
    if ($("set-unlimited-turns")) appState.settings.unlimited_turns = $("set-unlimited-turns").checked;
    if ($("set-fast-settle")) appState.settings.fast_settle = $("set-fast-settle").checked;
    appState.settings.stt_mode = $("set-stt-mode").value;
    appState.settings.stt_language = $("set-stt-lang").value.trim();
    appState.settings.confirm_risky = $("set-confirm-risky").checked;
    appState.settings.drive_consent = $("set-drive-consent").checked;
    appState.settings.app_notes_enabled = $("set-app-notes-en").checked;
    appState.settings.auto_start_brain = $("set-autostart").checked;
    appState.settings.brain_url = $("set-brain-url").value.trim();
    appState.settings.live_provider = $("set-live-provider").value.trim();
    appState.settings.live_duplex = $("set-live-duplex").checked;
    try {
      // Auto-save any API key typed into Settings so Save Settings never discards it.
      const keyInputs = $("keys-list").querySelectorAll("input[data-acc]");
      for (const inp of keyInputs) {
        const val = cleanApiKey(inp.value);
        if (val) {
          appState.keys_saved = await invoke("save_api_key", { account: inp.dataset.acc, secret: val });
          inp.value = "";
          appendLog(`Saved ${inp.dataset.acc} in Windows Credential Manager.`);
        }
      }
      const msg = await invoke("save_settings", { newSettings: appState.settings, restartBrain: true });
      applySettingsToUI();
      appendLog(msg);
      switchTab("popover");
    } catch (e) {
      appendLog(`Save/restart failed: ${e}`);
    }
  });

  // Per-app notes
  $("btn-add-note").addEventListener("click", async () => {
    const appName = $("note-app").value.trim();
    const note = $("note-text").value.trim();
    if (!appName || !note) return;
    try {
      appState.app_notes = await invoke("save_app_note", { appName, note });
      $("note-text").value = "";
      renderAppNotes();
    } catch (e) {
      appendLog(e);
    }
  });

  // Routines
  $("routine-form").addEventListener("submit", async (e) => {
    e.preventDefault();
    const name = $("routine-name").value.trim();
    const app = $("routine-app").value.trim() || null;
    if (!name) return;
    appState.routines = await invoke("save_routine", {
      routine: { name, app, plan: { app: app || "", steps: [] } },
    });
    $("routine-name").value = "";
    renderRoutines();
  });

  // History clear
  $("btn-clear-history").addEventListener("click", async () => {
    appState.history = [];
    await invoke("persist_history", { entries: [] });
    renderHistory();
  });

  // Tauri Backend Events
  await listen("ff:status", ({ payload }) => {
    appState.connected = payload.state === "connected";
    const dot = $("conn-dot");
    dot.className = `dot ${payload.state || ""}`;
    $("status-msg").textContent = payload.provider || payload.message || payload.state;
    if (payload.state === "error") appendLog(payload.message);
  });
  await listen("ff:label", ({ payload }) => {
    const active = ["Thinking", "Working", "Waiting", "Listening"].includes(payload.label);
    setActivity(payload.label, active);
    if (payload.detail) appendLog(payload.detail);
    if (payload.label === "Paused") hardStopLocalLoops(payload.detail || "paused");
  });
  await listen("ff:say", ({ payload }) => {
    $("say-box").textContent = payload.text;
    $("say-box").classList.remove("hidden");
    speakText(payload.text);
  });
  await listen("ff:task", ({ payload }) => {
    $("task-title").textContent = `${payload.title} (${payload.state})`;
    const active = payload.state === "active" || payload.state === "queued";
    updateLivePillState(active);
    $("btn-stop").classList.toggle("hidden", !active);
    if (payload.state === "done" && payload.routine) {
      appState.pendingRoutine = { title: payload.title || "Routine", plan: payload.routine };
      $("routine-candidate-msg").textContent = `Save "${(payload.title || "task").slice(0, 40)}" as a routine?`;
      $("routine-banner").classList.remove("hidden");
    }
    if (payload.state === "done" || payload.state === "stopped") {
      appState.history.unshift({
        id: String(payload.task_id),
        title: payload.title,
        state: payload.state,
        mode: appState.settings.mode,
        started_ms: appState.taskStartedMs || Date.now(),
        ended_ms: Date.now(),
        steps: Array.from(appState.stepsById.values()),
      });
      invoke("persist_history", { entries: appState.history.slice(0, 200) }).catch(() => {});
      renderHistory();
    }
  });
  await listen("ff:step_queued", ({ payload }) => {
    updateStepPill(appState.stepsById.size + 1, true);
    appState.stepsById.set(payload.cmd_id, { cmd_id: payload.cmd_id, line: payload.line, ok: null });
    renderSteps();
  });
  await listen("ff:step", ({ payload }) => {
    const cur = appState.stepsById.get(payload.cmd_id) || { cmd_id: payload.cmd_id };
    cur.ok = payload.ok;
    cur.error = payload.error;
    cur.via = payload.observed?.via;
    appState.stepsById.set(payload.cmd_id, cur);
    renderSteps();
  });
  await listen("ff:clock", ({ payload }) => {
    const cur = appState.stepsById.get(payload.cmd_id);
    if (cur) {
      cur.clock = payload;
      renderSteps();
    }
  });
  await listen("ff:confirm", ({ payload }) => {
    appState.confirmId = payload.confirm_id;
    $("confirm-summary").textContent = payload.summary;
    $("confirm-banner").classList.remove("hidden");
    let left = Math.ceil(payload.countdown_s || 15);
    $("confirm-timer").textContent = `${left}s`;
    if (appState.confirmTimer) clearInterval(appState.confirmTimer);
    appState.confirmTimer = setInterval(() => {
      left -= 1;
      $("confirm-timer").textContent = `${Math.max(0, left)}s`;
      if (left <= 0) finishConfirm(false);
    }, 1000);
  });
  await listen("ff:ptt", ({ payload }) => {
    if (payload.active) startMic();
    else stopMic(true);
  });
  await listen("ff:voice_out", ({ payload }) => {
    if (appState.settings && appState.settings.speak_replies === false) return;
    playVoiceOutPcm(payload?.pcm);
  });
  await listen("ff:live", ({ payload }) => {
    if (!payload) return;
    if (payload.type === "state" && payload.data) {
      appState.liveOn = !!payload.data.on;
      $("btn-live").classList.toggle("live-on", appState.liveOn);
      if (payload.data.error) appendLog(`Live error: ${payload.data.error}`);
      if (!appState.liveOn && isRecording) stopMic(false);
    } else if (payload.type === "transcript" && payload.data?.text) {
      $("say-box").textContent = `${payload.data.role === "user" ? "You" : "Freefall"}: ${payload.data.text}`;
      $("say-box").classList.remove("hidden");
    } else if (payload.type === "activity" && payload.data) {
      if (payload.data.interrupted) stopVoiceOut();
      setActivity(payload.data.active ? (payload.data.who === "user" ? "Listening" : "Speaking") : "Idle", !!payload.data.active);
    }
  });
  await listen("ff:log", ({ payload }) => appendLog(payload.text));

  if (!appState.settings.onboarding_done) {
    showOnboarding(true);
  } else {
    invoke("connect_session").then(appendLog).catch((e) => appendLog(`Startup: ${e}`));
  }
}

async function dispatchRequest(text, routineOnly = false, replay = false) {
  if (!text || !text.trim()) return;
  appState.stepsById.clear();
  appState.taskStartedMs = Date.now();
  renderSteps();
  $("say-box").classList.add("hidden");
  $("btn-stop").classList.remove("hidden");
  try {
    if (!appState.connected) {
      const note = await invoke("connect_session");
      appendLog(note);
      await new Promise((r) => setTimeout(r, 350));
    }
    await invoke("send_request", { text, routineOnly, replay });
  } catch (err) {
    appendLog(String(err));
  }
}

function finishConfirm(approved) {
  if (appState.confirmTimer) { clearInterval(appState.confirmTimer); appState.confirmTimer = null; }
  $("confirm-banner").classList.add("hidden");
  if (appState.confirmId) {
    invoke("reply_confirm", { confirmId: appState.confirmId, approved }).catch(() => {});
    appState.confirmId = null;
  }
}

boot();

// ------------------------------------------------------------------ v0.4.0-beta.1 Autonomous Controls
const v04State = {
  wakeOn: false,
  dictationOn: false,
  compactOn: false,
  taskBusy: false,
  taskQueue: [],
  scrollTimer: null,
  scrollDir: "down",
  scrollMs: 900,
  recognizer: null,
};

function updateQueuePill() {
  const pill = $("queue-pill");
  if (!pill) return;
  const n = v04State.taskQueue.length;
  pill.textContent = `${n} queued`;
  pill.classList.toggle("hidden", n === 0);
}

function stopContinuousScroll() {
  if (v04State.scrollTimer) {
    clearInterval(v04State.scrollTimer);
    v04State.scrollTimer = null;
  }
}

function hardStopLocalLoops(reason = "") {
  stopContinuousScroll();
  v04State.dictationOn = false;
  if (v04State.taskQueue.length > 0) {
    v04State.taskQueue.length = 0;
    updateQueuePill();
  }
  if (appState.liveOn) {
    appState.liveOn = false;
    $("btn-live")?.classList.remove("live-on");
    stopMic(false);
  }
  v04State.taskBusy = false;
  updateLivePillState(false);
  document.body.classList.remove("pill-holding");
  window.speechSynthesis?.cancel();
  stopVoiceOut();
  $("btn-stop")?.classList.add("hidden");
  $("btn-compact-stop")?.classList.add("hidden");
  const now = Date.now();
  if (reason && now - (v04State.lastStopLogMs || 0) > 600) {
    v04State.lastStopLogMs = now;
    appendLog(`Safety stop: ${reason}`);
  }
}

function startContinuousScroll(dir = "down", intervalMs = 900) {
  stopContinuousScroll();
  v04State.scrollDir = dir;
  v04State.scrollMs = Math.max(250, Math.min(2500, intervalMs));
  const startedAt = Date.now();
  v04State.scrollTimer = setInterval(() => {
    // Hard 60s safety ceiling so continuous scrolling can never run forever
    if (Date.now() - startedAt > 60000) {
      stopContinuousScroll();
      appendLog("Continuous scroll auto-stopped after 60s safety limit.");
      return;
    }
    invoke("send_request", { text: `scroll ${v04State.scrollDir} 2` }).catch(() => {});
  }, v04State.scrollMs);
}

function splitCompoundRequest(text) {
  const cleaned = (text || "").trim();
  if (!cleaned || /["'\u201c\u201d]/.test(cleaned)) return cleaned ? [cleaned] : [];
  const parts = cleaned.split(/\s+(?:and\s+then|then)\s+/i).map((p) => p.replace(/^[ ,.]+|[ ,.]+$/g, "")).filter(Boolean);
  return parts.length > 1 ? parts : [cleaned];
}

function enqueueOrDispatch(text) {
  const cleaned = (text || "").trim();
  if (!cleaned) return;
  const low = cleaned.toLowerCase().replace(/[.!?]+$/, "").trim();

  // Instant stop/interrupt clears scroll + queue and stops active task
  if (low === "stop" || low === "cancel" || low === "stop everything") {
    stopContinuousScroll();
    v04State.taskQueue.length = 0;
    updateQueuePill();
    window.speechSynthesis?.cancel();
    invoke("stop_session").catch(() => {});
    return;
  }

  // Continuous scroll commands (inspired by Bubbl)
  if (/^scroll\s+(?:(up|down)\s+)?slowly$/.test(low)) {
    const dir = low.includes("up") ? "up" : "down";
    startContinuousScroll(dir, 950);
    speakText("Scrolling slowly. Say faster, slower, or stop.");
    return;
  }
  if (v04State.scrollTimer && (low === "faster" || low === "scroll faster")) {
    startContinuousScroll(v04State.scrollDir, Math.round(v04State.scrollMs * 0.6));
    return;
  }
  if (v04State.scrollTimer && (low === "slower" || low === "scroll slower")) {
    startContinuousScroll(v04State.scrollDir, Math.round(v04State.scrollMs * 1.5));
    return;
  }

  // Continuous dictation toggle
  if (/^(?:start\s+)?dictation\s+on$|^start\s+dictation$/.test(low)) {
    v04State.dictationOn = true;
    speakText("Dictation on. Say Freefall dictation off when done.");
    return;
  }
  if (/^(?:stop\s+)?dictation\s+off$|^stop\s+dictation$/.test(low)) {
    v04State.dictationOn = false;
    speakText("Dictation off.");
    return;
  }

  // Smart compound chaining + multitasking task queue
  const parts = splitCompoundRequest(cleaned);
  if (v04State.taskBusy) {
    for (const part of parts) v04State.taskQueue.push(part);
    updateQueuePill();
    appendLog(`Queued (${v04State.taskQueue.length}): ${cleaned}`);
    return;
  }
  const [first, ...rest] = parts;
  if (rest.length > 0) {
    for (const part of rest) v04State.taskQueue.push(part);
    updateQueuePill();
  }
  dispatchRequest(first, false, false).catch((e) => appendLog(`Request failed: ${e}`));
}

function handleSpokenTranscript(raw) {
  const text = (raw || "").trim();
  if (!text) return;
  const low = text.toLowerCase().replace(/[.!?,]+$/g, "").trim();

  // Barge-in: cut off TTS immediately when user speaks
  window.speechSynthesis?.cancel();

  // Hands-free voice confirmation when confirm banner is visible
  const banner = $("confirm-banner");
  if (banner && !banner.classList.contains("hidden")) {
    if (/^(?:yes|yeah|yep|approve|confirm|allow|go ahead|do it)$/.test(low)) {
      $("btn-confirm-approve")?.click();
      return;
    }
    if (/^(?:no|nope|deny|cancel|stop|don't)$/.test(low)) {
      $("btn-confirm-deny")?.click();
      return;
    }
  }

  // Dictation mode types everything directly until "Freefall dictation off"
  if (v04State.dictationOn) {
    if (/^(?:hey\s+)?freefall[,\s]+(?:stop\s+)?dictation\s+off$|^dictation\s+off$/.test(low)) {
      v04State.dictationOn = false;
      speakText("Dictation off.");
      return;
    }
    const safe = text.replace(/"/g, "'");
    invoke("send_request", { text: `type "${safe}"` }).catch(() => {});
    return;
  }

  // Active continuous scroll responds without repeating wake word
  if (v04State.scrollTimer && /^(?:faster|slower|stop|scroll faster|scroll slower)$/.test(low)) {
    enqueueOrDispatch(low);
    return;
  }

  // Wake word extraction: "Hey Freefall ..." or "Freefall ..."
  const wakeMatch = text.match(/^(?:hey\s+)?free\s*fall[,:\s]+(.+)$/i);
  if (wakeMatch && wakeMatch[1].trim()) {
    enqueueOrDispatch(wakeMatch[1].trim());
  }
}

async function setWakeWord(on) {
  const want = !!on;
  if (want && v04State.wakeStarting) return;
  const wasOn = !!v04State.wakeOn;
  v04State.wakeOn = want;
  updateLivePillState(v04State.taskBusy);
  $("btn-wake")?.classList.toggle("wake-on", v04State.wakeOn);
  if (!v04State.wakeOn) {
    if (v04State.vadProcessor) { try { v04State.vadProcessor.disconnect(); } catch (_) {} v04State.vadProcessor = null; }
    if (v04State.vadCtx) { await v04State.vadCtx.close().catch(() => {}); v04State.vadCtx = null; }
    if (v04State.vadStream) { v04State.vadStream.getTracks().forEach((t) => t.stop()); v04State.vadStream = null; }
    v04State.vadSpeaking = false;
    showMicMeter(false);
    document.body.classList.remove("pill-holding");
    duckVoiceOut(false);
    if (wasOn) appendLog("Hands-free mic OFF.");
    return;
  }
  v04State.wakeStarting = true;
  try {
    if (appState.liveOn) {
      appState.liveOn = false;
      $("btn-live")?.classList.remove("live-on");
      stopMic(false);
      await invoke("set_live_mode", { on: false }).catch(() => {});
    }
    if (!appState.connected) {
      const note = await invoke("connect_session");
      appendLog(note);
      await new Promise((r) => setTimeout(r, 250));
    }
    if (!v04State.wakeOn) return;
    const stream = await navigator.mediaDevices.getUserMedia({
      audio: {
        echoCancellation: true,
        noiseSuppression: true,
        autoGainControl: true,
      },
    });
    if (!v04State.wakeOn) {
      stream.getTracks().forEach((t) => t.stop());
      return;
    }
    const ctx = new (window.AudioContext || window.webkitAudioContext)();
    if (ctx.state === "suspended") await ctx.resume();
    const src = ctx.createMediaStreamSource(stream);
    const proc = ctx.createScriptProcessor(4096, 1, 1);

    // v0.5.0-beta.1: Adaptive Noise-Floor VAD + Held Interjection + Backchannel Ducking
    const vad = new AdaptiveRoomVad();
    const SILENCE_MS = 950;
    const MIN_SPEECH_MS = 220;
    let speaking = false;
    let interjected = false;
    let speechStartMs = 0;
    let lastVoiceMs = 0;
    let preRoll = [];

    showMicMeter(true);
    proc.onaudioprocess = (e) => {
      if (!v04State.wakeOn || isRecording) return;
      const samples = e.inputBuffer.getChannelData(0);
      let sumSq = 0;
      let peak = 0;
      for (let i = 0; i < samples.length; i += 4) {
        const v = samples[i];
        sumSq += v * v;
        const a = Math.abs(v);
        if (a > peak) peak = a;
      }
      const rms = Math.sqrt(sumSq / (samples.length / 4));
      const now = Date.now();
      const bytes = downsampleTo24kPcm16(samples, ctx.sampleRate);
      const { voiced, floor } = vad.observe(rms, peak, speaking);
      updateMicMeter(rms, floor);

      if (voiced) {
        lastVoiceMs = now;
        if (!speaking) {
          speaking = true;
          interjected = false;
          v04State.vadSpeaking = true;
          speechStartMs = now;
          // Soft-duck playback immediately without killing active task on a 1-frame cough
          duckVoiceOut(true);
          if (v04State.taskBusy) {
            document.body.classList.add("pill-holding");
            setActivity("Listening (hold)", true);
          } else {
            window.speechSynthesis?.cancel();
            setActivity("Listening", true);
          }
          for (const prev of preRoll) {
            invoke("send_audio_chunk", { pcm: prev }).catch(() => {});
          }
          preRoll = [];
        } else if (!interjected && v04State.taskBusy && now - speechStartMs >= MIN_SPEECH_MS) {
          // Sustained voiced speech >= 220ms while acting -> confirmed mid-task interjection
          interjected = true;
          document.body.classList.remove("pill-holding");
          window.speechSynthesis?.cancel();
          stopVoiceOut();
          if (!appState.liveOn) {
            invoke("stop_session").catch(() => {});
          }
          setActivity("Listening", true);
        }
        invoke("send_audio_chunk", { pcm: bytes }).catch(() => {});
      } else if (speaking) {
        invoke("send_audio_chunk", { pcm: bytes }).catch(() => {});
        if (now - lastVoiceMs >= SILENCE_MS) {
          speaking = false;
          v04State.vadSpeaking = false;
          document.body.classList.remove("pill-holding");
          duckVoiceOut(false);
          const lastSent = v04State.lastVadEndMs || 0;
          if (now - speechStartMs >= MIN_SPEECH_MS && now - lastSent >= 1800) {
            v04State.lastVadEndMs = now;
            setActivity("Thinking", true);
            invoke("send_audio_end").catch((err) => appendLog(`Hands-free audio end: ${err}`));
          } else {
            setActivity(v04State.taskBusy ? "Working" : "Idle", !!v04State.taskBusy);
          }
        }
      } else {
        preRoll.push(bytes);
        if (preRoll.length > 4) preRoll.shift();
      }
    };

    const silentVadSink = ctx.createGain();
    silentVadSink.gain.value = 0;
    src.connect(proc);
    proc.connect(silentVadSink);
    silentVadSink.connect(ctx.destination);
    v04State.vadStream = stream;
    v04State.vadCtx = ctx;
    v04State.vadProcessor = proc;
    appendLog("Hands-free voice ON — just speak naturally (auto-sends after a 1s pause).");
  } catch (err) {
    appendLog(`Hands-free mic error: ${err.message || err}`);
    v04State.wakeOn = false;
    updateLivePillState(v04State.taskBusy);
    $("btn-wake")?.classList.remove("wake-on");
  } finally {
    v04State.wakeStarting = false;
  }
}

function initAutonomousControls() {
  $("btn-wake")?.addEventListener("click", () => setWakeWord(!v04State.wakeOn));
  $("btn-compact")?.addEventListener("click", async () => {
    v04State.compactOn = !v04State.compactOn;
    document.body.classList.toggle("compact-mode", v04State.compactOn);
    try {
      await invoke("set_compact_mode", { compact: v04State.compactOn });
    } catch (e) {
      appendLog(`Compact mode error: ${e}`);
    }
  });
  $("btn-compact-stop")?.addEventListener("click", () => enqueueOrDispatch("stop"));

  // Immediate kill signal from Rust input hooks (Esc x2, user takeover, StopNow)
  listen("ff:killed", ({ payload }) => {
    if (payload?.silent && !v04State.scrollTimer && v04State.taskQueue.length === 0 && !appState.liveOn && !isRecording && !v04State.wakeOn) {
      return;
    }
    hardStopLocalLoops(payload?.reason || "killed");
  }).catch(() => {});

  // Single physical Escape press immediately stops any active task, scroll, dictation, or live session
  window.addEventListener("keydown", (e) => {
    if (e.key === "Escape") {
      const anythingActive = !!(
        v04State.taskBusy ||
        v04State.scrollTimer ||
        v04State.taskQueue.length > 0 ||
        appState.liveOn ||
        isRecording ||
        v04State.wakeOn
      );
      if (v04State.wakeOn) setWakeWord(false);
      if (anythingActive) {
        hardStopLocalLoops("Escape key pressed");
        invoke("stop_session").catch(() => {});
      }
    }
  });

  // Track active task state & ONLY drain taskQueue when the previous task completed cleanly ("done")
  listen("ff:task", ({ payload }) => {
    const state = payload?.state;
    const active = state === "active" || state === "running" || state === "queued";
    v04State.taskBusy = active;
    $("btn-compact-stop")?.classList.toggle("hidden", !active);
    if (state === "stopped" || state === "error") {
      hardStopLocalLoops(`task ${state}`);
      return;
    }
    if (state === "done" && v04State.taskQueue.length > 0) {
      const nextTask = v04State.taskQueue.shift();
      updateQueuePill();
      if (nextTask) {
        appendLog(`Running queued task: ${nextTask}`);
        invoke("send_request", { text: nextTask }).catch((e) => appendLog(`Queued task failed: ${e}`));
      }
    }
  }).catch(() => {});

  // Auto-enable wake word if saved in settings
  setTimeout(() => {
    if (appState.settings?.wake_word_enabled && !v04State.wakeOn) {
      setWakeWord(true);
    }
  }, 600);
}

initAutonomousControls();

// v0.4.0 3-state live floating pill monitor (idle / listening / acting + Step N)
function updateStepPill(count, show) {
  const el = $("step-pill");
  if (!el) return;
  el.textContent = `Step ${count}`;
  el.classList.toggle("hidden", !show || count <= 0);
}
function updateLivePillState(active) {
  document.body.classList.toggle("pill-acting", !!active);
  document.body.classList.toggle("pill-listening", !active && !!v04State.wakeOn);
  if (!active) {
    updateStepPill(0, false);
  }
}

// v0.5.0-beta.1: Adaptive noise-floor VAD (3s rolling floor, 7th-quietest sample, keystroke peak guard)
class AdaptiveRoomVad {
  constructor() {
    this.ring = [];
    this.maxFrames = 36; // ~3.0s at 4096 samples / 48 kHz
    this.floor = 0.004;
  }
  observe(rms, peak, isSpeaking) {
    if (!isSpeaking) {
      this.ring.push(rms);
      if (this.ring.length > this.maxFrames) this.ring.shift();
      if (this.ring.length >= 7) {
        const sorted = [...this.ring].sort((a, b) => a - b);
        this.floor = Math.min(0.035, Math.max(0.002, sorted[6]));
      }
    }
    const onset = Math.max(0.010, this.floor * 2.8 + 0.004);
    const keep = Math.max(0.007, this.floor * 2.0 + 0.002);
    // Reject sharp single-frame keyboard clacks (high crest factor during idle onset)
    const keystrokeSpike = !isSpeaking && peak > 0.25 && rms < onset * 1.45;
    const voiced = isSpeaking ? rms >= keep : (rms >= onset && !keystrokeSpike);
    return { voiced, floor: this.floor, threshold: isSpeaking ? keep : onset };
  }
}

function showMicMeter(show) {
  const el = $("mic-meter");
  if (!el) return;
  el.classList.toggle("hidden", !show);
}

function updateMicMeter(rms, floor) {
  const el = $("mic-meter");
  if (!el || el.classList.contains("hidden")) return;
  const bars = el.children;
  const level = Math.max(0, Math.min(1, (rms - floor * 0.8) / 0.06));
  const weights = [0.6, 0.85, 1.0, 0.8, 0.55];
  for (let i = 0; i < bars.length; i++) {
    const h = Math.round(3 + level * 11 * weights[i]);
    bars[i].style.height = `${h}px`;
  }
}
