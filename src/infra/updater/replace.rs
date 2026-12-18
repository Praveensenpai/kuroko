use anyhow::{bail, Context, Result};
use std::fs;
use std::io::{self, Cursor, Read};
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

/// Extracts the `kuroko` binary from a gzipped tar archive.
pub fn extract_binary(asset: &str, archive: &[u8]) -> Result<Vec<u8>> {
    let gz = flate2::read::GzDecoder::new(Cursor::new(archive));
    let mut tar = tar::Archive::new(gz);
    let entries = tar
        .entries()
        .with_context(|| format!("Failed to read archive entries from {asset}"))?;

    for entry in entries {
        let mut entry = entry.with_context(|| format!("Corrupt tar entry in {asset}"))?;
        let path = entry
            .path()
            .with_context(|| format!("Invalid path in {asset}"))?;
        if path.file_name().and_then(|n| n.to_str()) == Some("kuroko") {
            let mut buf = Vec::new();
            entry
                .read_to_end(&mut buf)
                .with_context(|| format!("Failed to extract kuroko binary from {asset}"))?;
            return Ok(buf);
        }
    }

    bail!("Archive {asset} does not contain a 'kuroko' binary")
}

/// Replaces `target` with `bytes`, atomically when the filesystem allows.
pub fn replace_binary(target: &Path, bytes: &[u8]) -> io::Result<()> {
    let parent = target.parent().ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::NotFound,
            "executable has no parent directory",
        )
    })?;

    let staged = parent.join(format!(".kuroko.new.{}", std::process::id()));
    write_executable(&staged, bytes)?;

    if fs::rename(&staged, target).is_err() {
        let backup = parent.join(format!(".kuroko.old.{}", std::process::id()));
        let _ = fs::rename(target, &backup);
        if let Err(err) = fs::rename(&staged, target) {
            let _ = fs::rename(&backup, target);
            let _ = fs::remove_file(&staged);
            return Err(err);
        }
        let _ = fs::remove_file(&backup);
    }

    Ok(())
}

fn write_executable(path: &Path, bytes: &[u8]) -> io::Result<()> {
    fs::write(path, bytes)?;
    fs::set_permissions(path, fs::Permissions::from_mode(0o755))?;
    Ok(())
}

/// Updates any secondary `kuroko` binaries in `~/.local/bin` or `~/.cargo/bin`.
pub fn sync_secondaries(primary: &Path) {
    let Some(home) = std::env::var_os("HOME").map(PathBuf::from) else {
        return;
    };
    let candidates = [
        home.join(".local/bin/kuroko"),
        home.join(".cargo/bin/kuroko"),
    ];
    let primary_canon = fs::canonicalize(primary).ok();

    for candidate in candidates {
        if candidate == primary || !candidate.is_file() {
            continue;
        }
        if primary_canon.is_some() && fs::canonicalize(&candidate).ok() == primary_canon {
            continue;
        }
        let writable = candidate
            .metadata()
            .is_ok_and(|m| m.permissions().mode() & 0o200 != 0);
        if writable {
            let _ = fs::copy(primary, &candidate);
            let _ = fs::set_permissions(&candidate, fs::Permissions::from_mode(0o755));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn gzipped_tar(entries: &[(&str, &[u8])]) -> Result<Vec<u8>> {
        let mut tar_bytes = Vec::new();
        {
            let mut builder = tar::Builder::new(&mut tar_bytes);
            for (name, body) in entries {
                let mut header = tar::Header::new_gnu();
                header.set_size(body.len() as u64);
                header.set_mode(0o755);
                header.set_cksum();
                builder.append_data(&mut header, name, *body)?;
            }
            builder.finish()?;
        }

        let mut gz = Vec::new();
        {
            let mut encoder = flate2::write::GzEncoder::new(&mut gz, flate2::Compression::fast());
            io::Write::write_all(&mut encoder, &tar_bytes)?;
            encoder.finish()?;
        }
        Ok(gz)
    }

    #[test]
    fn test_extract_binary_finds_kuroko() -> Result<()> {
        let archive = gzipped_tar(&[("kuroko", b"#!/bin/sh\necho hi\n")])?;
        let binary = extract_binary("test.tar.gz", &archive)?;
        assert_eq!(binary, b"#!/bin/sh\necho hi\n");
        Ok(())
    }

    #[test]
    fn test_extract_binary_rejects_missing_member() -> Result<()> {
        let archive = gzipped_tar(&[("README.md", b"no binary here")])?;
        let res = extract_binary("test.tar.gz", &archive);
        assert!(res.is_err());
        Ok(())
    }

    #[test]
    fn test_replace_binary_round_trip() -> Result<()> {
        let dir = std::env::temp_dir().join(format!("kuroko-replace-{}", std::process::id()));
        fs::create_dir_all(&dir)?;
        let target = dir.join("kuroko");
        fs::write(&target, b"old")?;

        replace_binary(&target, b"new-binary")?;

        let after = fs::read(&target)?;
        assert_eq!(after, b"new-binary");

        let mode = fs::metadata(&target)?.permissions().mode();
        assert_eq!(mode & 0o777, 0o755);

        let _ = fs::remove_dir_all(&dir);
        Ok(())
    }
}
