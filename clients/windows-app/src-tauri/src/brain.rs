//! Managed Python brain lifecycle (`freefall serve`): auto-starts on loopback
//! when no external brain is running, injects Credential Manager keys ONLY into
//! the child process environment (never args, files, or WebSocket), keeps stdin
//! open with `FREEFALL_EXIT_WITH_APP=1`, and restarts on model/key changes.

use std::collections::BTreeMap;
use std::fs::{self, OpenOptions};
use std::net::{SocketAddr, TcpStream};
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use crate::state::{self, DesktopSettings};

pub struct BrainManager {
    child: Option<Child>,
    managed_endpoint: Option<(String, u16)>,
    owner_token: Option<String>,
    pub log_path: PathBuf,
}

impl BrainManager {
    pub fn new() -> Self {
        let log_dir = std::env::var_os("LOCALAPPDATA")
            .map(PathBuf::from)
            .unwrap_or_else(state::freefall_home_dir)
            .join("Freefall");
        let _ = fs::create_dir_all(&log_dir);
        Self {
            child: None,
            managed_endpoint: None,
            owner_token: None,
            log_path: log_dir.join("brain.log"),
        }
    }

    pub fn owner_token(&self) -> Option<String> {
        self.owner_token.clone()
    }

    pub fn is_managed_running(&mut self) -> bool {
        if let Some(child) = self.child.as_mut() {
            match child.try_wait() {
                Ok(None) => return true,
                _ => {
                    self.child = None;
                    self.managed_endpoint = None;
                    self.owner_token = None;
                }
            }
        }
        false
    }

    /// Ensure a brain is reachable at `settings.brain_url`. If it points to
    /// loopback and nothing is listening yet (and `auto_start_brain` is true),
    /// spawn the Python brain with secrets from Windows Credential Manager.
    pub fn ensure_running(&mut self, settings: &DesktopSettings) -> Result<String, String> {
        let Some((host, port)) = parse_local_endpoint(&settings.brain_url) else {
            return Ok("Using remote brain URL.".into());
        };
        if probe_port(&host, port) {
            if self.is_managed_running() {
                return Ok(format!("Managed brain running on {host}:{port}."));
            }
            return Ok(format!(
                "Connected to external brain already running on {host}:{port}."
            ));
        }
        if !settings.auto_start_brain {
            return Err(format!(
                "No brain listening at {host}:{port} and auto-start is disabled."
            ));
        }
        self.start(settings, &host, port)
    }

    pub fn restart(&mut self, settings: &DesktopSettings) -> Result<String, String> {
        self.stop();
        let Some((host, port)) = parse_local_endpoint(&settings.brain_url) else {
            return Ok("Remote brain configured; skipping local restart.".into());
        };
        if probe_port(&host, port) {
            return Ok(format!(
                "External brain is already listening on {host}:{port}; reconnecting."
            ));
        }
        if !settings.auto_start_brain {
            return Ok("Local brain stopped (auto-start disabled).".into());
        }
        self.start(settings, &host, port)
    }

    pub fn stop(&mut self) {
        if let Some(mut child) = self.child.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
        self.managed_endpoint = None;
        self.owner_token = None;
    }

    fn start(&mut self, settings: &DesktopSettings, host: &str, port: u16) -> Result<String, String> {
        let (python_exe, repo_root) = locate_python_brain()?;
        let spec = state::provider_spec(&settings.provider, &settings.model);

        let mut cmd = Command::new(&python_exe);
        cmd.args([
            "-m",
            "freefall.cli",
            "serve",
            "--host",
            host,
            "--port",
            &port.to_string(),
            "--provider",
            &spec,
        ]);
        if settings.provider.eq_ignore_ascii_case("Demo") {
            cmd.args(["--decider", "local"]);
        }
        let keys = collect_brain_keys(settings);
        if settings.stt_mode == "whisper-local" {
            cmd.args(["--stt", "whisper-local"]);
        } else if settings.provider.eq_ignore_ascii_case("Gemini")
            || (keys.contains_key("GEMINI_API_KEY") && !keys.contains_key("OPENAI_API_KEY"))
        {
            let m = settings.model.trim();
            let stt_spec = if settings.provider.eq_ignore_ascii_case("Gemini") && !m.is_empty() && !m.eq_ignore_ascii_case("demo") {
                format!("gemini:{m}")
            } else {
                "gemini:gemini-3.5-flash-lite".to_string()
            };
            cmd.args(["--stt", &stt_spec]);
        } else if settings.provider.eq_ignore_ascii_case("DeepSeek")
            && !keys.contains_key("OPENAI_API_KEY")
        {
            cmd.args(["--stt", "deepseek:asr"]);
        }
        if !settings.stt_language.trim().is_empty() {
            let lang = settings.stt_language.trim();
            cmd.args(["--stt-language", lang]);
            cmd.env("FREEFALL_STT_LANGUAGE", lang);
        }
        let effective_live = if settings.live_duplex
            && (settings.live_provider.trim().is_empty()
                || settings.live_provider.trim().starts_with("gemini-live"))
        {
            "gemini-duplex:gemini-live-duplex-1"
        } else {
            settings.live_provider.trim()
        };
        if !effective_live.is_empty() {
            cmd.env("FREEFALL_LIVE_PROVIDER", effective_live);
        }
        let owner_token = freefall_client_core::owner::random_hex().ok();
        if let Some(tok) = &owner_token {
            cmd.env(freefall_client_core::owner::TOKEN_ENV, tok);
        }

        // Inject only the needed Credential Manager secrets into the child env.
        let key_names: Vec<String> = keys.keys().cloned().collect();
        for (k, v) in &keys {
            cmd.env(k, v);
        }
        cmd.env("FREEFALL_APP_KEYS", key_names.join(","));
        if settings.unlimited_turns {
            cmd.env("FREEFALL_UNLIMITED_TURNS", "1");
            cmd.env("FREEFALL_MAX_SECONDS", "600");
        }
        if settings.fast_settle {
            cmd.env("FREEFALL_FAST_SETTLE", "1");
        }
        cmd.env("FREEFALL_EXIT_WITH_APP", "1");
        cmd.env("PYTHONUNBUFFERED", "1");

        if let Some(root) = &repo_root {
            cmd.current_dir(root);
            let src_dir = root.join("src");
            if src_dir.is_dir() {
                cmd.env("PYTHONPATH", src_dir);
            }
        }

        let log_file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.log_path)
            .map_err(|e| format!("could not open brain log {}: {e}", self.log_path.display()))?;
        let log_err = log_file.try_clone().map_err(|e| e.to_string())?;

        // Keep stdin piped so `FREEFALL_EXIT_WITH_APP=1` shuts the brain down if the app exits.
        cmd.stdin(Stdio::piped())
            .stdout(Stdio::from(log_file))
            .stderr(Stdio::from(log_err));

        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            const CREATE_NO_WINDOW: u32 = 0x0800_0000;
            cmd.creation_flags(CREATE_NO_WINDOW);
        }

        let child = cmd
            .spawn()
            .map_err(|e| format!("failed to launch Python brain ({}): {e}", python_exe.display()))?;
        self.child = Some(child);
        self.managed_endpoint = Some((host.to_string(), port));
        self.owner_token = owner_token;

        let deadline = Instant::now() + Duration::from_secs(12);
        while Instant::now() < deadline {
            if probe_port(host, port) {
                return Ok(format!("Started local brain ({spec}) on {host}:{port}."));
            }
            if !self.is_managed_running() {
                return Err(format!(
                    "Python brain exited immediately. Check log at {}",
                    self.log_path.display()
                ));
            }
            std::thread::sleep(Duration::from_millis(150));
        }
        Err(format!(
            "Timed out waiting for brain on {host}:{port}. Check log at {}",
            self.log_path.display()
        ))
    }
}

impl Drop for BrainManager {
    fn drop(&mut self) {
        self.stop();
    }
}

fn collect_brain_keys(settings: &DesktopSettings) -> BTreeMap<String, String> {
    let mut accounts: Vec<&str> = Vec::new();
    if let Some(acc) = state::provider_by_name(&settings.provider).key_account {
        accounts.push(acc);
    }
    let live_vendor = settings
        .live_provider
        .split(':')
        .next()
        .unwrap_or("")
        .to_ascii_lowercase();
    match live_vendor.as_str() {
        "gemini-live" | "gemini-duplex" | "gemini" => accounts.push("GEMINI_API_KEY"),
        "openai-realtime" | "realtime" | "openai" => accounts.push("OPENAI_API_KEY"),
        _ => {}
    }
    accounts.push("OPENAI_API_KEY");

    let mut out = BTreeMap::new();
    for acc in accounts {
        if out.contains_key(acc) {
            continue;
        }
        if let Ok(Some(val)) = state::load_api_key(acc)
            && !val.trim().is_empty()
        {
            out.insert(acc.to_string(), val);
        }
    }
    out
}

pub fn parse_local_endpoint(url: &str) -> Option<(String, u16)> {
    let rest = url
        .strip_prefix("ws://")
        .or_else(|| url.strip_prefix("wss://"))?;
    let host_port = rest.split('/').next()?;
    let (host, port) = match host_port.rsplit_once(':') {
        Some((h, p)) => (h, p.parse::<u16>().ok()?),
        None => (host_port, 8765),
    };
    let h = host.to_ascii_lowercase();
    if matches!(h.as_str(), "127.0.0.1" | "localhost" | "::1" | "[::1]") {
        Some((
            if h == "localhost" {
                "127.0.0.1".into()
            } else {
                h
            },
            port,
        ))
    } else {
        None
    }
}

pub fn probe_port(host: &str, port: u16) -> bool {
    let addr = format!("{host}:{port}");
    if let Ok(sock) = addr.parse::<SocketAddr>() {
        return TcpStream::connect_timeout(&sock, Duration::from_millis(200)).is_ok();
    }
    TcpStream::connect(&addr).is_ok()
}

/// Locate bundled embeddable Python (MSI install), `~/.freefall/install.json`,
/// `FREEFALL_REPO_ROOT`, repo `.venv`, or system Python.
pub fn locate_python_brain() -> Result<(PathBuf, Option<PathBuf>), String> {
    if let Ok(exe) = std::env::current_exe()
        && let Some(bin_dir) = exe.parent()
    {
        // 1. MSI layout: <install>\bin\freefall-desktop.exe -> <install>\brain\python\python.exe
        if let Some(root) = bin_dir.parent() {
            let bundled = root.join("brain").join("python").join("python.exe");
            if bundled.is_file() {
                return Ok((bundled, Some(root.to_path_buf())));
            }
        }
        // 2. Repo dev layout: walk ancestors looking for pyproject.toml + .venv
        let mut cur = Some(bin_dir);
        while let Some(dir) = cur {
            if dir.join("pyproject.toml").is_file() {
                let venv_win = dir.join(".venv").join("Scripts").join("python.exe");
                if venv_win.is_file() {
                    return Ok((venv_win, Some(dir.to_path_buf())));
                }
                let venv_unix = dir.join(".venv").join("bin").join("python3");
                if venv_unix.is_file() {
                    return Ok((venv_unix, Some(dir.to_path_buf())));
                }
                return Ok((PathBuf::from("python"), Some(dir.to_path_buf())));
            }
            cur = dir.parent();
        }
    }

    // 3. Recorded install pointer (~/.freefall/install.json, written by build-windows.ps1)
    let install_json = state::freefall_home_dir().join("install.json");
    if let Ok(raw) = fs::read_to_string(&install_json)
        && let Ok(val) = serde_json::from_str::<serde_json::Value>(&raw)
    {
        let root = val.get("root").and_then(|v| v.as_str()).map(PathBuf::from);
        if let Some(py) = val.get("python").and_then(|v| v.as_str()).map(PathBuf::from)
            && py.is_file()
        {
            return Ok((py, root));
        }
    }

    // 4. Explicit FREEFALL_REPO_ROOT environment variable
    if let Ok(root_str) = std::env::var("FREEFALL_REPO_ROOT") {
        let root = PathBuf::from(root_str);
        let venv_win = root.join(".venv").join("Scripts").join("python.exe");
        if venv_win.is_file() {
            return Ok((venv_win, Some(root)));
        }
    }

    // 5. Current working directory
    if let Ok(cwd) = std::env::current_dir() {
        let venv_win = cwd.join(".venv").join("Scripts").join("python.exe");
        if venv_win.is_file() {
            return Ok((venv_win, Some(cwd)));
        }
    }
    Ok((PathBuf::from("python"), None))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_loopback_endpoints_only() {
        assert_eq!(
            parse_local_endpoint("ws://127.0.0.1:8765/v1/session"),
            Some(("127.0.0.1".into(), 8765))
        );
        assert_eq!(
            parse_local_endpoint("ws://localhost:9000/v1/session"),
            Some(("127.0.0.1".into(), 9000))
        );
        assert_eq!(parse_local_endpoint("wss://example.com/v1/session"), None);
    }
}
