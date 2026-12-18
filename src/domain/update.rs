use serde::Serialize;
use std::path::PathBuf;

/// Options controlling `kuroko update` execution.
#[derive(Debug, Clone, Default)]
pub struct UpdateOptions {
    /// Report whether an update is available without installing it.
    pub check_only: bool,
    /// Reinstall even when the running version already matches the latest tag.
    pub force: bool,
}

/// Outcome of a `kuroko update` run.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum UpdateOutcome {
    /// Running build is already the latest release.
    UpToDate { current: String, latest: String },
    /// A newer release exists but was not installed (`--check`).
    Available { current: String, latest: String },
    /// The running binary was replaced in place.
    Updated {
        from: String,
        to: String,
        path: PathBuf,
    },
    /// Binary replacement lacked write permission; fell back to `cargo install --git`.
    BuiltFromSource { to: String },
}
