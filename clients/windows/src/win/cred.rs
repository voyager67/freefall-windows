//! Windows Credential Manager storage for Freefall API keys.
//!
//! Keys are stored as `CRED_TYPE_GENERIC` entries scoped to the current
//! Windows user (`CRED_PERSIST_LOCAL_MACHINE` / `CRED_PERSIST_ENTERPRISE` ->
//! `CRED_PERSIST_LOCAL_MACHINE` is per-user logon credential on Windows)
//! under the target name `Freefall/<ACCOUNT_NAME>`, matching macOS Keychain
//! semantics: secrets never touch disk in plaintext, logs, or WebSocket frames.

use windows::Win32::Security::Credentials::{
    CRED_PERSIST_LOCAL_MACHINE, CRED_TYPE_GENERIC, CREDENTIALW, CredDeleteW, CredFree, CredReadW,
    CredWriteW,
};
use windows::core::{PCWSTR, PWSTR};

const TARGET_PREFIX: &str = "Freefall/";

fn to_wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn target_name(account: &str) -> String {
    format!("{TARGET_PREFIX}{account}")
}

/// Save or overwrite a secret in the Windows Credential Manager.
pub fn save_secret(account: &str, secret: &str) -> Result<(), String> {
    if account.trim().is_empty() {
        return Err("empty credential account name".into());
    }
    let mut target = to_wide(&target_name(account));
    let mut user = to_wide(account);
    let mut blob = secret.as_bytes().to_vec();

    let cred = CREDENTIALW {
        Type: CRED_TYPE_GENERIC,
        TargetName: PWSTR(target.as_mut_ptr()),
        UserName: PWSTR(user.as_mut_ptr()),
        CredentialBlobSize: blob.len() as u32,
        CredentialBlob: if blob.is_empty() {
            std::ptr::null_mut()
        } else {
            blob.as_mut_ptr()
        },
        Persist: CRED_PERSIST_LOCAL_MACHINE,
        ..Default::default()
    };

    // SAFETY: `target`, `user`, and `blob` remain alive for the duration of `CredWriteW`.
    unsafe { CredWriteW(&cred, 0) }.map_err(|e| format!("CredWriteW failed for {account}: {e}"))
}

/// Load a secret from the Windows Credential Manager. Returns `Ok(None)` if not found.
pub fn load_secret(account: &str) -> Result<Option<String>, String> {
    if account.trim().is_empty() {
        return Ok(None);
    }
    let target = to_wide(&target_name(account));
    let mut cred_ptr: *mut CREDENTIALW = std::ptr::null_mut();

    // SAFETY: `target` is NUL-terminated; `cred_ptr` is freed via `CredFree` on success.
    let res = unsafe { CredReadW(PCWSTR(target.as_ptr()), CRED_TYPE_GENERIC, None, &mut cred_ptr) };
    if res.is_err() || cred_ptr.is_null() {
        return Ok(None);
    }
    let secret = unsafe {
        let cred = &*cred_ptr;
        let bytes = if cred.CredentialBlob.is_null() || cred.CredentialBlobSize == 0 {
            &[]
        } else {
            std::slice::from_raw_parts(cred.CredentialBlob, cred.CredentialBlobSize as usize)
        };
        let s = String::from_utf8_lossy(bytes).to_string();
        CredFree(cred_ptr as *const std::ffi::c_void);
        s
    };
    Ok(Some(secret))
}

/// Delete a secret from the Windows Credential Manager. Succeeds even if absent.
pub fn delete_secret(account: &str) -> Result<(), String> {
    if account.trim().is_empty() {
        return Ok(());
    }
    let target = to_wide(&target_name(account));
    // SAFETY: `target` is NUL-terminated.
    let _ = unsafe { CredDeleteW(PCWSTR(target.as_ptr()), CRED_TYPE_GENERIC, None) };
    Ok(())
}

/// Return true if a non-empty secret is stored for `account`.
pub fn has_secret(account: &str) -> bool {
    load_secret(account)
        .ok()
        .flatten()
        .is_some_and(|s| !s.trim().is_empty())
}
