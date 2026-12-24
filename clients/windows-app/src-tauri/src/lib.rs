//! Freefall Desktop App for Windows (Tauri v2):
//! System tray popover, global push-to-talk hotkey, transparent click-through
//! companion & drawing overlay, Windows Credential Manager key storage, and
//! managed Python brain lifecycle.

mod brain;
mod draw_parse;
mod session_worker;
mod state;

use std::collections::BTreeMap;
use std::sync::Mutex;

use serde::Serialize;
use serde_json::json;
use tauri::menu::{MenuBuilder, MenuItemBuilder};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, Manager, State, WindowEvent};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutState};

use crate::brain::BrainManager;
use crate::session_worker::{SessionHandle, WorkerCmd};
use crate::state::{DesktopSettings, ProviderInfo, SavedRoutine, TaskHistoryEntry};

pub struct AppRuntime {
    pub settings: Mutex<DesktopSettings>,
    pub brain: Mutex<BrainManager>,
    pub session: SessionHandle,
}

#[derive(Serialize)]
struct RunningAppDto {
    exe: String,
    display_name: String,
    pid: u32,
}

#[derive(Serialize)]
struct InitialStateDto {
    settings: DesktopSettings,
    providers: &'static [ProviderInfo],
    keys_saved: BTreeMap<String, bool>,
    app_notes: BTreeMap<String, Vec<String>>,
    routines: Vec<SavedRoutine>,
    history: Vec<TaskHistoryEntry>,
    brain_log_path: String,
}

#[derive(Serialize)]
struct DoctorCheckDto {
    python_path: String,
    brain_reachable: bool,
    platform: &'static str,
    note: String,
}

fn toggle_popover(app: &AppHandle) {
    if let Some(win) = app.get_webview_window("popover") {
        if win.is_visible().unwrap_or(false) {
            let _ = win.hide();
        } else {
            let _ = win.show();
            let _ = win.set_focus();
        }
    }
}

#[tauri::command]
fn get_initial_state(rt: State<'_, AppRuntime>) -> InitialStateDto {
    let settings = rt.settings.lock().map(|s| s.clone()).unwrap_or_default();
    let brain_log_path = rt
        .brain
        .lock()
        .map(|b| b.log_path.display().to_string())
        .unwrap_or_default();
    InitialStateDto {
        settings,
        providers: state::PROVIDERS,
        keys_saved: state::key_status_map(),
        app_notes: state::load_app_notes(),
        routines: state::load_routines(),
        history: state::load_history(),
        brain_log_path,
    }
}

#[tauri::command]
fn save_settings(
    rt: State<'_, AppRuntime>,
    new_settings: DesktopSettings,
    restart_brain: bool,
) -> Result<String, String> {
    state::save_settings(&new_settings)?;
    if let Ok(mut guard) = rt.settings.lock() {
        *guard = new_settings.clone();
    }
    let mut msg = "Settings saved.".to_string();
    if restart_brain {
        let mut tok = None;
        if let Ok(mut b) = rt.brain.lock() {
            msg = b.restart(&new_settings)?;
            tok = b.owner_token();
        }
        let _ = rt.session.tx.send(WorkerCmd::Connect(new_settings, tok));
    }
    Ok(msg)
}

#[tauri::command]
fn save_api_key(
    rt: State<'_, AppRuntime>,
    account: String,
    secret: String,
) -> Result<BTreeMap<String, bool>, String> {
    state::save_api_key(&account, &secret)?;
    // Match macOS ModelChoice.providerAfterSavingKey: switch away from Demo automatically.
    let mut updated: Option<DesktopSettings> = None;
    if let Ok(mut guard) = rt.settings.lock() {
        if state::provider_by_name(&guard.provider).scripted
            && let Some(p) = state::PROVIDERS.iter().find(|p| p.key_account == Some(account.as_str()))
        {
            guard.provider = p.name.to_string();
            guard.model = p.default_model.to_string();
            let _ = state::save_settings(&guard);
        }
        updated = Some(guard.clone());
    }
    if let Some(settings) = updated {
        let mut tok = None;
        if let Ok(mut b) = rt.brain.lock() {
            let _ = b.restart(&settings);
            tok = b.owner_token();
        }
        let _ = rt.session.tx.send(WorkerCmd::Connect(settings, tok));
    }
    Ok(state::key_status_map())
}

#[tauri::command]
fn delete_api_key(
    rt: State<'_, AppRuntime>,
    account: String,
) -> Result<BTreeMap<String, bool>, String> {
    state::delete_api_key(&account)?;
    if let Ok(guard) = rt.settings.lock() {
        let settings = guard.clone();
        drop(guard);
        let mut tok = None;
        if let Ok(mut b) = rt.brain.lock() {
            let _ = b.restart(&settings);
            tok = b.owner_token();
        }
        let _ = rt.session.tx.send(WorkerCmd::Connect(settings, tok));
    }
    Ok(state::key_status_map())
}

#[tauri::command]
fn list_running_apps() -> Vec<RunningAppDto> {
    #[cfg(windows)]
    {
        freefall_windows::win::apps::list_running_apps()
            .into_iter()
            .map(|a| RunningAppDto {
                exe: a.exe,
                display_name: a.display_name,
                pid: a.pid,
            })
            .collect()
    }
    #[cfg(not(windows))]
    {
        vec![RunningAppDto {
            exe: "notepad".into(),
            display_name: "Notepad (preview)".into(),
            pid: 4242,
        }]
    }
}

#[tauri::command]
fn connect_session(rt: State<'_, AppRuntime>) -> Result<String, String> {
    let settings = rt.settings.lock().map(|s| s.clone()).unwrap_or_default();
    let (brain_note, tok) = {
        let mut b = rt.brain.lock().map_err(|_| "brain lock poisoned".to_string())?;
        let note = b.ensure_running(&settings)?;
        (note, b.owner_token())
    };
    rt.session
        .tx
        .send(WorkerCmd::Connect(settings, tok))
        .map_err(|e| e.to_string())?;
    Ok(brain_note)
}

#[tauri::command]
fn disconnect_session(rt: State<'_, AppRuntime>) -> Result<(), String> {
    rt.session
        .tx
        .send(WorkerCmd::Disconnect)
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn send_request(
    rt: State<'_, AppRuntime>,
    text: String,
    routine_only: Option<bool>,
    replay: Option<bool>,
) -> Result<(), String> {
    rt.session
        .tx
        .send(WorkerCmd::SendText {
            text,
            routine_only: routine_only.unwrap_or(false),
            replay: replay.unwrap_or(false),
        })
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn send_audio_chunk(rt: State<'_, AppRuntime>, pcm: Vec<u8>) -> Result<(), String> {
    rt.session
        .tx
        .send(WorkerCmd::SendAudioChunk(pcm))
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn send_audio_end(rt: State<'_, AppRuntime>) -> Result<(), String> {
    rt.session
        .tx
        .send(WorkerCmd::SendAudioEnd)
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn reply_confirm(rt: State<'_, AppRuntime>, confirm_id: String, approved: bool) -> Result<(), String> {
    rt.session
        .confirm_tx
        .send((confirm_id, approved))
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn stop_session(rt: State<'_, AppRuntime>) -> Result<(), String> {
    rt.session
        .tx
        .send(WorkerCmd::StopNow)
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn set_live_mode(rt: State<'_, AppRuntime>, on: bool) -> Result<(), String> {
    rt.session
        .tx
        .send(WorkerCmd::SetLive(on))
        .map_err(|e| e.to_string())
}


#[tauri::command]
fn set_compact_mode(app: AppHandle, compact: bool) -> Result<(), String> {
    if let Some(pop) = app.get_webview_window("popover") {
        let size = if compact {
            tauri::LogicalSize::new(380.0_f64, 72.0_f64)
        } else {
            tauri::LogicalSize::new(420.0_f64, 660.0_f64)
        };
        pop.set_size(tauri::Size::Logical(size))
            .map_err(|e| format!("failed to resize window: {e}"))?;
        let _ = pop.set_always_on_top(compact);
    }
    Ok(())
}

#[tauri::command]
fn clear_drawings(rt: State<'_, AppRuntime>) -> Result<(), String> {
    rt.session
        .tx
        .send(WorkerCmd::ClearDrawings)
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn save_app_note(app_name: String, note: String) -> Result<BTreeMap<String, Vec<String>>, String> {
    let mut notes = state::load_app_notes();
    let entry = notes.entry(app_name).or_default();
    if entry.len() >= 5 {
        return Err("Maximum 5 notes per app.".into());
    }
    entry.push(note);
    state::save_app_notes(&notes)?;
    Ok(notes)
}

#[tauri::command]
fn remove_app_note(app_name: String, index: usize) -> Result<BTreeMap<String, Vec<String>>, String> {
    let mut notes = state::load_app_notes();
    if let Some(list) = notes.get_mut(&app_name) {
        if index < list.len() {
            list.remove(index);
        }
        if list.is_empty() {
            notes.remove(&app_name);
        }
    }
    state::save_app_notes(&notes)?;
    Ok(notes)
}

#[tauri::command]
fn save_routine(rt: State<'_, AppRuntime>, routine: SavedRoutine) -> Result<Vec<SavedRoutine>, String> {
    let mut routines = state::load_routines();
    routines.retain(|r| !r.name.eq_ignore_ascii_case(&routine.name));
    routines.push(routine);
    state::save_routines(&routines)?;
    let wire: Vec<serde_json::Value> = routines
        .iter()
        .map(|r| json!({ "name": r.name, "plan": r.plan }))
        .collect();
    let _ = rt
        .session
        .tx
        .send(WorkerCmd::SetRoutines(serde_json::Value::Array(wire)));
    Ok(routines)
}

#[tauri::command]
fn delete_routine(rt: State<'_, AppRuntime>, name: String) -> Result<Vec<SavedRoutine>, String> {
    let mut routines = state::load_routines();
    routines.retain(|r| !r.name.eq_ignore_ascii_case(&name));
    state::save_routines(&routines)?;
    let wire: Vec<serde_json::Value> = routines
        .iter()
        .map(|r| json!({ "name": r.name, "plan": r.plan }))
        .collect();
    let _ = rt
        .session
        .tx
        .send(WorkerCmd::SetRoutines(serde_json::Value::Array(wire)));
    Ok(routines)
}

#[tauri::command]
fn persist_history(entries: Vec<TaskHistoryEntry>) -> Result<(), String> {
    state::save_history(entries)
}

#[tauri::command]
fn run_doctor_check(rt: State<'_, AppRuntime>) -> DoctorCheckDto {
    let settings = rt.settings.lock().map(|s| s.clone()).unwrap_or_default();
    let python_path = brain::locate_python_brain()
        .map(|(p, _)| p.display().to_string())
        .unwrap_or_else(|e| format!("not found ({e})"));
    let brain_reachable = brain::parse_local_endpoint(&settings.brain_url)
        .is_some_and(|(h, p)| brain::probe_port(&h, p));
    DoctorCheckDto {
        python_path,
        brain_reachable,
        platform: std::env::consts::OS,
        note: "Windows draws a yellow border while capturing. Press Esc twice anywhere to stop. Note: Esc twice cannot intercept elevated (Administrator) windows.".into(),
    }
}

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .setup(|app| {
            let handle = app.handle().clone();
            let settings = state::load_settings();
            let session = session_worker::spawn_worker(handle.clone());
            let runtime = AppRuntime {
                settings: Mutex::new(settings.clone()),
                brain: Mutex::new(BrainManager::new()),
                session,
            };
            app.manage(runtime);

            // Configure overlay window to be click-through from the start.
            if let Some(overlay) = app.get_webview_window("overlay") {
                let _ = overlay.set_ignore_cursor_events(true);
            }

            // Build Windows system tray menu.
            let show_item = MenuItemBuilder::with_id("show", "Show / Hide Freefall").build(app)?;
            let stop_item = MenuItemBuilder::with_id("stop", "Stop Agent (Esc ×2)").build(app)?;
            let clear_item = MenuItemBuilder::with_id("clear", "Clear Drawings").build(app)?;
            let quit_item = MenuItemBuilder::with_id("quit", "Quit Freefall").build(app)?;
            let tray_menu = MenuBuilder::new(app)
                .items(&[&show_item, &stop_item, &clear_item, &quit_item])
                .build()?;

            let mut tray_builder = TrayIconBuilder::new()
                .menu(&tray_menu)
                .tooltip("Freefall — Talk, it clicks")
                .on_menu_event(|app, event| match event.id().as_ref() {
                    "show" => toggle_popover(app),
                    "stop" => {
                        let rt = app.state::<AppRuntime>();
                        let _ = rt.session.tx.send(WorkerCmd::StopNow);
                    }
                    "clear" => {
                        let rt = app.state::<AppRuntime>();
                        let _ = rt.session.tx.send(WorkerCmd::ClearDrawings);
                    }
                    "quit" => {
                        let rt = app.state::<AppRuntime>();
                        if let Ok(mut b) = rt.brain.lock() {
                            b.stop();
                        }
                        app.exit(0);
                    }
                    _ => {}
                })
                .on_tray_icon_event(|tray, event| {
                    if let TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    } = event
                    {
                        toggle_popover(tray.app_handle());
                    }
                });
            if let Some(icon) = app.default_window_icon() {
                tray_builder = tray_builder.icon(icon.clone());
            }
            let _ = tray_builder.build(app);

            // Register global push-to-talk shortcut (Ctrl+Space, fallback Ctrl+Shift+Space).
            let ptt_handle = handle.clone();
            let shortcut = if settings.talk_shortcut.trim().is_empty() {
                "Ctrl+Space"
            } else {
                settings.talk_shortcut.as_str()
            };
            let register = |combo: &str| {
                let h = ptt_handle.clone();
                app.global_shortcut().on_shortcut(combo, move |_app, _sc, ev| {
                    match ev.state {
                        ShortcutState::Pressed => {
                            let _ = h.emit("ff:ptt", json!({ "active": true }));
                        }
                        ShortcutState::Released => {
                            let _ = h.emit("ff:ptt", json!({ "active": false }));
                        }
                    }
                })
            };
            if register(shortcut).is_err() {
                let _ = register("Ctrl+Shift+Space");
            }

            // Hide popover to tray on close button instead of quitting.
            if let Some(pop) = app.get_webview_window("popover") {
                let pop_clone = pop.clone();
                pop.on_window_event(move |event| {
                    if let WindowEvent::CloseRequested { api, .. } = event {
                        api.prevent_close();
                        let _ = pop_clone.hide();
                    }
                });
            }

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_initial_state,
            save_settings,
            save_api_key,
            delete_api_key,
            list_running_apps,
            connect_session,
            disconnect_session,
            send_request,
            send_audio_chunk,
            send_audio_end,
            reply_confirm,
            stop_session,
            set_live_mode,
            set_compact_mode,
            clear_drawings,
            save_app_note,
            remove_app_note,
            save_routine,
            delete_routine,
            persist_history,
            run_doctor_check,
        ])
        .run(tauri::generate_context!())
        .expect("error running Freefall Desktop");
}
