//! Platform-specific instructions for installing the tools Reviewer needs.

/// How to install git.
pub(crate) const INSTALL_GIT: &str = if cfg!(windows) {
    "`winget install --id Git.Git`"
} else if cfg!(target_os = "macos") {
    "`xcode-select --install` or `brew install git`"
} else {
    "your distribution's package manager (on Ubuntu, `sudo apt install git`)"
};

/// How to get a newer git.
pub(crate) const UPDATE_GIT: &str = if cfg!(target_os = "macos") {
    "`brew install git`"
} else {
    INSTALL_GIT
};

/// How to install the GitHub CLI, as in the transport's own diagnostic.
pub(crate) const INSTALL_GH: &str = reviewer_github::GhTransport::INSTALL_HINT;
