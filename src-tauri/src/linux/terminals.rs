//! Opens registered worktrees in Linux terminal emulators.

use std::process::Command;

use reviewer_core::ToolEnv;
use serde::Serialize;

use crate::apps::{App, chosen};

/// Launcher names double as preference ids, in automatic choice order.
const KNOWN: &[(&str, &str)] = &[
    ("ghostty", "Ghostty"),
    ("wezterm", "WezTerm"),
    ("kitty", "kitty"),
    ("alacritty", "Alacritty"),
    ("foot", "foot"),
    ("ptyxis", "Ptyxis"),
    ("kgx", "GNOME Console"),
    ("gnome-terminal", "GNOME Terminal"),
    ("konsole", "Konsole"),
    ("xfce4-terminal", "Xfce Terminal"),
    ("xdg-terminal-exec", "Desktop default terminal"),
    ("x-terminal-emulator", "System default terminal"),
    ("xterm", "XTerm"),
];

/// Terminals available in Settings and the Open menu.
#[derive(Serialize)]
pub struct Terminals {
    /// Installed terminals in preference order.
    installed: Vec<App>,
    /// The automatic id, or an empty string when no terminal was found.
    automatic: &'static str,
}

/// Lists terminal launchers on the inherited `PATH`.
pub fn detect() -> Terminals {
    detect_on(&ToolEnv::inherited())
}

/// Resolves terminals in catalog order, regardless of `PATH` order.
fn detect_on(tools: &ToolEnv) -> Terminals {
    let installed: Vec<_> = KNOWN
        .iter()
        .filter_map(|&(id, name)| App::find(tools, id, name, &[id]))
        .collect();
    Terminals {
        automatic: installed.first().map_or("", |app| app.id),
        installed,
    }
}

/// Opens a terminal in the worktree without passing a command to a shell.
pub fn open(folder: &str, choice: Option<&str>) -> Result<String, String> {
    let terminals = detect();
    let app = chosen(&terminals.installed, choice)
        .ok_or_else(|| "No supported terminal was found on PATH.".to_owned())?;
    app.launch(launch_command(app, folder), folder)
}

/// Uses an explicit directory option for clients of an existing terminal
/// process, which need not share the launcher's working directory.
fn launch_command(app: &App, folder: &str) -> Command {
    let mut command = Command::new(&app.path);
    match app.id {
        "wezterm" => command.args(["start", "--cwd", folder]),
        "kitty" => command.args(["--directory", folder]),
        "konsole" => command.args(["--workdir", folder]),
        "alacritty" => command.args(["--working-directory", folder]),
        "xdg-terminal-exec" => command.arg(format!("--dir={folder}")),
        "x-terminal-emulator" | "xterm" => command.current_dir(folder),
        _ => command.arg(format!("--working-directory={folder}")),
    };
    command
}

/// Exercises terminal discovery and directory passing without opening a GUI.
#[cfg(test)]
mod tests {
    use std::path::Path;

    use reviewer_core::ToolEnv;

    use crate::apps::chosen;
    use crate::apps::fixtures::bin;

    use super::{detect_on, launch_command};

    /// Shell syntax in a folder is data, never a command or part of one.
    #[test]
    fn selected_terminal_gets_a_literal_working_directory() {
        let dir = bin(&["wezterm", "ghostty", "x-terminal-emulator"]);
        let terminals = detect_on(&ToolEnv::with_path(dir.path()));
        assert_eq!(terminals.automatic, "ghostty");
        let folder = "/tmp/work tree; $(echo x)";
        let launch = |choice| {
            let app = chosen(&terminals.installed, choice).expect("terminal");
            launch_command(app, folder)
        };
        let ghostty = launch(None);
        assert_eq!(
            ghostty.get_program(),
            dir.path().join("ghostty").as_os_str()
        );
        assert_eq!(
            ghostty.get_args().collect::<Vec<_>>(),
            ["--working-directory=/tmp/work tree; $(echo x)"]
        );
        let wezterm = launch(Some("wezterm"));
        assert_eq!(
            wezterm.get_args().collect::<Vec<_>>(),
            ["start", "--cwd", folder]
        );
        let default = launch(Some("x-terminal-emulator"));
        assert_eq!(default.get_args().count(), 0);
        assert_eq!(default.get_current_dir(), Some(Path::new(folder)));
    }
}
