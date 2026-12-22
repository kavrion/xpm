//! Filesystem lock preventing concurrent xpm operations.
//!
//! The lock uses `flock(2)` on a persistent `transaction.lock` file. Existence
//! of the file is not the lock state, so a root-owned lock never blocks a
//! normal user with a stale "Permission denied" on open: xpm opens the file
//! read-only for locking when it cannot open it read-write, and root-owned
//! locks created by older versions are relaxed to mode 0644.

use super::*;

/// A filesystem-based lock to prevent concurrent xpm operations.
pub struct FileLock {
    path: PathBuf,
    guard: Option<File>,
}

impl Drop for FileLock {
    fn drop(&mut self) {
        self.release();
    }
}

impl FileLock {
    /// Acquire an exclusive lock at the given path.
    ///
    /// Non-blocking: a second process gets a clear transaction error instead
    /// of hanging forever. `flock` locks are released automatically when the
    /// descriptor is closed or the process dies.
    pub fn acquire(path: &Path) -> XpmResult<Self> {
        use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
        use std::os::unix::io::AsRawFd;

        fs::create_dir_all(path.parent().unwrap_or_else(|| Path::new("/")))?;

        let file = match OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .mode(0o644)
            .open(path)
        {
            Ok(file) => file,
            Err(err)
                if matches!(
                    err.kind(),
                    std::io::ErrorKind::PermissionDenied | std::io::ErrorKind::ReadOnlyFilesystem
                ) =>
            {
                // Root-owned lock files are readable by everyone. flock(2)
                // supports an exclusive lock on a read-only descriptor.
                File::open(path).map_err(|read_err| {
                    XpmError::Transaction(format!(
                        "failed to acquire lock {}: {read_err}",
                        path.display()
                    ))
                })?
            }
            Err(err) => {
                return Err(XpmError::Transaction(format!(
                    "failed to acquire lock {}: {err}",
                    path.display()
                )));
            }
        };

        // Root can repair tight permissions left by older xpm versions so
        // unprivileged helpers can lock the same file.
        if unsafe { libc::geteuid() } == 0 {
            if let Ok(metadata) = fs::metadata(path) {
                if metadata.permissions().mode() & 0o044 != 0o044 {
                    let _ = fs::set_permissions(path, fs::Permissions::from_mode(0o644));
                }
            }
        }

        let result = unsafe { libc::flock(file.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) };
        if result != 0 {
            let err = std::io::Error::last_os_error();
            if err.kind() == std::io::ErrorKind::WouldBlock {
                return Err(XpmError::Transaction(format!(
                    "unable to lock database: {} is already locked by another package manager",
                    path.display()
                )));
            }
            return Err(XpmError::Transaction(format!(
                "failed to acquire lock {}: {err}",
                path.display()
            )));
        }

        Ok(FileLock {
            path: path.to_path_buf(),
            guard: Some(file),
        })
    }

    /// Release the lock by dropping the file handle.
    pub fn release(&mut self) {
        if let Some(file) = self.guard.take() {
            use std::os::unix::io::AsRawFd;
            let _ = unsafe { libc::flock(file.as_raw_fd(), libc::LOCK_UN) };
        }
        // The lock file is deliberately kept: removing it would allow a
        // second process to create a different inode and bypass the lock.
        let _ = &self.path;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::PermissionsExt;
    use tempfile::TempDir;

    #[test]
    fn creates_world_readable_lock_file() {
        let tmp = TempDir::new().expect("tmp");
        let path = tmp.path().join("transaction.lock");
        let lock = FileLock::acquire(&path).expect("lock");
        let mode = fs::metadata(&path).expect("meta").permissions().mode() & 0o777;
        assert_eq!(mode, 0o644, "lock must be readable by normal users");
        drop(lock);
        assert!(path.exists(), "lock file stays to avoid inode races");
    }

    #[test]
    fn read_only_root_owned_lock_still_locks_exclusively() {
        let tmp = TempDir::new().expect("tmp");
        let path = tmp.path().join("transaction.lock");
        fs::write(&path, b"").expect("lock file");
        fs::set_permissions(&path, fs::Permissions::from_mode(0o444)).expect("chmod");

        let lock = FileLock::acquire(&path).expect("read-only fallback must lock");
        assert!(
            FileLock::acquire(&path).is_err(),
            "second holder must be rejected even through the read-only descriptor"
        );
        drop(lock);
        FileLock::acquire(&path).expect("lock must be released on drop");
    }
}
