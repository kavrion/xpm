//! Configuration data types and defaults.

use super::*;

/// Signature verification level for packages and databases.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum SigLevel {
    /// Signature verification is mandatory.
    #[default]
    Required,
    /// Signature is checked if present, but not required.
    Optional,
    /// Signature verification is disabled.
    Never,
}

/// Repository configuration.
#[derive(Debug, Clone, Deserialize)]
pub struct Repository {
    /// Repository name (e.g. "core", "extra", "community").
    pub name: String,
    /// Mirror URLs for this repository.
    #[serde(default)]
    pub server: Vec<String>,
    /// Package signature verification level override for this repo.
    pub sig_level: Option<SigLevel>,
    /// Database signature verification level override for this repo.
    pub database_sig_level: Option<SigLevel>,
}

/// General options for the package manager.
#[derive(Debug, Clone, Deserialize)]
#[serde(default)]
pub struct GeneralOptions {
    /// Root directory for package installation.
    pub root_dir: PathBuf,
    /// Database directory path.
    pub db_path: PathBuf,
    /// Package cache directory.
    pub cache_dir: PathBuf,
    /// Log file location.
    pub log_file: PathBuf,
    /// GPG keyring directory.
    pub gpg_dir: PathBuf,
    /// Packages that should never be upgraded.
    pub hold_pkg: Vec<String>,
    /// Packages to ignore during upgrades.
    pub ignore_pkg: Vec<String>,
    /// Groups of packages to ignore during upgrades.
    pub ignore_group: Vec<String>,
    /// System architecture.
    pub architecture: Option<String>,
    /// Default package signature verification level.
    pub sig_level: SigLevel,
    /// Default database signature verification level (falls back to `sig_level`).
    pub database_sig_level: Option<SigLevel>,
    /// Use color in output.
    pub color: bool,
    /// Perform operations in parallel (number of threads).
    pub parallel_downloads: u32,
    /// Extract safe upgrades in parallel (opt-in; no scriptlets or backups).
    pub parallel_upgrade_extract: bool,
    /// Check available disk space before installing.
    pub check_space: bool,
    /// Execute pacman-style ALPM hooks around transactions.
    ///
    /// Disable this when a package ships a hook that shells out to pacman
    /// (for example mkinitcpio's `pacman -Qoq` hook) and the transaction must
    /// stay fully native.
    pub alpm_hooks: bool,
    /// Create `~/.local/bin` shims and edit shell rc files for non-root roots.
    /// Disabled by default; requiring it is opt-in for development roots.
    pub shell_integration: bool,
    /// Whether package `.INSTALL` scriptlets run (auto/skip/require).
    pub scriptlet_mode: ScriptletMode,
    /// Optional allowlist of package name globs whose `.INSTALL` scriptlets
    /// may run in `auto` mode. Empty means all packages are allowed.
    pub scriptlet_allowlist: Vec<String>,
    /// Automatically configure the official Arch repositories (`core`, `extra`
    /// and `multilib`) using [`Self::arch_mirrors`].
    pub arch_repositories: bool,
    /// Arch mirror templates used for `arch_repositories`.
    pub arch_mirrors: Vec<String>,
    /// Single Arch mirror template (compatibility alias, prepended to
    /// [`Self::arch_mirrors`]).
    pub arch_mirror: Option<String>,
    /// GnuPG home of the Arch keyring imported into xpm's keyring.
    pub arch_keyring_dir: PathBuf,
}

impl GeneralOptions {
    /// Keyring directory actually used for signature verification.
    ///
    /// Resolution order: the configured `gpg_dir` when it exists, then the
    /// native xpm keyring, and finally the configured value (which produces
    /// the most useful error message when nothing exists yet). Pacman's
    /// keyring is only used when it is configured explicitly.
    pub fn effective_gpg_dir(&self) -> PathBuf {
        for candidate in [self.gpg_dir.as_path(), Path::new(DEFAULT_GPG_DIR)] {
            if candidate.is_dir() {
                return candidate.to_path_buf();
            }
        }
        self.gpg_dir.clone()
    }

    /// Path of the keyring file inside [`Self::effective_gpg_dir`].
    ///
    /// Prefer a legacy `trustedkeys.gpg` file or GnuPG's `pubring.gpg` inside
    /// the effective keyring directory.
    pub fn keyring_path(&self) -> PathBuf {
        keyring_file_in(&self.effective_gpg_dir())
    }

    /// All trust stores used for signature verification: the xpm keyring
    /// first, then the Arch keyring when it is configured and exists.
    ///
    /// Trying both keeps official Arch mirrors verifiable with the Arch
    /// keyring while the Kavrion repository stays anchored to xpm's own
    /// keyring home.
    pub fn keyring_paths(&self) -> Vec<PathBuf> {
        let primary = self.keyring_path();
        let mut paths = vec![primary.clone()];
        if let Some(arch) = self.arch_keyring_file() {
            let same_dir = arch
                .parent()
                .zip(primary.parent())
                .is_some_and(|(a, b)| a == b);
            if !same_dir && !paths.contains(&arch) {
                paths.push(arch);
            }
        }
        paths
    }

    /// Keyring file used by official Arch repositories, if present.
    pub fn arch_keyring_file(&self) -> Option<PathBuf> {
        let dir = &self.arch_keyring_dir;
        if !dir.is_dir() {
            return None;
        }
        for candidate in ["pubring.kbx", "pubring.gpg", "trustedkeys.gpg"] {
            let path = dir.join(candidate);
            if path.is_file() {
                return Some(path);
            }
        }
        None
    }

    /// Arch mirror templates for [`XpmConfig::apply_arch_repositories`].
    pub fn effective_arch_mirrors(&self) -> Vec<String> {
        let mut mirrors = Vec::new();
        if let Some(single) = self.arch_mirror.as_deref() {
            let single = single.trim();
            if !single.is_empty() {
                mirrors.push(single.to_string());
            }
        }
        for mirror in &self.arch_mirrors {
            let mirror = mirror.trim();
            if !mirror.is_empty() && !mirrors.contains(&mirror.to_string()) {
                mirrors.push(mirror.to_string());
            }
        }
        if mirrors.is_empty() {
            mirrors = DEFAULT_ARCH_MIRRORS
                .iter()
                .map(|mirror| (*mirror).to_string())
                .collect();
        }
        mirrors
    }
}

fn keyring_file_in(dir: &Path) -> PathBuf {
    for candidate in ["trustedkeys.gpg", "pubring.gpg", "pubring.kbx"] {
        let path = dir.join(candidate);
        if path.is_file() {
            return path;
        }
    }
    dir.join("trustedkeys.gpg")
}

impl Default for GeneralOptions {
    fn default() -> Self {
        Self {
            root_dir: PathBuf::from(DEFAULT_ROOT_DIR),
            db_path: PathBuf::from(DEFAULT_DB_PATH),
            cache_dir: PathBuf::from(DEFAULT_CACHE_DIR),
            log_file: PathBuf::from(DEFAULT_LOG_FILE),
            gpg_dir: PathBuf::from(DEFAULT_GPG_DIR),
            hold_pkg: Vec::new(),
            ignore_pkg: Vec::new(),
            ignore_group: Vec::new(),
            architecture: None,
            sig_level: SigLevel::Required,
            database_sig_level: None,
            color: true,
            parallel_downloads: 10,
            parallel_upgrade_extract: false,
            check_space: true,
            alpm_hooks: false,
            shell_integration: false,
            scriptlet_mode: ScriptletMode::Auto,
            scriptlet_allowlist: Vec::new(),
            arch_repositories: false,
            arch_mirrors: Vec::new(),
            arch_mirror: None,
            arch_keyring_dir: PathBuf::from(PACMAN_GPG_DIR),
        }
    }
}

/// Top-level xpm configuration.
#[derive(Debug, Clone, Deserialize)]
#[serde(default)]
pub struct XpmConfig {
    /// General package manager options.
    pub options: GeneralOptions,
    /// Configured repositories.
    #[serde(rename = "repo")]
    pub repositories: Vec<Repository>,
}

impl Default for XpmConfig {
    fn default() -> Self {
        Self {
            options: GeneralOptions::default(),
            repositories: vec![Repository {
                name: "x".to_string(),
                server: vec!["https://equislinux.github.io/x-repo/x/$arch".into()],
                sig_level: Some(SigLevel::Required),
                database_sig_level: Some(SigLevel::Required),
            }],
        }
    }
}
