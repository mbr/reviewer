//! Checks where the stdio bridge looks for the running app's socket on Linux.

#![cfg(target_os = "linux")]

use std::env;
use std::path::PathBuf;
use std::process::Command;

use reviewer_mcp::{data_dir_for, socket_path};

/// Runs each case in a fresh process so changing `HOME` cannot affect other tests.
#[test]
fn linux_socket_location() {
    if let Some(expected) = env::var_os("REVIEWER_TEST_SOCKET") {
        let dir = data_dir_for("dev.elph.reviewer").expect("app data directory");
        assert_eq!(socket_path(&dir), PathBuf::from(expected));
        return;
    }

    let fallback = "/home/test/.local/share/dev.elph.reviewer/agents.sock";
    for (xdg, expected) in [
        (
            Some("/data with spaces"),
            "/data with spaces/dev.elph.reviewer/agents.sock",
        ),
        (None, fallback),
        (Some("relative"), fallback),
        (Some(""), fallback),
    ] {
        let mut test = Command::new(env::current_exe().expect("test executable"));
        test.args(["--exact", "linux_socket_location"])
            .env("HOME", "/home/test")
            .env("REVIEWER_TEST_SOCKET", expected)
            .env_remove("XDG_DATA_HOME");
        if let Some(path) = xdg {
            test.env("XDG_DATA_HOME", path);
        }
        let output = test.output().expect("run socket path test");
        assert!(output.status.success(), "XDG_DATA_HOME={xdg:?}: {output:?}");
    }
}
