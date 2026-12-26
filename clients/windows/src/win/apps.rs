//! Running application discovery (for Private mode app picker) and safe app
//! launching (for `open "App"` commands on Windows).

use std::collections::BTreeMap;
use std::path::Path;

use windows::Win32::UI::Shell::ShellExecuteW;
use windows::Win32::UI::WindowsAndMessaging::{
    BringWindowToTop, IsIconic, SW_RESTORE, SW_SHOWNORMAL, SetForegroundWindow, ShowWindow,
};
use windows::core::PCWSTR;

use super::probe;

#[derive(Debug, Clone)]
pub struct RunningApp {
    /// Executable stem without `.exe` (e.g. `"notepad"`, `"chrome"`).
    pub exe: String,
    /// Human-readable display label (e.g. `"Notepad"`).
    pub display_name: String,
    /// Process ID of the topmost visible window.
    pub pid: u32,
}

/// List visible, non-cloaked top-level applications currently open on Windows,
/// deduplicated by executable name and sorted alphabetically.
pub fn list_running_apps() -> Vec<RunningApp> {
    let mut by_exe: BTreeMap<String, RunningApp> = BTreeMap::new();
    for (_hwnd, info) in probe::windows() {
        let pid = info.owner.pid;
        let Some(path) = probe::image_path(pid) else {
            continue;
        };
        let stem = Path::new(&path)
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("")
            .trim();
        if stem.is_empty() {
            continue;
        }
        let key = stem.to_lowercase();
        if matches!(
            key.as_str(),
            "explorer"
                | "textinputhost"
                | "applicationframehost"
                | "shellexperiencehost"
                | "searchhost"
                | "freefall-desktop"
        ) {
            continue;
        }
        by_exe.entry(key).or_insert_with(|| {
            let mut chars = stem.chars();
            let display_name = match chars.next() {
                Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
                None => stem.to_string(),
            };
            RunningApp {
                exe: stem.to_string(),
                display_name,
                pid,
            }
        });
    }
    by_exe.into_values().collect()
}

fn to_wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

/// Map common human-friendly Windows app names to their executable or URI target.
pub fn resolve_app_alias(name: &str) -> &str {
    match name.trim().to_ascii_lowercase().as_str() {
        "google chrome" | "chrome" => "chrome",
        "microsoft edge" | "edge" => "msedge",
        "mozilla firefox" | "firefox" => "firefox",
        "brave" | "brave browser" => "brave",
        "notepad" => "notepad",
        "calculator" | "calc" => "calc",
        "paint" | "ms paint" | "mspaint" => "mspaint",
        "file explorer" | "windows explorer" | "explorer" => "explorer",
        "settings" | "windows settings" => "ms-settings:",
        "vs code" | "vscode" | "visual studio code" => "code",
        "task manager" => "taskmgr",
        "terminal" | "windows terminal" => "wt",
        "command prompt" | "cmd" => "cmd",
        "powershell" | "windows powershell" => "powershell",
        "word" | "microsoft word" => "winword",
        "excel" | "microsoft excel" => "excel",
        "powerpoint" | "microsoft powerpoint" => "powerpnt",
        "snipping tool" => "snippingtool",
        "control panel" => "control",
        _ => name.trim(),
    }
}

/// If a visible top-level window matching `name` or its resolved exe stem is already
/// running, restore it (if minimized) and bring it to the foreground.
fn focus_existing_window(name: &str, resolved: &str) -> bool {
    let want_raw = name.trim().to_ascii_lowercase();
    let want_exe = resolved
        .trim()
        .to_ascii_lowercase()
        .trim_end_matches(".exe")
        .to_string();
    if want_raw.is_empty() || want_exe.contains(':') || want_exe.contains('\\') || want_exe.contains('/') {
        return false;
    }
    for (raw_hwnd, info) in probe::windows() {
        let stem = probe::image_path(info.owner.pid)
            .and_then(|p| {
                Path::new(&p)
                    .file_stem()
                    .and_then(|s| s.to_str())
                    .map(|s| s.to_ascii_lowercase())
            })
            .unwrap_or_default();
        let title = probe::title(raw_hwnd).to_ascii_lowercase();
        let matched = (!stem.is_empty() && (stem == want_exe || stem == want_raw))
            || (!title.is_empty() && (title == want_raw || title.contains(&want_raw)));
        if matched {
            let h = probe::hwnd(raw_hwnd);
            // SAFETY: `h` is a live top-level HWND returned by `probe::windows()`.
            unsafe {
                if IsIconic(h).as_bool() {
                    let _ = ShowWindow(h, SW_RESTORE);
                }
                let _ = BringWindowToTop(h);
                let _ = SetForegroundWindow(h);
            }
            return true;
        }
    }
    false
}

/// Launch or focus an application or folder by name using `ShellExecuteW`
/// (with `open` verb, never invoking a shell command interpreter).
pub fn launch_app(name: &str) -> Result<(), String> {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        return Err("empty app name".into());
    }
    if trimmed.contains('&') || trimmed.contains('|') || trimmed.contains(';') || trimmed.contains('\n') {
        return Err("bad_command: invalid characters in open target".into());
    }
    let resolved = resolve_app_alias(trimmed);
    if focus_existing_window(trimmed, resolved) {
        return Ok(());
    }
    let verb = to_wide("open");
    let target = to_wide(resolved);
    // SAFETY: `verb` and `target` are NUL-terminated wide strings.
    let result = unsafe {
        ShellExecuteW(
            None,
            PCWSTR(verb.as_ptr()),
            PCWSTR(target.as_ptr()),
            PCWSTR::null(),
            PCWSTR::null(),
            SW_SHOWNORMAL,
        )
    };
    if (result.0 as isize) <= 32 {
        return Err(format!(
            "could not open {trimmed:?} (ShellExecute code {})",
            result.0 as isize
        ));
    }
    Ok(())
}
