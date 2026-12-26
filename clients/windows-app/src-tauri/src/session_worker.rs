//! Dedicated background worker owning the active `freefall_client_core::session::Client`
//! and real Windows backends, bridging WebSocket events to the Tauri popover and overlay.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::sync::mpsc::{self, Receiver, Sender};
use std::time::{Duration, Instant};

#[cfg(not(windows))]
use freefall_client_core::fakes;
use freefall_client_core::privacy::{CaptureScope, private_display};
#[cfg(not(windows))]
use freefall_client_core::runner::FAKE_TARGET;
use freefall_client_core::safety::Decision;
use freefall_client_core::session::{Client, ClientConfig};
use freefall_client_core::transport::WsTransport;
use freefall_protocol::{BrainEvent, Mode, NackScope};
use serde_json::json;
use tauri::{AppHandle, Emitter, Manager};

use crate::draw_parse;
use crate::state::{self, DesktopSettings};

pub enum WorkerCmd {
    Connect(DesktopSettings, Option<String>),
    Disconnect,
    SendText {
        text: String,
        routine_only: bool,
        replay: bool,
    },
    SendAudioChunk(Vec<u8>),
    SendAudioEnd,
    SetLive(bool),
    StopNow,
    ClearDrawings,
    SetRoutines(serde_json::Value),
}

pub struct SessionHandle {
    pub tx: Sender<WorkerCmd>,
    pub confirm_tx: Sender<(String, bool)>,
}

pub fn spawn_worker(app: AppHandle) -> SessionHandle {
    let (tx, rx) = mpsc::channel::<WorkerCmd>();
    let (confirm_tx, confirm_rx) = mpsc::channel::<(String, bool)>();
    let confirm_rx = Arc::new(Mutex::new(confirm_rx));
    let active_flag = Arc::new(AtomicBool::new(false));

    // Dedicated OS-level Escape key emergency watcher: works in EVERY mode,
    // EVERY setting, with or without an API key, even if another window has focus.
    // When idle, it only emits a silent kill to stop any local UI loop without
    // flashing "Paused" or triggering a cooldown when the user presses Esc in other apps.
    #[cfg(windows)]
    {
        let esc_app = app.clone();
        let esc_tx = tx.clone();
        let esc_active = Arc::clone(&active_flag);
        let _ = std::thread::Builder::new()
            .name("freefall-esc-watcher".into())
            .spawn(move || {
                let mut was_down = false;
                loop {
                    let down = freefall_windows::win::monitor::physical_escape_down();
                    if down && !was_down {
                        if esc_active.load(Ordering::Relaxed) {
                            emit(&esc_app, "ff:killed", json!({ "reason": "Escape key pressed" }));
                            emit(&esc_app, "ff:overlay", json!({ "kind": "clear" }));
                            emit(
                                &esc_app,
                                "ff:label",
                                json!({ "label": "Paused", "detail": "Stopped: Escape key pressed" }),
                            );
                            let _ = esc_tx.send(WorkerCmd::StopNow);
                        } else {
                            emit(&esc_app, "ff:killed", json!({ "reason": "Escape key pressed", "silent": true }));
                            emit(&esc_app, "ff:overlay", json!({ "kind": "clear" }));
                        }
                    }
                    was_down = down;
                    std::thread::sleep(Duration::from_millis(25));
                }
            });
    }

    std::thread::Builder::new()
        .name("freefall-session".into())
        .spawn(move || worker_loop(app, rx, confirm_rx, active_flag))
        .expect("spawn session worker thread");
    SessionHandle { tx, confirm_tx }
}

fn emit(app: &AppHandle, event: &str, payload: serde_json::Value) {
    let _ = app.emit(event, payload);
}

fn show_overlay(app: &AppHandle) {
    if let Some(win) = app.get_webview_window("overlay") {
        let _ = win.set_ignore_cursor_events(true);
        let _ = win.show();
    }
}

fn worker_loop(
    app: AppHandle,
    rx: Receiver<WorkerCmd>,
    confirm_rx: Arc<Mutex<Receiver<(String, bool)>>>,
    active_flag: Arc<AtomicBool>,
) {
    #[cfg(windows)]
    let _ = freefall_windows::win::init();

    let mut client: Option<Client<WsTransport>> = None;
    let mut task_active = false;
    let mut live_on = false;
    let mut speak_replies = true;
    let mut routines_supported = false;
    let mut live_provider: Option<String> = None;
    let mut last_frame = Instant::now() - Duration::from_secs(10);
    let mut kill_cooldown_until: Option<Instant> = None;

    loop {
        active_flag.store(task_active || live_on, Ordering::Relaxed);
        // 1. Drain pending UI commands.
        let poll_timeout = if client.is_some() {
            Duration::from_millis(25)
        } else {
            Duration::from_millis(120)
        };

        while let Ok(cmd) = rx.try_recv() {
            handle_cmd(
                &app,
                cmd,
                &confirm_rx,
                &mut client,
                &mut task_active,
                &mut live_on,
                &mut speak_replies,
                &mut routines_supported,
                &mut live_provider,
                &mut last_frame,
                &mut kill_cooldown_until,
            );
        }

        // 2. Pump active session.
        let mut disconnect_reason: Option<String> = None;
        if let Some(c) = client.as_mut() {
            match c.poll_user() {
                Ok(Decision::KillAll) => {
                    task_active = false;
                    live_on = false;
                    kill_cooldown_until = Some(Instant::now() + Duration::from_secs(2));
                    emit(&app, "ff:killed", json!({ "reason": "esc" }));
                    emit(
                        &app,
                        "ff:label",
                        json!({ "label": "Paused", "detail": "Stopped: Esc pressed twice" }),
                    );
                    emit(&app, "ff:overlay", json!({ "kind": "clear" }));
                    let _ = c.send_draw_event("cleared", None, Some("user"));
                }
                Ok(Decision::Interrupt) => {
                    task_active = false;
                    kill_cooldown_until = Some(Instant::now() + Duration::from_millis(1200));
                    emit(&app, "ff:killed", json!({ "reason": "takeover" }));
                    emit(
                        &app,
                        "ff:label",
                        json!({ "label": "Paused", "detail": "Paused: user took over" }),
                    );
                }
                Ok(Decision::Ignore) => {}
                Err(e) => disconnect_reason = Some(e),
            }

            if disconnect_reason.is_none() {
                let frame_interval = if live_on {
                    Duration::from_millis(800)
                } else {
                    Duration::from_millis(450)
                };
                if (task_active || live_on) && last_frame.elapsed() >= frame_interval {
                    if let Err(e) = c.capture_once() {
                        emit(&app, "ff:log", json!({ "text": format!("capture: {e}") }));
                    }
                    last_frame = Instant::now();
                }

                let prev_results = c.results.len();
                match c.pump(poll_timeout) {
                    Ok(Some(ev)) => {
                        forward_brain_event(&app, &ev, &mut task_active, &mut live_on);
                    }
                    Ok(None) => {}
                    Err(e) => disconnect_reason = Some(e),
                }

                // Forward newly completed command results to the popover.
                if c.results.len() > prev_results {
                    for r in &c.results[prev_results..] {
                        emit(
                            &app,
                            "ff:step",
                            json!({
                                "cmd_id": r.cmd_id,
                                "ok": r.ok,
                                "error": r.error,
                                "observed": r.observed,
                            }),
                        );
                    }
                }
            }
        } else if let Ok(cmd) = rx.recv_timeout(poll_timeout) {
            handle_cmd(
                &app,
                cmd,
                &confirm_rx,
                &mut client,
                &mut task_active,
                &mut live_on,
                &mut speak_replies,
                &mut routines_supported,
                &mut live_provider,
                &mut last_frame,
                &mut kill_cooldown_until,
            );
        }

        if let Some(reason) = disconnect_reason {
            if let Some(mut c) = client.take() {
                let _ = c.release_input();
            }
            task_active = false;
            live_on = false;
            emit(
                &app,
                "ff:status",
                json!({ "state": "error", "message": reason }),
            );
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn handle_cmd(
    app: &AppHandle,
    cmd: WorkerCmd,
    confirm_rx: &Arc<Mutex<Receiver<(String, bool)>>>,
    client: &mut Option<Client<WsTransport>>,
    task_active: &mut bool,
    live_on: &mut bool,
    speak_replies: &mut bool,
    routines_supported: &mut bool,
    live_provider: &mut Option<String>,
    last_frame: &mut Instant,
    kill_cooldown_until: &mut Option<Instant>,
) {
    match cmd {
        WorkerCmd::Disconnect => {
            if let Some(mut c) = client.take() {
                let _ = c.release_input();
            }
            *task_active = false;
            *live_on = false;
            emit(app, "ff:status", json!({ "state": "off", "message": "Disconnected" }));
        }
        WorkerCmd::Connect(settings, owner_token) => {
            if let Some(mut old) = client.take() {
                let _ = old.release_input();
            }
            *task_active = false;
            *live_on = false;
            emit(app, "ff:status", json!({ "state": "connecting", "message": "Connecting to brain..." }));

            match open_session(app, &settings, owner_token, confirm_rx) {
                Ok((mut c, created)) => {
                    let _ = c.capture_once();
                    *last_frame = Instant::now();
                    *speak_replies = settings.speak_replies;
                    // Protocol rule: only send `routines.set` after `session.created.routines == true`.
                    *routines_supported = created.routines == Some(true);
                    *live_provider = if settings.live_duplex
                        && (settings.live_provider.trim().is_empty()
                            || settings.live_provider.trim().starts_with("gemini-live"))
                    {
                        Some("gemini-duplex:gemini-live-duplex-1".to_string())
                    } else {
                        Some(settings.live_provider.clone()).filter(|v| !v.trim().is_empty())
                    };
                    let routines = state::load_routines();
                    if *routines_supported && !routines.is_empty() {
                        let wire: Vec<serde_json::Value> = routines
                            .iter()
                            .map(|r| json!({ "name": r.name, "plan": r.plan }))
                            .collect();
                        let _ = c.send_routines(serde_json::Value::Array(wire));
                    }
                    emit(
                        app,
                        "ff:status",
                        json!({
                            "state": "connected",
                            "session": created.session,
                            "brain": created.brain,
                            "provider": created.provider,
                            "decider": created.decider,
                        }),
                    );
                    *client = Some(c);
                }
                Err(e) => {
                    emit(app, "ff:status", json!({ "state": "error", "message": e }));
                }
            }
        }
        WorkerCmd::SendText {
            text,
            routine_only,
            replay,
        } => {
            if kill_cooldown_until.is_some_and(|until| Instant::now() < until) {
                emit(app, "ff:log", json!({ "text": "Stopped: ignored request during safety cooldown." }));
                return;
            }
            if let Some(c) = client.as_mut() {
                c.resume();
                let _ = c.capture_once();
                *last_frame = Instant::now();
                if let Err(e) = c.send_text_with_options(&text, routine_only, replay) {
                    emit(app, "ff:log", json!({ "text": format!("send failed: {e}") }));
                } else {
                    *task_active = true;
                }
            } else {
                emit(app, "ff:log", json!({ "text": "Not connected to brain yet." }));
            }
        }
        WorkerCmd::SendAudioChunk(pcm) => {
            if let Some(c) = client.as_mut() {
                let _ = c.send_audio_chunk(&pcm);
            }
        }
        WorkerCmd::SendAudioEnd => {
            if let Some(c) = client.as_mut() {
                c.resume();
                let _ = c.capture_once();
                *last_frame = Instant::now();
                if let Err(e) = c.send_audio_end() {
                    emit(app, "ff:log", json!({ "text": format!("audio end failed: {e}") }));
                } else {
                    *task_active = true;
                }
            }
        }
        WorkerCmd::SetLive(on) => {
            if let Some(c) = client.as_mut() {
                if on {
                    c.resume();
                }
                let res = if on {
                    c.send_live_start(live_provider.as_deref(), *speak_replies)
                } else {
                    c.send_live_stop()
                };
                if let Err(e) = res {
                    emit(app, "ff:log", json!({ "text": format!("live toggle failed: {e}") }));
                } else {
                    *live_on = on;
                }
            }
        }
        WorkerCmd::StopNow => {
            let was_live = *live_on;
            *task_active = false;
            *live_on = false;
            *kill_cooldown_until = Some(Instant::now() + Duration::from_secs(2));
            if let Some(c) = client.as_mut() {
                if was_live {
                    let _ = c.send_live_stop();
                }
                let _ = c.stop_now(NackScope::Escape);
            }
            emit(app, "ff:killed", json!({ "reason": "stop" }));
            emit(app, "ff:overlay", json!({ "kind": "clear" }));
            emit(app, "ff:label", json!({ "label": "Paused", "detail": "Stopped by user" }));
        }
        WorkerCmd::ClearDrawings => {
            emit(app, "ff:overlay", json!({ "kind": "clear" }));
            if let Some(c) = client.as_mut() {
                let _ = c.send_draw_event("cleared", None, Some("user"));
            }
        }
        WorkerCmd::SetRoutines(routines) => {
            if *routines_supported
                && let Some(c) = client.as_mut()
            {
                let _ = c.send_routines(routines);
            }
        }
    }
}

fn forward_brain_event(
    app: &AppHandle,
    ev: &BrainEvent,
    task_active: &mut bool,
    live_on: &mut bool,
) {
    match ev {
        BrainEvent::Label(l) => {
            emit(
                app,
                "ff:label",
                json!({ "label": l.label, "detail": l.detail }),
            );
        }
        BrainEvent::Say(s) => {
            emit(app, "ff:say", json!({ "text": s.text }));
        }
        BrainEvent::TaskUpdated(t) => {
            if matches!(t.state.as_str(), "done" | "stopped") {
                *task_active = false;
            } else if t.state == "active" {
                *task_active = true;
            }
            emit(
                app,
                "ff:task",
                json!({ "task_id": t.task_id, "state": t.state, "title": t.title, "routine": t.routine }),
            );
        }
        BrainEvent::Commands(batch) => {
            for cmd in &batch.cmds {
                if let Some(target) = cmd.target {
                    show_overlay(app);
                    emit(
                        app,
                        "ff:overlay",
                        json!({
                            "kind": "companion",
                            "x": target.x,
                            "y": target.y,
                            "label": cmd.line,
                        }),
                    );
                }
                emit(
                    app,
                    "ff:step_queued",
                    json!({ "cmd_id": cmd.cmd_id, "line": cmd.line }),
                );
            }
        }
        BrainEvent::InkDraw(ink) => {
            show_overlay(app);
            emit(app, "ff:overlay", json!({ "kind": "ink", "ink": ink }));
        }
        BrainEvent::ClockReport(clock) => {
            emit(app, "ff:clock", json!(clock));
        }
        BrainEvent::LiveState(ls) => {
            *live_on = ls.on;
            emit(app, "ff:live", json!({ "type": "state", "data": ls }));
        }
        BrainEvent::LiveTranscript(lt) => {
            emit(app, "ff:live", json!({ "type": "transcript", "data": lt }));
        }
        BrainEvent::LiveActivity(la) => {
            emit(app, "ff:live", json!({ "type": "activity", "data": la }));
        }
        BrainEvent::Error(err) => {
            emit(
                app,
                "ff:log",
                json!({ "text": format!("Brain error ({}): {}", err.code, err.message) }),
            );
        }
        _ => {}
    }
}

fn open_session(
    app: &AppHandle,
    settings: &DesktopSettings,
    owner_token: Option<String>,
    confirm_rx: &Arc<Mutex<Receiver<(String, bool)>>>,
) -> Result<(Client<WsTransport>, freefall_protocol::SessionCreated), String> {
    let requested_mode = Mode::parse(&settings.mode).unwrap_or(Mode::DryRun);
    let is_demo = state::provider_by_name(&settings.provider).scripted;
    let effective_mode = if is_demo {
        if requested_mode == Mode::Guide {
            Mode::Guide
        } else {
            Mode::DryRun
        }
    } else if requested_mode == Mode::Drive && !settings.drive_consent {
        Mode::Background
    } else {
        requested_mode
    };

    let mut cfg = ClientConfig::new("freefall-windows/0.5.0-beta.2");
    cfg.mode = effective_mode;
    cfg.drive_consent = settings.drive_consent;
    cfg.enable_draw = true;
    cfg.enable_live = true;
    cfg.enable_routines = true;
    cfg.enable_voice_out = true;
    cfg.confirmations = Some(settings.confirm_risky);
    cfg.app_notes = Some(settings.app_notes_enabled);
    cfg.owner_token = owner_token;

    #[cfg(windows)]
    let (backends, target_binding, user_monitor) = {
        let target = if settings.private_mode {
            match settings.target_app.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
                Some(name) => Some(freefall_windows::win::find_target(name)?),
                None => return Err("Private mode is on, but no target app is selected.".into()),
            }
        } else {
            None
        };
        let b = freefall_windows::win::backends(target, effective_mode == Mode::Background)?;
        let monitor = freefall_windows::win::monitor::Monitor::start()?;
        let mon: freefall_client_core::session::UserMonitor = Box::new(move || monitor.drain());
        (b, target, Some(mon))
    };

    #[cfg(not(windows))]
    let (backends, target_binding, user_monitor) = {
        let target = if settings.private_mode {
            Some(FAKE_TARGET)
        } else {
            None
        };
        let (b, _) = fakes::backends(target);
        let mon: Option<freefall_client_core::session::UserMonitor> = None;
        (b, target, mon)
    };

    if settings.private_mode
        && let (Some(name), Some(binding)) = (settings.target_app.clone(), target_binding)
    {
        let display = match backends.capture.displays().as_slice() {
            [] => 1,
            [only] => only.id,
            displays => private_display(binding, displays, &backends.capture.windows()).unwrap_or(1),
        };
        cfg.scope = CaptureScope::Private {
            display,
            binding,
            name,
        };
    }

    let transport = WsTransport::connect(&settings.brain_url, Duration::from_secs(5))?;
    let mut client = Client::new(cfg, transport, backends);
    if let Some(mon) = user_monitor {
        client.set_user_monitor(mon);
    }

    // Wire interactive confirmation modal via Tauri event + bounded channel wait.
    let app_confirm = app.clone();
    let confirm_rx_clone = Arc::clone(confirm_rx);
    client.set_confirm_handler(Box::new(move |req| {
        if let Ok(guard) = confirm_rx_clone.lock() {
            while guard.try_recv().is_ok() {}
        }
        if let Some(pop) = app_confirm.get_webview_window("popover") {
            let _ = pop.show();
            let _ = pop.set_focus();
        }
        let _ = app_confirm.emit(
            "ff:confirm",
            json!({
                "confirm_id": req.confirm_id,
                "cmd_id": req.cmd_id,
                "summary": req.summary,
                "countdown_s": req.countdown_s,
            }),
        );
        let timeout = Duration::from_secs_f64(req.countdown_s.clamp(5.0, 120.0));
        let deadline = Instant::now() + timeout;
        while Instant::now() < deadline {
            let left = deadline.saturating_duration_since(Instant::now());
            let received = confirm_rx_clone
                .lock()
                .ok()
                .and_then(|g| g.recv_timeout(left.min(Duration::from_millis(250))).ok());
            if let Some((cid, approved)) = received
                && cid == req.confirm_id
            {
                return approved;
            }
        }
        false
    }));

    // Wire overlay draw handler.
    let app_draw = app.clone();
    client.set_draw_handler(Box::new(move |raw_line, mapping, el| {
        let parsed = draw_parse::parse_draw_line(raw_line, mapping, el)?;
        show_overlay(&app_draw);
        let _ = app_draw.emit("ff:overlay", json!(parsed));
        Ok(())
    }));

    // Wire Live agent voice output (`MediaKind::VoiceOut` PCM16 24 kHz mono).
    let app_voice = app.clone();
    client.set_voice_out_handler(Box::new(move |pcm| {
        let _ = app_voice.emit("ff:voice_out", json!({ "pcm": pcm }));
    }));

    // Wire single-Esc draw clearing.
    let app_esc = app.clone();
    client.set_single_escape_handler(Box::new(move || {
        let _ = app_esc.emit("ff:overlay", json!({ "kind": "clear" }));
    }));

    // Wire Windows app launcher for `open "App"`.
    #[cfg(windows)]
    client.set_open_handler(Box::new(|name| freefall_windows::win::apps::launch_app(name)));

    let created = client.start(Duration::from_secs(5))?;
    Ok((client, created))
}
