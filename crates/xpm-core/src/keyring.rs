//! Arch keyring rotation into xpm's GnuPG home.
//!
//! Official Arch mirrors sign packages with the Arch master/packager keys
//! stored in `/etc/pacman.d/gnupg`. xpm verifies with its own keyring home
//! (`/etc/xpm/gnupg`) so Kavrion and Arch trust remain separate. This module
//! exports the public Arch certificates and imports them into xpm's home,
//! rotating them on `xpm sync`/transaction startup.

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::error::{XpmError, XpmResult};

/// Public keyring files copied when gpg cannot merge keyboxes.
const PUBLIC_KEYRING_FILES: &[&str] = &[
    "pubring.gpg",
    "pubring.kbx",
    "trustedkeys.gpg",
    "trustdb.gpg",
    "gpg.conf",
    "common.conf",
];

/// Outcome of an Arch keyring refresh.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum KeyringRefresh {
    /// The Arch keyring directory or its keyring files do not exist.
    SkippedNoSource,
    /// Source and destination are the same directory.
    SkippedSameDir,
    /// Public keys were exported from Arch's keyring and imported into xpm's.
    Imported { bytes: usize },
    /// gpg was unavailable; the public keyring files were copied because the
    /// destination did not have a keyring yet.
    Copied,
}

fn keyring_files(dir: &Path) -> Vec<PathBuf> {
    PUBLIC_KEYRING_FILES
        .iter()
        .map(|name| dir.join(name))
        .filter(|path| path.is_file())
        .collect()
}

fn same_directory(a: &Path, b: &Path) -> bool {
    match (fs::canonicalize(a), fs::canonicalize(b)) {
        (Ok(a), Ok(b)) => a == b,
        _ => a == b,
    }
}

/// Export the public keys from `arch_gpg_dir` and import them into
/// `xpm_gpg_dir`, keeping the source keyring read-only.
///
/// Returns a descriptive [`KeyringRefresh`] so callers can log whether a
/// refresh happened. Missing Arch sources are not an error (systems without
/// pacman simply skip rotation).
pub fn refresh_arch_keyring(arch_gpg_dir: &Path, xpm_gpg_dir: &Path) -> XpmResult<KeyringRefresh> {
    if !arch_gpg_dir.is_dir() || keyring_files(arch_gpg_dir).is_empty() {
        return Ok(KeyringRefresh::SkippedNoSource);
    }
    if same_directory(arch_gpg_dir, xpm_gpg_dir) {
        return Ok(KeyringRefresh::SkippedSameDir);
    }

    fs::create_dir_all(xpm_gpg_dir)?;

    if let Ok(bytes) = export_public_keys(arch_gpg_dir) {
        if !bytes.is_empty() && import_public_keys(xpm_gpg_dir, &bytes).is_ok() {
            return Ok(KeyringRefresh::Imported { bytes: bytes.len() });
        }
    }

    let destination_has_keyring = !keyring_files(xpm_gpg_dir).is_empty();
    if destination_has_keyring {
        return Err(XpmError::SignatureError(format!(
            "failed to rotate Arch keyring from {} into {}",
            arch_gpg_dir.display(),
            xpm_gpg_dir.display()
        )));
    }

    let mut copied = 0usize;
    for source in keyring_files(arch_gpg_dir) {
        let Some(name) = source.file_name() else {
            continue;
        };
        fs::copy(&source, xpm_gpg_dir.join(name))?;
        copied += 1;
    }
    if copied == 0 {
        return Ok(KeyringRefresh::SkippedNoSource);
    }
    Ok(KeyringRefresh::Copied)
}

fn export_public_keys(homedir: &Path) -> XpmResult<Vec<u8>> {
    let output = Command::new("gpg")
        .args(["--batch", "--no-tty", "--homedir"])
        .arg(homedir)
        .arg("--export")
        .output()
        .map_err(|err| XpmError::SignatureError(format!("failed to run gpg --export: {err}")))?;
    if !output.status.success() {
        return Err(XpmError::SignatureError(format!(
            "gpg --export from {} failed: {}",
            homedir.display(),
            String::from_utf8_lossy(&output.stderr).trim()
        )));
    }
    Ok(output.stdout)
}

fn import_public_keys(homedir: &Path, keys: &[u8]) -> XpmResult<()> {
    // Import from a temporary file instead of a stdin pipe: xpm restores the
    // default SIGPIPE handler, so a gpg child that exits early would kill the
    // package manager while writing to the closed pipe.
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_nanos())
        .unwrap_or(0);
    let temp = std::env::temp_dir().join(format!(
        "xpm-arch-keyring-{}-{stamp}.gpg",
        std::process::id()
    ));
    {
        use std::os::unix::fs::OpenOptionsExt;
        let mut file = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(&temp)?;
        file.write_all(keys)?;
        file.sync_all()?;
    }
    let output = Command::new("gpg")
        .args(["--batch", "--yes", "--no-tty", "--homedir"])
        .arg(homedir)
        .arg("--import")
        .arg(&temp)
        .stdin(Stdio::null())
        .output();
    let _ = fs::remove_file(&temp);
    let output =
        output.map_err(|err| XpmError::SignatureError(format!("failed to run gpg: {err}")))?;
    if !output.status.success() {
        return Err(XpmError::SignatureError(format!(
            "gpg --import into {} failed: {}",
            homedir.display(),
            String::from_utf8_lossy(&output.stderr).trim()
        )));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn missing_source_is_skipped() {
        let tmp = TempDir::new().expect("tmp");
        let outcome =
            refresh_arch_keyring(&tmp.path().join("missing"), &tmp.path().join("xpm-gnupg"))
                .expect("refresh");
        assert_eq!(outcome, KeyringRefresh::SkippedNoSource);
    }

    #[test]
    fn same_directory_is_skipped() {
        let tmp = TempDir::new().expect("tmp");
        fs::write(tmp.path().join("pubring.kbx"), b"dummy").expect("keyring");
        let outcome = refresh_arch_keyring(tmp.path(), tmp.path()).expect("refresh");
        assert_eq!(outcome, KeyringRefresh::SkippedSameDir);
    }

    #[test]
    fn copies_public_keyring_when_destination_is_empty() {
        let tmp = TempDir::new().expect("tmp");
        let arch = tmp.path().join("arch");
        let xpm = tmp.path().join("xpm");
        fs::create_dir_all(&arch).expect("arch dir");
        fs::write(arch.join("pubring.kbx"), b"not-a-real-keybox").expect("keyring");
        fs::write(arch.join("trustedkeys.gpg"), b"legacy").expect("legacy");

        let outcome = refresh_arch_keyring(&arch, &xpm).expect("refresh");
        assert!(matches!(
            outcome,
            KeyringRefresh::Copied | KeyringRefresh::Imported { .. }
        ));
        assert!(
            xpm.join("pubring.kbx").is_file() || xpm.join("pubring.gpg").is_file(),
            "destination must contain a public keyring"
        );
    }

    #[test]
    fn refuses_to_drop_a_failed_rotation_when_destination_exists() {
        let tmp = TempDir::new().expect("tmp");
        let arch = tmp.path().join("arch");
        let xpm = tmp.path().join("xpm");
        fs::create_dir_all(&arch).expect("arch dir");
        fs::create_dir_all(&xpm).expect("xpm dir");
        fs::write(arch.join("pubring.kbx"), b"not-a-real-keybox").expect("keyring");
        fs::write(xpm.join("pubring.kbx"), b"existing").expect("existing");

        // With an invalid keybox gpg fails; an existing destination must not
        // be silently replaced by a plain copy.
        let outcome = refresh_arch_keyring(&arch, &xpm);
        if matches!(outcome, Ok(KeyringRefresh::Imported { .. })) {
            return;
        }
        assert!(outcome.is_err(), "unexpected outcome: {outcome:?}");
    }
}
