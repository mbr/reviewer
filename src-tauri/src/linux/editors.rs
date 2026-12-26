//! Opens worktrees and files at the pinned revision in Linux editors.

use std::process::Command;

use reviewer_core::ToolEnv;
use serde::Serialize;

use crate::apps::{App, chosen};

/// Preference id, display name and launcher aliases, in automatic choice order.
const KNOWN: &[(&str, &str, &[&str])] = &[
    ("vscode", "VS Code", &["code"]),
    ("zed", "Zed", &["zeditor", "zed-editor", "zed"]),
    ("cursor", "Cursor", &["cursor"]),
    ("vscodium", "VSCodium", &["codium"]),
    ("code-oss", "Code - OSS", &["code-oss"]),
    ("sublime", "Sublime Text", &["subl"]),
    ("pycharm", "PyCharm", &["pycharm"]),
    ("webstorm", "WebStorm", &["webstorm"]),
    ("intellij", "IntelliJ IDEA", &["idea"]),
];

/// Editors available in Settings and the Open menu.
#[derive(Serialize)]
pub struct Editors {
    /// Installed editors in preference order.
    installed: Vec<App>,
    /// The editor selected without an explicit preference, if any.
    automatic: Option<&'static str>,
}

/// Lists editors available to the running application.
pub fn detect() -> Editors {
    detect_on(&ToolEnv::inherited())
}

/// Resolves each editor once even when several aliases are present.
fn detect_on(tools: &ToolEnv) -> Editors {
    let installed: Vec<_> = KNOWN
        .iter()
        .filter_map(|&(id, name, programs)| App::find(tools, id, name, programs))
        // `/usr/sbin/zed` is the ZFS event daemon, not the editor.
        .filter(|app| !app.path.ends_with("sbin/zed"))
        .collect();
    Editors {
        automatic: installed.first().map(|app| app.id),
        installed,
    }
}

impl Editors {
    /// Resolves a saved preference against the current installation.
    fn select(&self, choice: Option<&str>) -> Result<&App, String> {
        chosen(&self.installed, choice)
            .ok_or_else(|| "No supported editor was found on PATH.".into())
    }
}

/// Opens a repository folder as the editor's workspace.
pub fn open(folder: &str, choice: Option<&str>) -> Result<String, String> {
    let editors = detect();
    let app = editors.select(choice)?;
    app.launch(folder_command(app, folder), folder)
}

/// Opens a file at a one-based line with its worktree as the workspace.
pub fn open_file(
    folder: &str,
    file: &str,
    line: Option<u32>,
    choice: Option<&str>,
    path: &str,
) -> Result<String, String> {
    let editors = detect_on(&ToolEnv::with_path(path));
    let app = editors.select(choice)?;
    let mut command = file_command(app, folder, file, line);
    command.env("PATH", path);
    app.launch(command, file)
}

/// Prevents an editor terminal's environment from redirecting the launch to
/// the parent workspace or running the editor as plain Node.
fn folder_command(app: &App, folder: &str) -> Command {
    let mut command = Command::new(&app.path);
    command
        .env_remove("VSCODE_IPC_HOOK_CLI")
        .env_remove("ELECTRON_RUN_AS_NODE")
        .arg(folder);
    command
}

/// Adds a file location using the chosen editor's command-line syntax.
fn file_command(app: &App, folder: &str, file: &str, line: Option<u32>) -> Command {
    let mut command = folder_command(app, folder);
    match app.id {
        "pycharm" | "webstorm" | "intellij" => {
            if let Some(line) = line {
                command.arg("--line").arg(line.to_string());
            }
            command.arg(file);
        }
        _ => {
            if matches!(app.id, "vscode" | "cursor" | "vscodium" | "code-oss") {
                command.arg("-g");
            }
            match line {
                Some(line) => command.arg(format!("{file}:{line}")),
                None => command.arg(file),
            };
        }
    }
    command
}

/// Exercises discovery and the exact arguments passed to editor launchers.
#[cfg(test)]
mod tests {
    use std::fs;

    use reviewer_core::ToolEnv;
    use serde_json::json;

    use crate::apps::fixtures::bin;

    use super::{detect_on, file_command, folder_command};

    /// Only executable launchers count, and aliases share a preference id.
    #[test]
    fn discovery_respects_the_supplied_path_and_falls_back_for_a_stale_choice() {
        let dir = bin(&["zeditor", "zed", "cursor"]);
        fs::write(dir.path().join("code"), "").expect("non-executable file");
        let editors = detect_on(&ToolEnv::with_path(dir.path()));
        assert_eq!(
            json!(editors),
            json!({
                "installed": [
                    {"id": "zed", "name": "Zed", "lastUsed": null},
                    {"id": "cursor", "name": "Cursor", "lastUsed": null}
                ],
                "automatic": "zed"
            })
        );
        let fallback = editors.select(Some("vscode")).expect("fallback");
        assert_eq!(fallback.path, dir.path().join("zeditor"));
        assert_eq!(editors.select(Some("cursor")).expect("choice").id, "cursor");
        assert!(detect_on(&ToolEnv::with_path("")).select(None).is_err());
    }

    /// The editor receives literal paths even when they contain shell syntax.
    #[test]
    fn file_locations_keep_the_workspace_and_use_the_editors_line_syntax() {
        let dir = bin(&["code", "zed", "idea"]);
        let editors = detect_on(&ToolEnv::with_path(dir.path()));
        let folder = "/my repo; $(echo x)";
        let file = "/my repo; $(echo x)/a'b.rs";
        let args = |id, line| {
            let app = editors.select(Some(id)).expect("editor");
            file_command(app, folder, file, line)
                .get_args()
                .map(|arg| arg.to_str().expect("UTF-8 argument").to_owned())
                .collect::<Vec<_>>()
        };
        let at_line = format!("{file}:12");
        assert_eq!(args("vscode", Some(12)), [folder, "-g", &at_line]);
        assert_eq!(args("zed", Some(12)), [folder, &at_line]);
        assert_eq!(args("zed", None), [folder, file]);
        assert_eq!(args("intellij", Some(12)), [folder, "--line", "12", file]);
        let app = editors.select(None).expect("automatic editor");
        let command = folder_command(app, folder);
        assert_eq!(command.get_program(), dir.path().join("code").as_os_str());
        assert_eq!(command.get_args().collect::<Vec<_>>(), [folder]);
    }
}
