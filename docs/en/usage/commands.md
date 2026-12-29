# Commands

Back to index: [Usage](../usage.md) · Español: [Comandos](../../es/usage/commands.md)

---

## Global flags

These flags are accepted by every subcommand.

| Flag | Short | Value | Description |
|------|-------|-------|-------------|
| `--config` | `-c` | `PATH` | Path to the configuration file (default `/etc/xpm.conf`) |
| `--verbose` | `-v` | count | Increase verbosity (`-v`, `-vv`, `-vvv`) |
| `--no-confirm` | | | Skip confirmation prompts (alias `--noconfirm`) |
| `--root` | `-r` | `PATH` | Alternative installation root directory |
| `--sysroot` | | `PATH` | Operate on a mounted guest system |
| `--dbpath` | `-b` | `PATH` | Alternative database directory |
| `--cachedir` | | `PATH` | Alternative cache directory |
| `--no-color` | | | Disable colored output |
| `--no-alpm-hooks` | | | Skip pacman-style ALPM `.hook` execution for this transaction |
| `--shell-integration` | | | Enable `~/.local/bin` shims for non-root roots |
| `--no-shell-integration` | | | Disable shell integration (default) |
| `--scriptlets` | | `MODE` | `auto`, `skip` or `require` |
| `--noscriptlet` | | | Alias for `--scriptlets skip` |
| `--noprogressbar` | | | Disable progress rendering (compatibility flag) |

The CLI is defined with `clap` and requires a subcommand (`arg_required_else_help = true`).

## Commands

### `sync` — Synchronize package databases

Alias: `Sy`. Downloads the latest `.db` (and best-effort `.files`) database files from every
configured repository and parses them into local sync databases.

```bash
xpm sync [OPTIONS]
xpm Sy [OPTIONS]
```

| Flag | Short | Description |
|------|-------|-------------|
| `--force` | `-f` | Force a full database refresh even if databases look up to date |

Implementation note: `cmd_sync` in `commands/sync.rs` runs per-repository sync workers in parallel chunks,
tries each configured mirror with retries, reports which mirror answered, and then parses the
downloaded `.db` / `.files` so the local package count can be shown. Remote sync failures
are collected per repository; every repository is attempted and the command exits non-zero if
any failed.

HTTP sync sends `ETag`/`If-Modified-Since`. A `304` is accepted only after the local
`.db`/`.files` matches the SHA-256 recorded at verification, and validators are tied to the
mirror that issued them. `.db` and `.files` are downloaded in parallel. A changed `.db` marks
`.files` as stale; `upgrade` skips `.files` in its internal sync and `file-db` refreshes it
automatically. `--force` bypasses the validators.

### `install` — Install packages

Alias: `S`. Installs one or more packages by name from the synchronized databases, or
directly from a local `.xp` / `.pkg.tar.*` archive.

```bash
xpm install <PACKAGES>... [OPTIONS]
xpm install /path/to/package.pkg.tar.zst
xpm S <PACKAGES>... [OPTIONS]
```

| Flag | Short | Description |
|------|-------|-------------|
| `--download-only` | `-w` | Download packages without installing |
| `--as-deps` | | Mark the package as installed as a dependency |
| `--as-explicit` | | Mark the package as explicitly installed |
| `--needed` | | Skip packages already installed at the same version |
| `--no-optional` | | Compatibility flag; optional dependencies are not installed automatically |
| `--print` | `-p` | Print the resolved plan without downloading or installing |
| `--overwrite` | | Allow conflicting files matching PATTERN |
| `--assume-installed` | | Assume `PKG=VER` is installed during resolution |
| `--ignoregroup` | | Accepted for pacman compatibility; only `xpm upgrade` applies it |

Behavior (from `commands/install/`): every configured sync database is loaded and the requested
requirements (`name` or `name=version`) are solved with the SAT resolver, which picks candidates,
honors `depends`/`conflicts` and unversioned `provides`, and returns the closure in dependency
order. Each package is downloaded to the cache directory, checked against a remote `.sig` per the
effective `sig_level` and against `sha256sum` when the database entry carries one, then committed
as install operations on a `Transaction` (requested packages explicit, pulled dependencies as
deps; `--as-deps`/`--as-explicit` override). With `--download-only` the run stops after
downloading. Otherwise xpm asks for confirmation (unless `--no-confirm`) and the transaction
extracts the files and registers each package in the local database.

### `remove` — Remove packages

Alias: `R`. Removes installed packages, using the file manifest recorded in the local database.

```bash
xpm remove <PACKAGES>... [OPTIONS]
xpm R <PACKAGES>... [OPTIONS]
```

| Flag | Short | Description |
|------|-------|-------------|
| `--recursive` | `-s` | Also remove unneeded dependencies |
| `--no-deps` | `-d` | Skip dependency checks |
| `--cascade` | | Remove packages that depend on the targets |
| `--unneeded` | `-u` | Keep targets still required by another package |
| `--nosave` | `-n` | Remove configuration files as well (purge) |

The package must be registered in the local database (otherwise xpm reports it is not
installed). Confirmation is requested unless `--no-confirm`.

### `upgrade` — System upgrade

Alias: `Su`. Upgrades all installed packages to the newest available versions.

```bash
xpm upgrade [OPTIONS]
xpm Su [OPTIONS]
```

| Flag | Short | Description |
|------|-------|-------------|
| `--force` | | Force reinstallation of up-to-date packages |
| `--ignore` | | Skip specific packages (repeatable, `--ignore <PKG>`) |
| `--print` | `-p` | Print the upgrade plan without downloading or installing |
| `--download-only` | `-w` | Download packages without committing the upgrade |
| `--overwrite` | | Allow conflicting files matching PATTERN |
| `--ignoregroup` | | Ignore upgrades for packages in GROUP |
| `--assume-installed` | | Assume `PKG=VER` is installed during resolution |

`upgrade` always refreshes the databases first (equivalent to `pacman -Syu`), then resolves the
transitive closure of the packages with newer versions so new or newly-required dependencies are
installed in the same run. Upgraded packages keep their install reason; pulled dependencies are
recorded as deps. With no packages installed it reports "Nothing to do".

With `parallel_upgrade_extract = true`, safe upgrades (no `.INSTALL` scriptlet and no
configuration backups) are extracted in parallel; anything else stays sequential.

### `check` — Verify or repair installed files

Alias: `Qk`. Fast mode verifies that every path in each package's `files`
manifest still exists with the right type. `--full` also verifies `.MTREE`
SHA-256 digests, modes and symlink targets. `--repair` rebuilds the local
`files` manifest from the stored `.MTREE` without touching installed files.

```bash
xpm check [--full] [PACKAGE...]
xpm check --repair [PACKAGE...]
xpm Qk [--full] [PACKAGE...]
```

| Flag | Description |
|------|-------------|
| `--full` | Verify hashes, modes and symlink targets |
| `--repair` | Rebuild `files` manifests from `.MTREE` (cannot be combined with `--full`) |

`--repair` is the recovery path when the local ownership manifest is corrupted
or out of sync with the installed files.

### `build` — Build source packages

Build a `PKGBUILD` through `xpm-makepkg` and collect the artifacts. `DIR`
defaults to `.`; `--pkgdest` defaults to `<DIR>/.xpm-packages`.

```bash
xpm build [DIR] [OPTIONS] [-- MAKEPKG_ARGS...]
```

Common flags: `--chroot`, `--chroot-dir PATH`, `--chroot-install PKG`,
`--preinstall PKG`, `--nodeps`, `--chroot-refresh`, `--chroot-ttl DAYS`,
`--nocheck`, `--clean`, `--install`, `--as-deps`, `--as-explicit`,
`--json PATH`, `--pkgdest`, `--srcdest`, `--builddir`. Remaining arguments
after `--` go to makepkg. See [`cli.md`](../cli.md) for the full table.

In `--chroot` mode each build uses a disposable copy of the `base-devel`
template: btrfs snapshot, reflink, overlayfs or a full copy, in that order.
The reflink probe runs `cp -a --reflink=always <template> <root>` with stderr
captured; filesystems without `FICLONE` support (`EOPNOTSUPP`, for example
ext4 or tmpfs) clean up the partial copy and fall through to overlayfs. If
the overlay mount is unavailable too, a plain `cp -a` copy is made and the
slower-but-correct fallback is reported once.

Clean-chroot builds choose jobs from host memory: a positive integer
`XPM_BUILD_JOBS` overrides the heuristic; otherwise jobs are `1` below 10 GiB,
`min(CPUs, 4)` below 16 GiB and `min(CPUs, 8)` otherwise. The job count is
exported inside the chroot as `MAKEFLAGS=-j<jobs>`, `CARGO_BUILD_JOBS` and
`CMAKE_BUILD_PARALLEL_LEVEL`; direct non-chroot `makepkg` runs are unaffected.

### `bootstrap` — Bootstrap an empty root

Prepare the target root and install the base system with xpm, without pacman or
pacstrap. Packages default to `base-devel`; the root comes from `--root` or
`root_dir`.

```bash
xpm --root /mnt bootstrap [PACKAGES]...
```

### `import-pacman` — Adopt pacman's local database

One-way import of installed packages from pacman into xpm's local database.
Pacman's database is not modified.

```bash
xpm import-pacman [--from PATH] [--force]
```

| Flag | Description |
|------|-------------|
| `--from` | pacman local database directory (default `/var/lib/pacman/local`) |
| `--force` | Overwrite entries that already exist |

### `query` — Query the local database

Alias: `Q`. Lists installed packages from the local database.

```bash
xpm query [FILTER] [OPTIONS]
xpm Q [FILTER] [OPTIONS]
```

| Argument / Flag | Short | Description |
|-----------------|-------|-------------|
| `FILTER` | | Optional package name filter |
| `--format` | | `plain` (default) or `tsv` |
| `--explicit` | `-e` | Only explicitly installed packages |
| `--deps` | `-d` | Only packages installed as dependencies |
| `--search` | | Treat `FILTER` as a substring |
| `--quiet` | `-q` | Print package names only |
| `--owner` | | Find the installed package that owns a path |
| `--foreign` | `-m` | Packages absent from every configured sync database |
| `--native` | `-n` | Packages present in a configured sync database |
| `--file` | | Query a package file instead of the local database |
| `--changelog` | | Show the stored changelog |
| `--unrequired` | | Packages no other installed package requires |
| `--orphans` | `-t` | Orphan packages (no longer required) |
| `--upgrades` | `-u` | Packages with available updates |

Implementation note: implemented against the local and sync databases (name filter plus
`--explicit`, `--deps` and `--upgrades`). `--orphans` lists dependency packages that no
explicitly installed package requires, using the `depends`/`provides` edges recorded at install
time; legacy entries without a record are skipped.

### `search` — Search packages

Alias: `Ss`. Searches for packages by name, description, or provides.

```bash
xpm search <QUERY> [OPTIONS]
xpm Ss <QUERY> [OPTIONS]
```

| Flag | Short | Description |
|------|-------|-------------|
| `--local` | `-l` | Search in the local database instead of the sync databases |

Implementation note: implemented as a case-insensitive match over name, description and
provides; `--local` matches installed package names.

### `info` — Package information

Alias: `Si`. Displays detailed information about a package.

```bash
xpm info <PACKAGE> [OPTIONS]
xpm Si <PACKAGE> [OPTIONS]
```

| Flag | Short | Description |
|------|-------|-------------|
| `--local` | `-l` | Query the local database instead of the sync databases |

Implementation note: implemented; merges the installed entry with the highest-priority sync
entry, and `--local` limits the output to the installed database.

### `files` — List package files

Alias: `Ql`. Lists all files owned by an installed package.

```bash
xpm files <PACKAGE>
xpm Ql <PACKAGE>
```

Implementation note: implemented; reads the `files` manifest recorded at install time (empty
for legacy installs).

### `mark` — Change install reason

```bash
xpm mark --as-deps <PACKAGES>...
xpm mark --as-explicit <PACKAGES>...
```

Changes the recorded reason without reinstalling. Alias: `D`.

### `deptest` — Test dependency specifications

```bash
xpm deptest <DEPENDENCIES>...
xpm T <DEPENDENCIES>...
```

Checks whether specifications such as `glibc>=2.39` or `libfoo.so=1-64` are
satisfied by installed packages.

### `groups` — List package groups

```bash
xpm groups [GROUP] [--local] [--quiet] [--names]
```

Without a group, lists group names with `--names` or members by default.
`--local` uses the local database; `--quiet` prints package names only.

### `list` — List available packages

```bash
xpm list [REPO] [--quiet]
```

Lists sync packages, optionally restricted to one repository.

### `clean` — Remove cached package files

```bash
xpm clean [--all]
```

Without `--all`, cached packages whose name/version is not installed are
removed. `--all` removes every cached package, including installed versions.
Aliases: `-Sc`/`-Scc` map to safe/all cleanup in pacman compatibility mode.

### `file-db` — Query sync file databases

```bash
xpm -F [OPTIONS] <PATH>...
xpm -Fl <PACKAGE>...
```

| Flag | Short | Description |
|------|-------|-------------|
| `--refresh` | `-y` | Refresh databases first (`-yy` forces) |
| `--list` | `-l` | Treat targets as package names and list their files |
| `--quiet` | `-q` | Print `repo/package` only |
| `--repo` | | Restrict results to one repository |

The local `.files` database is refreshed automatically when marked stale by an
upgrade.

### `history`, `rollback`, `diff` — Journal and generations

- `xpm history [--json]` — recorded transactions, newest first. Finished entries link the
  generation they produced (`gen:NNNN`, when the state directory is readable).
- `xpm rollback [--last | --journal <ID>] [--dry-run]` — replay the inverse of a successful
  transaction using the package cache; aborts before changing anything if an old package file
  is missing.
- `xpm diff <GENERATION> [--json]` — compare the installed packages against a generation's
  `packages.tsv` (`current` resolves the default id).

Configuration files declared with `backup` in `.PKGINFO` follow pacman semantics: `.pacnew` on
install/upgrade and `.pacsave` on removal (disable with `--nosave`). Pacman-style ALPM hooks
from `/usr/share/libalpm/hooks` and `/etc/pacman.d/hooks` run around every transaction.

### `repo` — Repository management

Manages user-added (temporary) repositories. Predefined repositories come from `/etc/xpm.conf`;
user-added repositories are stored as TOML files under `/etc/xpm.d/`.

```bash
xpm repo list                 # predefined + user-added repositories
xpm repo add <NAME> <URL>     # add a temporary repository
xpm repo remove <NAME>        # remove a user-added repository
```

Examples (from the built-in help):

```bash
xpm repo add chaotic-aur https://cdn-mirror.chaotic.cx/$repo/$arch
xpm repo add my-repo https://username.github.io/my-repo/$arch
xpm repo add local file:///srv/packages/$arch
```

`repo add` refuses to overwrite an existing entry of the same name. After adding a repository,
run `xpm sync` to fetch its database.

---

### `usage` — Built-in help

Shows detailed usage help for the whole tool or for a topic/command.

```bash
xpm usage                    # general overview
xpm usage commands           # list all commands
xpm usage config             # configuration file format
xpm usage repos              # repository management
xpm usage <command>          # help for a specific command (sync, install, remove, upgrade, ...)
```

`xpm <command> --help` and `xpm help <command>` also work through clap.
