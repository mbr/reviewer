//! Uses the launcher's `PATH`, including any directories a wrapper prepends.

/// Returns the inherited search path without starting a login shell.
pub fn enriched_path() -> String {
    std::env::var_os("PATH")
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned()
}
