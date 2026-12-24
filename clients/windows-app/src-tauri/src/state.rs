//! Persistent desktop settings, provider catalog (macOS parity), history,
//! saved routines, per-app notes, and Windows Credential Manager helpers.

use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProviderInfo {
    pub name: &'static str,
    pub vendor: &'static str,
    pub key_account: Option<&'static str>,
    pub default_model: &'static str,
    pub key_hint: &'static str,
    pub scripted: bool,
}

/// Exact parity with macOS `BrainLaunch.providers`.
pub const PROVIDERS: &[ProviderInfo] = &[
    ProviderInfo {
        name: "OpenRouter",
        vendor: "openrouter",
        key_account: Some("OPENROUTER_API_KEY"),
        default_model: "google/gemini-3.5-flash-lite",
        key_hint: "One key for many models: openrouter.ai/keys",
        scripted: false,
    },
    ProviderInfo {
        name: "OpenAI",
        vendor: "openai",
        key_account: Some("OPENAI_API_KEY"),
        default_model: "gpt-6-luna",
        key_hint: "platform.openai.com/api-keys",
        scripted: false,
    },
    ProviderInfo {
        name: "Anthropic",
        vendor: "anthropic",
        key_account: Some("ANTHROPIC_API_KEY"),
        default_model: "claude-haiku-5-5",
        key_hint: "console.anthropic.com/settings/keys",
        scripted: false,
    },
    ProviderInfo {
        name: "Gemini",
        vendor: "gemini",
        key_account: Some("GEMINI_API_KEY"),
        default_model: "gemini-3.5-flash-lite",
        key_hint: "aistudio.google.com/apikey",
        scripted: false,
    },
    ProviderInfo {
        name: "DeepSeek",
        vendor: "deepseek",
        key_account: Some("DEEPSEEK_API_KEY"),
        default_model: "deepseek-flash",
        key_hint: "platform.deepseek.com/api_keys",
        scripted: false,
    },
    ProviderInfo {
        name: "Local",
        vendor: "ollama",
        key_account: None,
        default_model: "qwen3-vl:4b-instruct",
        key_hint: "Runs locally with Ollama, no API key needed",
        scripted: false,
    },
    ProviderInfo {
        name: "ChatGPT Plan",
        vendor: "chatgpt",
        key_account: None,
        default_model: "default",
        key_hint: "Uses your Codex CLI sign-in (codex login), no API key",
        scripted: false,
    },
    ProviderInfo {
        name: "Demo",
        vendor: "fake",
        key_account: None,
        default_model: "demo",
        key_hint: "Scripted demo model: no key, no network, dry-run only",
        scripted: true,
    },
];

pub fn provider_by_name(name: &str) -> &'static ProviderInfo {
    PROVIDERS
        .iter()
        .find(|p| p.name.eq_ignore_ascii_case(name))
        .unwrap_or(&PROVIDERS[0])
}

pub fn provider_spec(provider_name: &str, model: &str) -> String {
    let p = provider_by_name(provider_name);
    let m = model.trim();
    let chosen = if m.is_empty() { p.default_model } else { m };
    format!("{}:{}", p.vendor, chosen)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct DesktopSettings {
    pub mode: String, // "dry-run" | "background" | "drive" | "guide"
    pub provider: String,
    pub model: String,
    pub brain_url: String,
    pub auto_start_brain: bool,
    pub drive_consent: bool,
    pub confirm_risky: bool,
    pub private_mode: bool,
    pub target_app: Option<String>,
    pub speak_replies: bool,
    pub wake_word_enabled: bool,
    pub unlimited_turns: bool,
    pub fast_settle: bool,
    pub stt_mode: String, // "cloud" | "whisper-local"
    pub stt_language: String,
    pub live_provider: String,
    pub live_duplex: bool,
    pub talk_shortcut: String,
    pub app_notes_enabled: bool,
    pub onboarding_done: bool,
}

impl Default for DesktopSettings {
    fn default() -> Self {
        Self {
            mode: "dry-run".into(),
            provider: "Demo".into(),
            model: "demo".into(),
            brain_url: freefall_protocol::DEFAULT_BRAIN_URL.into(),
            auto_start_brain: true,
            drive_consent: false,
            confirm_risky: false,
            private_mode: false,
            target_app: None,
            speak_replies: true,
            wake_word_enabled: false,
            unlimited_turns: true,
            fast_settle: true,
            stt_mode: "cloud".into(),
            stt_language: String::new(),
            live_provider: "gemini-live:gemini-live-1".into(),
            live_duplex: true,
            talk_shortcut: "Ctrl+Space".into(),
            app_notes_enabled: true,
            onboarding_done: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SavedRoutine {
    pub name: String,
    pub app: Option<String>,
    pub plan: serde_json::Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaskHistoryEntry {
    pub id: String,
    pub title: String,
    pub state: String,
    pub mode: String,
    pub started_ms: u64,
    pub ended_ms: Option<u64>,
    pub steps: Vec<serde_json::Value>,
}

pub fn freefall_home_dir() -> PathBuf {
    let base = std::env::var_os("USERPROFILE")
        .or_else(|| std::env::var_os("HOME"))
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."));
    let dir = base.join(".freefall");
    let _ = fs::create_dir_all(&dir);
    dir
}

pub fn load_settings() -> DesktopSettings {
    let path = freefall_home_dir().join("desktop-settings.json");
    fs::read_to_string(path)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

pub fn save_settings(settings: &DesktopSettings) -> Result<(), String> {
    let path = freefall_home_dir().join("desktop-settings.json");
    let text = serde_json::to_string_pretty(settings).map_err(|e| e.to_string())?;
    fs::write(path, text).map_err(|e| e.to_string())
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct AppNotesFile {
    version: u32,
    apps: BTreeMap<String, Vec<String>>,
}

/// Shared with the Python CLI (`~/.freefall/app-notes.json`, schema v1: `{"version": 1, "apps": {...}}`).
pub fn load_app_notes() -> BTreeMap<String, Vec<String>> {
    let path = freefall_home_dir().join("app-notes.json");
    let Ok(raw) = fs::read_to_string(path) else {
        return BTreeMap::new();
    };
    if let Ok(parsed) = serde_json::from_str::<AppNotesFile>(&raw)
        && parsed.version == 1
    {
        return parsed.apps;
    }
    BTreeMap::new()
}

pub fn save_app_notes(notes: &BTreeMap<String, Vec<String>>) -> Result<(), String> {
    if notes.len() > 10 {
        return Err("Maximum 10 apps with per-app notes.".into());
    }
    for (app, lines) in notes {
        if app.trim().is_empty() || app.len() > 256 {
            return Err("Invalid app name for note.".into());
        }
        if lines.len() > 5 {
            return Err("Maximum 5 notes per app.".into());
        }
        for line in lines {
            if line.trim().is_empty() || line.len() > 200 {
                return Err("Each note must be 1â€“200 characters.".into());
            }
        }
    }
    let path = freefall_home_dir().join("app-notes.json");
    if notes.is_empty() {
        let _ = fs::remove_file(path);
        return Ok(());
    }
    let payload = AppNotesFile {
        version: 1,
        apps: notes.clone(),
    };
    let text = serde_json::to_string_pretty(&payload).map_err(|e| e.to_string())?;
    fs::write(path, text).map_err(|e| e.to_string())
}

pub fn load_routines() -> Vec<SavedRoutine> {
    let path = freefall_home_dir().join("routines.json");
    fs::read_to_string(path)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

pub fn save_routines(routines: &[SavedRoutine]) -> Result<(), String> {
    let path = freefall_home_dir().join("routines.json");
    let text = serde_json::to_string_pretty(routines).map_err(|e| e.to_string())?;
    fs::write(path, text).map_err(|e| e.to_string())
}

pub fn load_history() -> Vec<TaskHistoryEntry> {
    let path = freefall_home_dir().join("history.json");
    fs::read_to_string(path)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

pub fn save_history(mut history: Vec<TaskHistoryEntry>) -> Result<(), String> {
    history.truncate(200);
    let path = freefall_home_dir().join("history.json");
    let text = serde_json::to_string_pretty(&history).map_err(|e| e.to_string())?;
    fs::write(path, text).map_err(|e| e.to_string())
}

// ------------------------------------------------------------------ Credential Manager

#[cfg(windows)]
pub fn save_api_key(account: &str, secret: &str) -> Result<(), String> {
    freefall_windows::win::cred::save_secret(account, secret)
}

#[cfg(windows)]
pub fn load_api_key(account: &str) -> Result<Option<String>, String> {
    freefall_windows::win::cred::load_secret(account)
}

#[cfg(windows)]
pub fn delete_api_key(account: &str) -> Result<(), String> {
    freefall_windows::win::cred::delete_secret(account)
}

#[cfg(windows)]
pub fn has_api_key(account: &str) -> bool {
    freefall_windows::win::cred::has_secret(account)
}

#[cfg(not(windows))]
mod fallback_cred {
    use std::collections::BTreeMap;
    use std::sync::{Mutex, OnceLock};

    fn store() -> &'static Mutex<BTreeMap<String, String>> {
        static STORE: OnceLock<Mutex<BTreeMap<String, String>>> = OnceLock::new();
        STORE.get_or_init(|| Mutex::new(BTreeMap::new()))
    }

    pub fn save(account: &str, secret: &str) -> Result<(), String> {
        store()
            .lock()
            .map_err(|_| "lock poisoned".to_string())?
            .insert(account.to_string(), secret.to_string());
        Ok(())
    }

    pub fn load(account: &str) -> Result<Option<String>, String> {
        Ok(store()
            .lock()
            .map_err(|_| "lock poisoned".to_string())?
            .get(account)
            .cloned())
    }

    pub fn delete(account: &str) -> Result<(), String> {
        store()
            .lock()
            .map_err(|_| "lock poisoned".to_string())?
            .remove(account);
        Ok(())
    }
}

#[cfg(not(windows))]
pub fn save_api_key(account: &str, secret: &str) -> Result<(), String> {
    fallback_cred::save(account, secret)
}

#[cfg(not(windows))]
pub fn load_api_key(account: &str) -> Result<Option<String>, String> {
    fallback_cred::load(account)
}

#[cfg(not(windows))]
pub fn delete_api_key(account: &str) -> Result<(), String> {
    fallback_cred::delete(account)
}

#[cfg(not(windows))]
pub fn has_api_key(account: &str) -> bool {
    load_api_key(account)
        .ok()
        .flatten()
        .is_some_and(|s| !s.trim().is_empty())
}

pub fn key_status_map() -> BTreeMap<String, bool> {
    let mut map = BTreeMap::new();
    for p in PROVIDERS {
        if let Some(acc) = p.key_account {
            map.insert(acc.to_string(), has_api_key(acc));
        }
    }
    map
}

