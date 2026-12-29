# Configuration and Compatibility

Back to index: [CLI reference](../cli.md) · Español: [Configuración y compatibilidad](../../es/cli/configuration.md)

---

## Configuration

`/etc/xpm.conf` is TOML. The full example is
[`etc/xpm.conf.example`](../../../etc/xpm.conf.example).

| Option | Default | Description |
|--------|---------|-------------|
| `root_dir` | `/` | Installation root |
| `db_path` | `/var/lib/xpm/` | Local and sync databases |
| `cache_dir` | `/var/cache/xpm/pkg/` | Package cache |
| `log_file` | `/var/log/xpm.log` | Transaction log |
| `gpg_dir` | `/etc/xpm/gnupg/` | Keyring directory |
| `hold_pkg` | `[]` | Packages never upgraded |
| `ignore_pkg` | `[]` | Packages skipped during upgrades |
| `ignore_group` | `[]` | Groups skipped during upgrades |
| `architecture` | auto-detected | Target architecture |
| `sig_level` | `required` | Package signatures: `required` / `optional` / `never` |
| `database_sig_level` | falls back to `sig_level` (defaults to `required`) | Database signatures |
| `color` | `true` | Colored output |
| `parallel_downloads` | `10` | Concurrent downloads |
| `parallel_upgrade_extract` | `false` | Opt-in parallel extraction of safe upgrades |
| `check_space` | `true` | Check available disk space |
| `alpm_hooks` | `false` | Run pacman-style ALPM hooks (opt-in) |
| `shell_integration` | `false` | Create `~/.local/bin` shims for non-root roots |
| `scriptlet_mode` | `auto` | Scriptlets: `auto` / `skip` / `require` |

Each `[[repo]]` block accepts `name`, an ordered `server` list (`$repo` and
`$arch` are expanded), and optional `sig_level` / `database_sig_level`
overrides. The first repository that provides a package wins; mirror order
inside a repository is preference/failover order.

---

## Pacman Compatibility Matrix

xpm accepts the native command names and the short pacman-style aliases. The
matrix covers the main mappings; see `xpm --help` for the complete command
list.

| xpm command | Pacman equivalent | Notes |
|-------------|-------------------|-------|
| `xpm sync` / `xpm Sy` | `pacman -Sy` | Sync databases |
| `xpm install <pkg>` / `xpm S` | `pacman -S` | Install packages |
| `xpm install --needed` | `pacman -S --needed` | Skip up-to-date packages |
| `xpm install -w` | `pacman -Sw` | Download only |
| `xpm upgrade` / `xpm Su` | `pacman -Su` | Upgrade installed packages |
| `xpm upgrade -w` | `pacman -Suw` | Download upgrades only |
| `xpm remove` / `xpm R` | `pacman -R` | Remove packages |
| `xpm remove -s` | `pacman -Rs` | Remove unneeded dependencies |
| `xpm remove --cascade` | `pacman -Rc` | Remove dependent packages |
| `xpm remove -u` | `pacman -Ru` | Keep still-required targets |
| `xpm remove -n` | `pacman -Rn` | Purge configuration files |
| `xpm import-pacman` | `pacman -Q` migration | One-way local DB import |
| `xpm check` / `xpm Qk` | `pacman -Qk` | Verify installed files |
| `xpm check --full` | `pacman -Qkk` | Verify hashes, modes and links |
| `xpm check --repair` | — | Rebuild corrupted `files` manifests |
| `xpm mark` / `xpm D` | `pacman -D` | Change install reason |
| `xpm deptest` / `xpm T` | `pacman -T` | Test dependency specs |
| `xpm file-db` / `xpm -F` | `pacman -F` | Query sync file databases |
| `xpm list` / `xpm -Sl` | `pacman -Sl` | List sync packages |
| `xpm groups` / `xpm -Sg` | `pacman -Sg` | List package groups |
| `xpm clean` / `xpm -Sc` | `pacman -Sc` | Remove non-installed cached packages |
| `xpm clean --all` / `xpm -Scc` | `pacman -Scc` | Remove all cached packages |
| `xpm query` / `xpm Q` | `pacman -Q` | Query local database |
| `xpm query -e` | `pacman -Qe` | Explicit packages |
| `xpm query -d` | `pacman -Qd` | Dependency packages |
| `xpm query -u` | `pacman -Qu` | Upgradeable packages |
| `xpm query --owner PATH` | `pacman -Qo` | Find the owner of a path |
| `xpm query --foreign` | `pacman -Qm` | Foreign packages |
| `xpm query --native` | `pacman -Qn` | Native packages |
| `xpm query --file PATH` | `pacman -Qp` | Query a package file |
| `xpm query --changelog` | `pacman -Qc` | Installed changelog |
| `xpm query --unrequired` | `pacman -Qt` | Unrequired packages |
| `xpm query --orphans` | `pacman -Qdt` | Orphan packages |
| `xpm search` / `xpm Ss` | `pacman -Ss` | Search sync databases |
| `xpm info` / `xpm Si` | `pacman -Si` | Package information |
| `xpm files` / `xpm Ql` | `pacman -Ql` | List package files |

xpm-only commands with no direct pacman equivalent: `build`, `bootstrap`,
`history`, `rollback`, `diff` and `usage`. `xpm build`/`bootstrap` are
source-build and root-bootstrap entry points; `repo` manages xpm repositories.

Configuration-file handling follows pacman: `.PKGINFO` `backup` entries get
`.pacnew` on install/upgrade and `.pacsave` on removal (`--nosave` disables the
latter).

---

## Progress Bars

Progress is rendered per phase, never as one combined
`download | verify | extract` line:

| Phase | Fill | Example |
|------|------|---------|
| Downloads (per package and aggregate) | `x` | `[xxxxxxxxxx----------]` |
| Verification | `/` | `Verifying signatures [//////////----------]` |
| Install/upgrade | `/` | `Installing packages [//////////----------]` |
| Removal | `/` | `Removing packages [//////////----------]` |
| xpm-aur sync/resolve | `x` | `[xxxxxxxxxx----------]` |
| xpm-aur checkout/build/install | `/` | `[//////////----------]` |

`--noprogressbar` (pacman-compatible) and `XPM_NO_PROGRESS=1` disable
rendering.

## Environment Variables

| Variable | Description |
|----------|-------------|
| `XPM_KAVRION` | `1` forces Kavrion mode, `0` disables it; unset uses root/profile detection |
| `XPM_KERNEL_POLICY` | Explicit policy file; defining it enables Kavrion mode |
| `XPM_KERNEL_POLICY_DIR` | Overlay directory for the active policy (default `<root>/etc/kavrion/kernel-policy.d`) |
| `XPM_KAVRION_PROFILE` | Active profile override; defining it enables Kavrion mode |
| `XPM_HOOKS_DIR` | Override the transaction-hook root (default `/usr/lib/xpm/hooks`) |
| `XPM_ALPM_HOOKS_DIRS` | Colon-separated ALPM `.hook` directories (default `/usr/share/libalpm/hooks:/etc/pacman.d/hooks`) |
| `XPM_PACMAN_SHIM` | Set to `0` to disable the temporary pacman query shim used by ALPM hooks |
| `XPM_ALPM_HOOKS_NO_CHROOT` | Set to `1` to run ALPM hooks without chrooting into `--root` |
| `XPM_EXTRACT_WORKERS` | Override the extraction worker cap (default: `min(available CPUs, 8)`) |
| `XPM_BUILD_JOBS` | Positive integer override for clean-chroot build jobs (`xpm build --chroot`); otherwise `1` below 10 GiB RAM, `min(CPUs, 4)` below 16 GiB, `min(CPUs, 8)` otherwise |
| `XPM_NO_PROGRESS` | Disable progress rendering (`1`) |
| `X_GEN_STATE` | Generations state directory (default `<root>/var/lib/x`) used by `history`/`diff` |
| `RUST_LOG` | Set logging verbosity (e.g., `debug`, `trace`) |
| `http_proxy` / `https_proxy` / `no_proxy` | Proxy configuration honored by the HTTP client |

`XPM_CONFIG`, `XPM_CACHE_DIR` and `NO_COLOR` are not currently read by xpm;
use `--config`, `--cachedir` and `--no-color` instead.

---

## Exit Codes

| Code | Description |
|------|-------------|
| `0` | Success |
| `1` | Runtime failure (not found, resolver/conflict, signature, transaction, check failure, etc.) |
| `2` | Invalid arguments or CLI usage (clap) |

xpm currently emits `0`, `1` and `2`; treat any other code as a failure.

---

## See Also

- [Documentation index](../README.md)
- [Usage guide (English)](../usage.md) / [Guía de uso (Español)](../../es/usage.md)
- [Architecture (English)](../architecture.md) / [Arquitectura (Español)](../../es/architecture.md)
- [Configuration Reference](../../../etc/xpm.conf.example)
- [Fetch Targets](../fetch-targets.md)
- [ROADMAP](../../../ROADMAP.md)
