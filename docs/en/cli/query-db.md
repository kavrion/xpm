# Query and Databases

Back to index: [CLI reference](../cli.md) · Español: [Consulta y bases de datos](../../es/cli/query-db.md)

---

### `query` — Query Local Database

Query the local package database for installed packages.

```bash
xpm query [FILTER] [OPTIONS]
xpm Q [FILTER] [OPTIONS]         # pacman-style alias
```

| Flag | Short | Description |
|------|-------|-------------|
| `--format` | — | Output format: `plain` (default) or `tsv` |
| `--explicit` | `-e` | List only explicitly installed packages |
| `--deps` | `-d` | List only packages installed as dependencies |
| `--search` | — | Treat `FILTER` as a substring instead of an exact name |
| `--quiet` | `-q` | Print package names only |
| `--owner` | — | Find the installed package that owns `PATH` |
| `--foreign` | `-m` | List packages absent from every configured sync database |
| `--native` | `-n` | List packages present in a configured sync database |
| `--file` | — | Query a package file instead of the local database |
| `--changelog` | — | Show the changelog stored for an installed package |
| `--unrequired` | — | List packages no other installed package directly requires |
| `--orphans` | `-t` | List orphan packages (no longer required) |
| `--upgrades` | `-u` | List outdated packages |

**Positional Arguments:**

| Argument | Description |
|----------|-------------|
| `FILTER` | Optional package name filter (exact by default) |

**Examples:**

```bash
xpm query                         # List all installed packages
xpm Q -e                          # List explicit packages only
xpm query --orphans               # Find orphan packages
xpm Q -u                          # List upgradeable packages
xpm query vim                     # Filter by name
```

---

### `search` — Search Packages

Search for packages in sync or local databases.

```bash
xpm search <QUERY> [OPTIONS]
xpm Ss <QUERY> [OPTIONS]         # pacman-style alias
```

| Flag | Short | Description |
|------|-------|-------------|
| `--local` | `-l` | Search in local database instead of sync |

**Examples:**

```bash
xpm search firefox                # Search sync database
xpm Ss "text editor"              # Search by description
xpm search --local vim            # Search installed packages
```

---

### `info` — Package Information

Display detailed information about an installed package: name, version,
install reason (`explicit`/`dep`) and origin repository. When the sync
database is available, the repository description and dependencies are
added (highest-priority repository wins, same order as `xpm query
--upgrades`). For packages that are not installed, the sync entry alone is
shown.

```bash
xpm info <PACKAGE> [OPTIONS]
xpm Si <PACKAGE> [OPTIONS]       # pacman-style alias
```

| Flag | Short | Description |
|------|-------|-------------|
| `--local` | `-l` | Query the local database only (no sync enrichment) |

**Examples:**

```bash
xpm info linux                    # Local info + sync description/deps
xpm Si firefox                    # Same, pacman-style
xpm info --local vim              # Installed metadata only
```

**Output (installed package):**

```
Name            : kitty
Version         : 0.44.0-1
Install Reason  : explicit
Origin          : x
Repository      : x
Description     : A cross-platform, fast, feature full, GPU based terminal emulator
Depends On      : glfw  libglvnd  wayland
```

Legacy installs without `reason`/`origin` files default to `explicit` and
`unknown` instead of failing.

---

### `files` — List Package Files

List all files owned by an installed package, read from
`<db_path>/local/<pkg>/files`. The manifest is pacman-compatible: it is
derived from the package's `.MTREE`, so it includes directories (trailing
`/`) and symlinks. This is the same manifest consumed by
`x gen restore --pkg`.

```bash
xpm files <PACKAGE>
xpm Ql <PACKAGE>                 # pacman-style alias
```

**Examples:**

```bash
xpm files bash                    # List files in bash package
xpm Ql linux                      # pacman-style
```

**Output:**

```
usr/
usr/bin/
usr/bin/bash
```

---

### `repo` — Repository Management

Manage package repositories (add, remove, list).

```bash
xpm repo <ACTION>
```

#### `repo list`

List all active repositories (predefined + user-added).

```bash
xpm repo list
```

#### `repo add`

Add a temporary user repository.

```bash
xpm repo add <NAME> <URL>
```

| Argument | Description |
|----------|-------------|
| `NAME` | Repository identifier (e.g., `my-repo`) |
| `URL` | Mirror URL (e.g., `https://example.com/repo/os/x86_64`) |

**Examples:**

```bash
xpm repo add chaotic-aur https://cdn-mirror.chaotic.cx/$repo/$arch
xpm repo add x-repo https://equislinux.github.io/x-repo/x/$arch
```

#### `repo remove`

Remove a user-added repository.

```bash
xpm repo remove <NAME>
```

---

### `usage` — Detailed Help

Display detailed help information.

```bash
xpm usage [TOPIC]
```

| Topic | Description |
|-------|-------------|
| (none) | General overview and quick reference |
| `commands` | List all available commands |
| `config` | Configuration file format and options |
| `repos` | Repository configuration and management |
| `<command>` | Detailed help for a specific command |

**Examples:**

```bash
xpm usage                         # General help
xpm usage install                 # Extended help for install
xpm usage config                  # Configuration help
xpm usage repos                   # Repository help
xpm help check                    # clap help for a subcommand
xpm check --help                  # same clap help from the subcommand
```

---

### `mark` — Change Install Reason

Change an installed package between `explicit` and `dep` without reinstalling
it.

```bash
xpm mark --as-deps <PACKAGES>...
xpm mark --as-explicit <PACKAGES>...
xpm D --as-deps <PACKAGES>...
```

At least one of `--as-deps` or `--as-explicit` is required.

---

### `deptest` — Test Dependency Specifications

Check whether dependency specifications are satisfied by installed packages.

```bash
xpm deptest <DEPENDENCIES>...
xpm T <DEPENDENCIES>...
```

**Examples:**

```bash
xpm deptest glibc>=2.39 bash
xpm T libfoo.so=1-64
```

---

### `groups` — List Package Groups

List package groups and their members from the sync or local databases.

```bash
xpm groups [GROUP] [OPTIONS]
```

| Flag | Short | Description |
|------|-------|-------------|
| `--local` | — | Use the local database instead of sync databases |
| `--quiet` | `-q` | Print package names only |
| `--names` | — | With no group, print group names instead of members |

---

### `list` — List Available Packages

List packages from the sync databases, optionally restricted to one
repository.

```bash
xpm list [REPO] [OPTIONS]
```

| Flag | Short | Description |
|------|-------|-------------|
| `--quiet` | `-q` | Print package names only |

---

### `clean` — Remove Cached Package Files

Remove package files from the cache. Without `--all`, only files whose
name/version is not currently installed are removed.

```bash
xpm clean [--all]
```

| Flag | Description |
|------|-------------|
| `--all` | Remove every cached package file, including installed versions |

**Examples:**

```bash
xpm clean           # Remove non-installed cached packages
xpm clean --all     # Empty the package cache
```

---

### `file-db` — Query Sync File Databases

Search file paths in the sync `.files` databases, or list files owned by a
package name.

```bash
xpm file-db [OPTIONS] [TARGETS]...
xpm -F [OPTIONS] [TARGETS]...
```

| Flag | Short | Description |
|------|-------|-------------|
| `--refresh` | `-y` | Refresh databases first; repeat (`-yy`) to force |
| `--list` | `-l` | Treat targets as package names and list their files |
| `--quiet` | `-q` | Print `repo/package` only |
| `--repo` | — | Restrict results to one repository |

When the local `.files` database is stale (for example after an `upgrade`), the
command refreshes it automatically before answering.

**Examples:**

```bash
xpm -F usr/bin/bash
xpm -Fy usr/bin/bash
xpm -Fl bash
xpm -Fq usr/bin/bash
```
