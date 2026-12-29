# Workflow, Compatibility and References

Back to index: [Usage](../usage.md) · Español: [Flujo, compatibilidad y referencias](../../es/usage/workflow-compatibility.md)

---

## Progress bars

Progress is split by phase: downloads use `x`, while verification, install,
upgrade and removal use `/`. The combined
`:: [bar] download | verify | extract` line is gone.

## Pacman-style aliases

| Alias | Maps to | Pacman equivalent |
|-------|---------|-------------------|
| `Sy` | `sync` | `pacman -Sy` |
| `S` | `install` | `pacman -S` |
| `R` | `remove` | `pacman -R` |
| `Su` | `upgrade` | `pacman -Su` |
| `Q` | `query` | `pacman -Q` |
| `Ss` | `search` | `pacman -Ss` |
| `Si` | `info` | `pacman -Si` |
| `Ql` | `files` | `pacman -Ql` |
| `Qk` | `check` | `pacman -Qk` |
| `D` | `mark` | `pacman -D` |
| `T` | `deptest` | `pacman -T` |
| `-F` | `file-db` | `pacman -F` |
| `-Sl` | `list` | `pacman -Sl` |
| `-Sg` | `groups` | `pacman -Sg` |
| `-Sc` / `-Scc` | `clean` / `clean --all` | `pacman -Sc` / `-Scc` |

Bare aliases (`Sy`, `S`, `R`, ...) are subcommands; entries with a leading dash (`-F`, `-Sl`, `-Sc`) are pacman-style flags handled by the compatibility layer.

## Typical workflow

```bash
xpm sync                       # refresh package databases
xpm install <package>          # install a package
xpm upgrade                    # upgrade installed packages (syncs first)
xpm query                      # list installed packages
xpm remove <package>           # remove a package
```

Non-interactive use (for scripts) needs `--no-confirm`. For isolated/rootless experiments use
`--config`, `--root`, `--dbpath`, and `--cachedir` to point at temporary directories; when the
installation root is not `/`, xpm enables shell integration and creates command shims in
`~/.local/bin` (with PATH export lines in `~/.bashrc` and `~/.zshrc`).

## Environment variables and exit codes

`RUST_LOG` is honoured through `tracing-subscriber`'s `EnvFilter` to control log verbosity.
`docs/en/cli.md` additionally documents `XPM_HOOKS_DIR`, `XPM_ALPM_HOOKS_DIRS`,
`XPM_PACMAN_SHIM`, `XPM_ALPM_HOOKS_NO_CHROOT`, `XPM_EXTRACT_WORKERS`,
`XPM_BUILD_JOBS` (clean-chroot build jobs override), `XPM_NO_PROGRESS` and
`X_GEN_STATE`. Regular-file extraction uses a 1 MiB `BufWriter` per file to keep payloads contiguous and reduce small writes on filesystems such as ext4-ro; the X installer combines it with `XPM_EXTRACT_WORKERS=1` and `parallel_downloads = 32`. `XPM_CONFIG`, `XPM_CACHE_DIR` and `NO_COLOR` are not read by xpm; use
`--config`, `--cachedir` and `--no-color`.

Current exit codes: `0` success, `1` runtime failure (not found, resolver/conflict, signature,
transaction, check, etc.) and `2` CLI usage error (clap). Treat any other code as a failure.

## References

- Documentation index: [`README.md`](../README.md)
- Canonical CLI reference: [`cli.md`](../cli.md)
- Fetch targets and mirror layout: [`fetch-targets.md`](../fetch-targets.md)
- Install/upgrade quick guide: [`install-and-upgrade.md`](../install-and-upgrade.md)
- Example configuration: [`etc/xpm.conf.example`](../../../etc/xpm.conf.example)
- Command definition: [`crates/xpm/src/cli/`](../../../crates/xpm/src/cli),
  dispatch: [`crates/xpm/src/commands/mod.rs`](../../../crates/xpm/src/commands/mod.rs)
