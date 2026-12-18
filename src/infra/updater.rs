use crate::domain::{UpdateOptions, UpdateOutcome};
use anyhow::{bail, Context, Result};
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

mod asset;
mod replace;

/// Self-updater that downloads and verifies releases from GitHub.
pub struct Updater;

impl Updater {
    /// Checks for a newer release and installs it unless `check_only` is set.
    pub async fn run(opts: &UpdateOptions) -> Result<UpdateOutcome> {
        let current = env!("CARGO_PKG_VERSION").to_string();
        let client = asset::http_client()?;
        let tag = asset::latest_tag(&client).await?;
        let latest = tag.trim_start_matches('v').to_string();

        if !opts.force && latest == current {
            return Ok(UpdateOutcome::UpToDate { current, latest });
        }
        if opts.check_only {
            return Ok(UpdateOutcome::Available { current, latest });
        }

        let binary = download_binary(&client, &tag).await?;
        let target = std::env::current_exe().context("Failed to locate current executable")?;

        match replace::replace_binary(&target, &binary) {
            Ok(()) => {
                replace::sync_secondaries(&target);
                Ok(UpdateOutcome::Updated {
                    from: current,
                    to: latest,
                    path: target,
                })
            }
            Err(err) if err.kind() == ErrorKind::PermissionDenied => {
                build_from_source(latest, &target)
            }
            Err(err) => Err(err).with_context(|| format!("Failed to replace {}", target.display())),
        }
    }
}

async fn download_binary(client: &reqwest::Client, tag: &str) -> Result<Vec<u8>> {
    let name = asset::asset_name()?;
    let archive = asset::download(client, tag, &name).await?;
    asset::verify(client, tag, &name, &archive).await?;
    replace::extract_binary(&name, &archive)
}

fn build_from_source(latest: String, target: &Path) -> Result<UpdateOutcome> {
    let status = std::process::Command::new("cargo")
        .args([
            "install",
            "--git",
            "https://github.com/Praveensenpai/kuroko",
            "--force",
            "--quiet",
        ])
        .status()
        .context("Failed to run `cargo install` fallback")?;

    if !status.success() {
        bail!("Binary replacement denied and `cargo install` fallback exited with {status}");
    }

    sync_cargo_install(target);
    Ok(UpdateOutcome::BuiltFromSource { to: latest })
}

fn sync_cargo_install(target: &Path) {
    let Some(home) = std::env::var_os("HOME").map(PathBuf::from) else {
        return;
    };
    let installed = home.join(".cargo/bin/kuroko");
    if installed.is_file() && installed != target {
        let _ = std::fs::copy(&installed, target);
    }
}
