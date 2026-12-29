# Fetch Targets — Repositories, Mirrors, and Sync Endpoints

This document defines the repository structure, mirror configuration, and synchronization
endpoints used by xpm.

---

## Overview

xpm fetches packages and database files from configured repositories. Each repository
can have multiple mirrors for redundancy and performance.

```
Repository
├── Database files (.db, .files)
└── Package files (.xp or .pkg.tar.zst)
```

---

## URL Format and Variables

Repository URLs support variable substitution for dynamic path construction.

### Supported Variables

| Variable | Description | Example Value |
|----------|-------------|---------------|
| `$repo` | Repository name | `core`, `extra`, `x` |
| `$arch` | System architecture | `x86_64`, `aarch64` |

### URL Examples

```
# Standard Arch Linux mirror
https://mirror.rackspace.com/archlinux/$repo/os/$arch

# GitHub Pages hosted repository
https://equislinux.github.io/x-repo/x/$arch

# Local mirror
file:///srv/repo/$repo/$arch

# Custom CDN
https://cdn.example.com/packages/$repo/os/$arch
```

---

## Predefined Repositories

Repositories are defined as `[[repo]]` blocks in `/etc/xpm.conf`. By default
xpm includes the `x` repository with the native `.xp` endpoint; the official
Arch repositories (`core`, `extra`, `multilib`) can be added explicitly with
`arch_repositories = true` or with custom `[[repo]]` blocks.

### X Distribution Default

| Repository | Description | Priority |
|------------|-------------|----------|
| `x` | X Distribution packages (native `.xp` endpoint) | 1 (highest) |

### Default Configuration

```toml
# /etc/xpm.conf
[options]
sig_level = "required"
database_sig_level = "required"

[[repo]]
name = "x"
server = ["https://equislinux.github.io/x-repo/x/$arch"]
sig_level = "required"
database_sig_level = "required"
```

With `arch_repositories = true`, xpm adds `core`, `extra` and `multilib` with
`sig_level = "required"` and `database_sig_level = "optional"` using
`arch_mirrors`; existing `[[repo]]` blocks are never overwritten.

---

## Sync Endpoints

### Database Files

Each repository provides these database files:

| File | Description | Required |
|------|-------------|----------|
| `<repo>.db` | Package metadata database | Yes |
| `<repo>.db.sig` | Database signature | If `sig_level != never` |
| `<repo>.files` | File listing database | Optional |
| `<repo>.files.sig` | Files database signature | Optional |

### Sync URL Construction

```
Base URL:     https://mirror.example.com/archlinux/$repo/os/$arch
Database:     https://mirror.example.com/archlinux/core/os/x86_64/core.db
Signature:    https://mirror.example.com/archlinux/core/os/x86_64/core.db.sig
Files DB:     https://mirror.example.com/archlinux/core/os/x86_64/core.files
```

### Package Download URLs

```
Base URL:     https://mirror.example.com/archlinux/$repo/os/$arch
Package:      https://mirror.example.com/archlinux/core/os/x86_64/linux-6.7.1-1-x86_64.pkg.tar.zst
Signature:    https://mirror.example.com/archlinux/core/os/x86_64/linux-6.7.1-1-x86_64.pkg.tar.zst.sig
```

---

## GitHub Pages Backend

xpm supports hosting repositories on GitHub Pages for easy distribution.

### Repository Structure

```
x/
├── x86_64/
│   ├── x.db
│   ├── x.db.sig
│   ├── x.files
│   ├── package-1.0.0-1-x86_64.xp
│   ├── package-1.0.0-1-x86_64.xp.sig
│   └── ...
└── aarch64/
    ├── x.db
    └── ...
```

### GitHub Pages URL Format

```
https://<owner>.github.io/<repo>/$arch/<db-or-package>
```

### Adding GitHub Pages Repository

```bash
xpm repo add my-repo https://username.github.io/my-repo/$arch
```

---

## Mirror Selection

### Priority Order

1. Order of the `[[repo]]` blocks in `/etc/xpm.conf` (first repository providing the package wins)
2. Within a repository: first available mirror

Repositories added with `xpm repo add` are stored under `/etc/xpm.d/<name>.toml`
and listed separately by `xpm repo list`; declare them in `/etc/xpm.conf` to
participate in sync/install.

### Fallback Behavior

```
Mirror 1 (primary)
    ↓ timeout/error
Mirror 2 (fallback)
    ↓ timeout/error
Mirror N
    ↓ all failed
Error: repository unreachable
```

### Future: Smart Mirror Selection

> **Planned for Phase 9** — Automatic mirror ranking based on:
> - Geographic proximity
> - Latency measurements
> - Bandwidth testing
> - Mirror sync status

---

## User-Added Repositories

Users can add temporary repositories stored in `/etc/xpm.d/`.

### Adding a Repository

```bash
xpm repo add chaotic-aur https://cdn-mirror.chaotic.cx/$repo/$arch
```

Creates `/etc/xpm.d/chaotic-aur.toml`:

```toml
name = "chaotic-aur"
server = ["https://cdn-mirror.chaotic.cx/$repo/$arch"]
```

### Listing Repositories

```bash
xpm repo list
```

Output:
```
:: Active repositories:

   [predefined]
   x (1 server(s), sig: required)

   [user-added]
   chaotic-aur — https://cdn-mirror.chaotic.cx/$repo/$arch
```

### Removing a Repository

```bash
xpm repo remove chaotic-aur
```

---

## Signature Verification Levels

| Level | Description |
|-------|-------------|
| `required` | Signatures must be present and valid |
| `optional` | Check if present, allow unsigned |
| `never` | Skip signature verification |

### Per-Repository Override

```toml
[[repo]]
name = "trusted-repo"
server = ["https://trusted.example.com/$repo/$arch"]
sig_level = "required"

[[repo]]
name = "local-testing"
server = ["file:///srv/packages/$arch"]
sig_level = "never"
```

---

## Network Configuration

### Timeouts

| Operation | Default | Note |
|-----------|---------|------|
| Connection | 10s | Fixed HTTP client value |
| Download | 300s | Fixed HTTP client value |

### Parallel Downloads

```toml
[options]
parallel_downloads = 10   # Default: 10 concurrent downloads
```

### Conditional sync and `.files`

Repository metadata uses `ETag`/`If-Modified-Since`; a `304` is trusted only
after the local `.db`/`.files` matches the SHA-256 recorded at verification
time. Validators are tied to the mirror that issued them, so changing mirrors
forces a full download.

`.db` and `.files` are fetched in parallel from the same mirror. A changed
`.db` marks `.files` as stale: `upgrade` skips `.files` in its internal sync,
`xpm sync` refreshes it, and `xpm file-db` refreshes it automatically before
answering. `xpm sync --force` bypasses the validators and downloads both.

### Proxy Support

```bash
# Environment variables
export http_proxy="http://proxy:8080"
export https_proxy="http://proxy:8080"
```

---

## Offline Mode

For air-gapped systems, use local file repositories:

```toml
[[repo]]
name = "offline-core"
server = ["file:///mnt/packages/core/$arch"]
sig_level = "never"
```

### Creating Local Mirror

```bash
# Sync a local mirror
rsync -avz rsync://mirror.example.com/archlinux/core/os/x86_64/ \
    /mnt/packages/core/x86_64/
```

---

## See Also

- [CLI Reference](cli.md)
- [Configuration Example](../../etc/xpm.conf.example)
- [ROADMAP Phase 5](../../ROADMAP.md) — Repository database implementation
