# Package Operations

Back to index: [CLI reference](../cli.md) · Español: [Operaciones](../../es/cli/operations.md)

---

## Global Flags

These flags can be used with any subcommand.

| Flag | Short | Value | Description |
|------|-------|-------|-------------|
| `--config` | `-c` | `PATH` | Path to configuration file (default: `/etc/xpm.conf`) |
| `--verbose` | `-v` | — | Increase verbosity (`-v`, `-vv`, `-vvv`) |
| `--no-confirm` | — | — | Suppress confirmation prompts (alias: `--noconfirm`) |
| `--root` | `-r` | `PATH` | Alternative installation root directory |
| `--sysroot` | — | `PATH` | Operate on a mounted guest system (root, database and cache paths) |
| `--dbpath` | `-b` | `PATH` | Alternative database directory |
| `--cachedir` | — | `PATH` | Alternative cache directory |
| `--no-color` | — | — | Disable colored output |
| `--no-alpm-hooks` | — | — | Skip pacman-style ALPM `.hook` execution for this transaction |
| `--shell-integration` | — | — | Enable `~/.local/bin` shims and rc edits for non-root installs |
| `--no-shell-integration` | — | — | Disable shell integration (default; compatibility flag) |
| `--scriptlets` | — | `MODE` | Scriptlet policy: `auto`, `skip` or `require` |
| `--noscriptlet` | — | — | Alias for `--scriptlets skip` |
| `--noprogressbar` | — | — | Disable progress rendering (hidden compatibility flag) |
| `--no-pacman-mirror` | — | — | Hidden deprecated no-op |
| `--version` | `-V` | — | Print the xpm version |
| `--help` | `-h` | — | Print help |

---

## Commands

### `sync` — Synchronize Package Databases

Refresh package databases from configured repositories. `.db` is mandatory and
`.files` is best effort.

```bash
xpm sync [OPTIONS]
xpm Sy [OPTIONS]          # pacman-style alias
```

| Flag | Short | Description |
|------|-------|-------------|
| `--force` | `-f` | Bypass ETag/If-Modified-Since validators and download both databases |

Sync behavior:

- `.db` and `.files` are downloaded in parallel from the same mirror.
- HTTP sync sends `If-None-Match`/`If-Modified-Since`. A `304` is only accepted
  after the local file matches the SHA-256 recorded when it was verified.
- Validators are tied to the mirror that produced them; changing mirrors forces
  a full download.
- A changed `.db` marks `.files` as stale. `upgrade` skips `.files` in its
  internal sync; `xpm file-db` refreshes it automatically when stale.
- `.files` failures keep the previous file list and do not fail the sync.

**Examples:**

```bash
xpm sync                  # Sync all databases
xpm sync --force          # Force full refresh
xpm Sy -f                 # Same as above, pacman-style
```

---

### `install` — Install Packages

Install one or more packages from sync databases. Dependencies are resolved with the SAT
solver. Arguments that point to an existing `.xp` or `.pkg.tar.*` archive (including
`.pkg.tar.zst`) are installed straight from disk (`origin=local`) and may be mixed with
repository package names (`name`, `name=version` or `name>=version`).

```bash
xpm install <PACKAGES>... [OPTIONS]
xpm S <PACKAGES>... [OPTIONS]    # pacman-style alias
```

| Flag | Short | Description |
|------|-------|-------------|
| `--download-only` | `-w` | Download packages without installing |
| `--as-deps` | — | Mark packages as dependencies |
| `--as-explicit` | — | Mark packages as explicitly installed |
| `--needed` | — | Skip packages already installed at the same version |
| `--no-optional` | — | Compatibility flag; optional dependencies are not installed automatically |
| `--print` | `-p` | Print the resolved plan without downloading or installing |
| `--overwrite` | — | Allow conflicting files matching PATTERN (repeatable, `!` negates) |
| `--ignoregroup` | — | Accepted for pacman compatibility; only `xpm upgrade` applies it |
| `--assume-installed` | — | Assume `PKG=VER` is installed during dependency resolution |
| `--force` | — | Override kernel policy `block` rules for this install (never `deny`) |

**Examples:**

```bash
xpm install firefox               # Install single package
xpm install vim neovim tmux       # Install multiple packages
xpm S -w linux linux-headers      # Download only
xpm install --as-deps libfoo      # Install as dependency
```

---

### `remove` — Remove Packages

Remove installed packages from the system.

```bash
xpm remove <PACKAGES>... [OPTIONS]
xpm R <PACKAGES>... [OPTIONS]    # pacman-style alias
```

| Flag | Short | Description |
|------|-------|-------------|
| `--recursive` | `-s` | Remove unneeded dependencies; repeat (`-ss`) to include explicit ones |
| `--nodeps` | `-d` | Ignore dependency versions (`-d`) or all dependency checks (`-dd`) |
| `--cascade` | — | Remove packages that depend on the targets (`-Rc`) |
| `--unneeded` | `-u` | Keep targets still required by another package (`-Ru`) |
| `--nosave` | `-n` | Remove configuration files (purge) |
| `--force` | — | Remove protected packages and override kernel policy `protect` rules (never `deny`) |

**Examples:**

```bash
xpm remove firefox                # Remove single package
xpm R -s vim                      # Remove with unused deps
xpm remove -n --recursive pkg     # Purge with deps
```

---

### `upgrade` — System Upgrade

Upgrade all installed packages to their latest versions.

```bash
xpm upgrade [OPTIONS]
xpm Su [OPTIONS]          # pacman-style alias
```

| Flag | Short | Description |
|------|-------|-------------|
| `--force` | — | Force reinstall of up-to-date packages and override kernel policy `block` rules |
| `--ignore` | — | Skip specific packages (repeatable) |
| `--print` | `-p` | Print the upgrade plan without downloading or installing |
| `--download-only` | `-w` | Download packages without committing the upgrade |
| `--overwrite` | — | Allow conflicting files matching PATTERN (repeatable, `!` negates) |
| `--ignoregroup` | — | Ignore upgrades for packages in GROUP (repeatable) |
| `--assume-installed` | — | Assume `PKG=VER` is installed during dependency resolution |

**Examples:**

```bash
xpm upgrade                       # Full system upgrade
xpm Su --ignore linux             # Upgrade, skip linux
xpm upgrade --ignore pkg1 --ignore pkg2
```

---

### `import-pacman` — Adopt pacman's Local Database

Import installed packages from pacman's local database into the xpm local
database. Pacman's database is not modified.

```bash
xpm import-pacman [--from /var/lib/pacman/local] [--force]
```

| Flag | Description |
|------|-------------|
| `--from PATH` | pacman local database directory (default `/var/lib/pacman/local`) |
| `--force` | Overwrite entries that already exist |

xpm never writes pacman's local database during normal operations. The
`import-pacman` command is a one-way migration; ALPM hooks that query
`pacman -Q...` run with a temporary query shim backed by xpm's database.

---

### `check` — Verify or Repair Installed Files

Verify installed files against the local database, or rebuild a corrupted
`files` manifest from the package's stored `.MTREE`. Repairing manifests does
not touch installed files.

```bash
xpm check [--full] [PACKAGE...]
xpm check --repair [PACKAGE...]
xpm Qk [--full] [PACKAGE...]
```

| Flag | Description |
|------|-------------|
| `--full` | Also verify `.MTREE` hashes, modes and symlink targets |
| `--repair` | Rewrite `files` manifests from `.MTREE` (cannot be combined with `--full`) |

---

### `history` — Transaction Journal

Show the recorded transactions, newest first. Every `install`, `remove`,
`upgrade` and `rollback` writes a JSON entry under
`<db_path>/journal/<epoch>-<pid>.json` before touching the filesystem and
finalizes it as `ok`/`failed` after the commit. Each package entry records
`repo`/`sha256`/`source` provenance, and finished transactions link the
generation that was current when they ended (`generation`, shown as
`gen:NNNN` in the summary; read from `<state>/current`, `X_GEN_STATE`
override). `pre-transaction.d`/`post-transaction.d` hooks (default
`/usr/lib/xpm/hooks`, override with `XPM_HOOKS_DIR`) run around it with
`XPM_ROOT_DIR`, `XPM_ACTION`, `XPM_JOURNAL`, `XPM_PKG_NAMES` and
`XPM_PKG_VERSIONS`; the pacman-style ALPM hooks under
`/usr/share/libalpm/hooks` and `/etc/pacman.d/hooks` run as well. See
[`generations.md`](../generations.md).

```bash
xpm history [OPTIONS]
```

| Flag | Description |
|------|-------------|
| `--json` | Emit one JSON object per transaction (machine consumption) |

**Examples:**

```bash
xpm history                # Human summary (ISO-8601 timestamps)
xpm history --json         # One JSON line per transaction
```

Transactions left in `running` state (for example after a crash) stay in the
journal as evidence. The next `install`/`upgrade`/`remove`/`rollback` reconciles
them before doing anything else: package metadata is rebuilt from the cached
package file and the journal is finalized as `recovered` (or `failed` when the
package is no longer cached). `rollback` still handles the package-level revert
and the generation layer (`x gen rollback`) the whole-system one.

---

### `rollback` — Undo the Last Transaction

Compute the inverse of the newest successful transaction and replay it using
the local package cache: installs are undone with removals; removals and
upgrades with reinstalls of the recorded old versions
(`<cache_dir>/name-version-*.{xp,pkg.tar.zst}`). If any package file is no
longer cached the plan aborts **before** changing anything and points to
`xpm install name=version`. Package-level only: whole-system recovery remains
`x gen rollback`.

```bash
xpm rollback [OPTIONS]
```

| Flag | Description |
|------|-------------|
| `--last` | Undo the newest successful transaction (default) |
| `--journal <ID>` | Undo a specific journal id (see `xpm history`) |
| `--dry-run` | Print the inverse plan without changing anything |

**Examples:**

```bash
xpm rollback --dry-run            # Show what would be undone
xpm rollback --last               # Undo the last transaction
xpm rollback --journal 1727900000-1234
```

---

### `diff` — Compare Against a Generation

Compare the live local database against the `packages.tsv` capture of a
generation (`<state>/generations/<id>/packages.tsv`) and report added,
removed and changed packages. Use `current` for the default generation read
from `<state>/current`. The state directory is `<root>/var/lib/x` unless
`X_GEN_STATE` overrides it; unreadable root-only state produces a clear error.

```bash
xpm diff <GENERATION> [OPTIONS]
```

| Flag | Description |
|------|-------------|
| `--json` | Emit the diff as a single JSON object |

**Examples:**

```bash
xpm diff 0003
xpm diff current --json
```
