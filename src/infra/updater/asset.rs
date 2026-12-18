use anyhow::{bail, Context, Result};
use sha2::{Digest, Sha256};
use std::fmt::Write as _;
use std::time::Duration;

const REPO: &str = "https://github.com/Praveensenpai/kuroko";

/// Builds an HTTP client configured for GitHub release downloads.
pub fn http_client() -> Result<reqwest::Client> {
    reqwest::Client::builder()
        .user_agent(concat!("kuroko/", env!("CARGO_PKG_VERSION")))
        .timeout(Duration::from_secs(120))
        .build()
        .context("Failed to initialize HTTP client")
}

/// Resolves the latest release tag by following GitHub's `/releases/latest` redirect.
pub async fn latest_tag(client: &reqwest::Client) -> Result<String> {
    let url = format!("{REPO}/releases/latest");
    let resp = client
        .get(&url)
        .send()
        .await
        .with_context(|| format!("Failed to reach {url}"))?
        .error_for_status()
        .with_context(|| format!("Release lookup failed at {url}"))?;

    let effective = resp.url().as_str();
    effective
        .rsplit('/')
        .next()
        .filter(|t| !t.is_empty() && *t != "latest")
        .map(str::to_string)
        .with_context(|| format!("Could not parse release tag from redirect URL: {effective}"))
}

/// Returns the expected release archive filename for the host OS and architecture.
pub fn asset_name() -> Result<String> {
    let os = std::env::consts::OS;
    let arch = std::env::consts::ARCH;
    match (os, arch) {
        ("linux", "x86_64") => Ok("kuroko-x86_64-unknown-linux-gnu.tar.gz".to_string()),
        _ => bail!(
            "No prebuilt kuroko binary for {arch}-{os}; build from source via `cargo install --git {REPO}`"
        ),
    }
}

/// Downloads a release asset archive from GitHub Releases.
pub async fn download(client: &reqwest::Client, tag: &str, asset: &str) -> Result<Vec<u8>> {
    let url = format!("{REPO}/releases/download/{tag}/{asset}");
    let bytes = client
        .get(&url)
        .send()
        .await
        .with_context(|| format!("Failed to download {url}"))?
        .error_for_status()
        .with_context(|| format!("Asset download returned error status for {url}"))?
        .bytes()
        .await
        .with_context(|| format!("Failed to read response body from {url}"))?;
    Ok(bytes.to_vec())
}

/// Fetches `<asset>.sha256` and verifies `archive` against it.
pub async fn verify(
    client: &reqwest::Client,
    tag: &str,
    asset: &str,
    archive: &[u8],
) -> Result<()> {
    let url = format!("{REPO}/releases/download/{tag}/{asset}.sha256");
    let manifest = client
        .get(&url)
        .send()
        .await
        .with_context(|| format!("Failed to download checksum {url}"))?
        .error_for_status()
        .with_context(|| format!("Checksum lookup returned error status for {url}"))?
        .text()
        .await
        .with_context(|| format!("Failed to read checksum body from {url}"))?;

    let expected = manifest
        .split_whitespace()
        .next()
        .map(str::to_ascii_lowercase)
        .context("Empty SHA-256 checksum manifest")?;

    check_checksum(asset, &expected, archive)
}

/// Pure SHA-256 checksum comparison, split out for offline testing.
pub fn check_checksum(artifact: &str, expected: &str, archive: &[u8]) -> Result<()> {
    let actual = hex_digest(&Sha256::digest(archive));
    if actual != expected {
        bail!("SHA-256 mismatch for {artifact}: expected {expected}, got {actual}");
    }
    Ok(())
}

fn hex_digest(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        let _ = write!(out, "{b:02x}");
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_asset_name_matches_supported_host() {
        if std::env::consts::OS == "linux" && std::env::consts::ARCH == "x86_64" {
            assert_eq!(
                asset_name().ok(),
                Some("kuroko-x86_64-unknown-linux-gnu.tar.gz".to_string())
            );
        }
    }

    #[test]
    fn test_check_checksum_accepts_matching_digest() {
        let empty_digest = "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855";
        assert!(check_checksum("empty.tar.gz", empty_digest, &[]).is_ok());
    }

    #[test]
    fn test_check_checksum_rejects_mismatch() {
        let res = check_checksum("bad.tar.gz", "deadbeef", b"payload");
        assert!(res.is_err());
    }
}
