//! Discovers and starts Linux desktop applications by their command-line tools.

use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::time::Duration;

use reviewer_core::ToolEnv;
use serde::Serialize;

/// Allows a launcher to report failure without waiting for a GUI to close.
const LAUNCH_TIMEOUT: Duration = Duration::from_secs(2);

/// An installed application as presented in Settings and the Open menu.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct App {
    /// Stable preference key, independent of the executable's name.
    pub id: &'static str,
    /// Display name.
    pub name: &'static str,
    /// Linux has no portable per-application usage history.
    last_used: Option<&'static str>,
    /// Executable selected from `PATH`, never supplied by the webview.
    #[serde(skip)]
    pub path: PathBuf,
}

impl App {
    /// Finds the first installed launcher under any of its distribution names.
    pub fn find(
        tools: &ToolEnv,
        id: &'static str,
        name: &'static str,
        programs: &[&str],
    ) -> Option<Self> {
        let program = programs.iter().find_map(|program| tools.which(program))?;
        Some(Self {
            id,
            name,
            last_used: None,
            // Some terminals start with the repository as their working
            // directory. Resolve relative `PATH` entries before changing it.
            path: std::path::absolute(program).ok()?,
        })
    }

    /// Launches a folder or file and reports the application used.
    pub fn launch(&self, command: Command, target: &str) -> Result<String, String> {
        run(command)
            .map(|()| self.name.to_owned())
            .map_err(|error| format!("{} couldn't open {target}: {error}", self.name))
    }
}

/// Falls back to the first installed app if the preference is absent or stale.
pub fn chosen<'a>(installed: &'a [App], choice: Option<&str>) -> Option<&'a App> {
    installed
        .iter()
        .find(|app| Some(app.id) == choice)
        .or_else(|| installed.first())
}

/// Reports early failures and reaps the child even if it stays open.
fn run(mut command: Command) -> Result<(), String> {
    let mut child = command
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|error| error.to_string())?;
    let (sender, receiver) = mpsc::channel();
    std::thread::spawn(move || {
        let _ = sender.send(child.wait());
    });
    match receiver.recv_timeout(LAUNCH_TIMEOUT) {
        Ok(Ok(status)) if status.success() => Ok(()),
        Ok(Ok(status)) => Err(format!("it exited with {status}")),
        Ok(Err(error)) => Err(error.to_string()),
        Err(mpsc::RecvTimeoutError::Timeout) => Ok(()),
        Err(mpsc::RecvTimeoutError::Disconnected) => Err("Lost the launcher status.".into()),
    }
}

/// Provides an isolated `PATH` with executable placeholders for launcher tests.
#[cfg(test)]
pub mod fixtures {
    use std::fs::OpenOptions;
    use std::os::unix::fs::OpenOptionsExt;

    use tempfile::TempDir;

    /// Creates a directory of fake programs without changing the environment.
    pub fn bin(programs: &[&str]) -> TempDir {
        let dir = tempfile::tempdir().expect("temporary bin directory");
        for program in programs {
            OpenOptions::new()
                .write(true)
                .create_new(true)
                .mode(0o755)
                .open(dir.path().join(program))
                .expect("executable placeholder");
        }
        dir
    }
}
