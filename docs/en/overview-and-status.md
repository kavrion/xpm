# xpm — Overview and Status

This document describes what `xpm` is, where it sits inside the X ecosystem, and its current
status in the toolchain. It is based on the repository contents as they are today (README.md,
ROADMAP.md, source code, tests, docs/), not on an intended future state.

---

## What xpm is

`xpm` is a modern, high-performance package manager written in pure Rust for the X distribution.
It is designed as a native Rust replacement for `pacman` and `libalpm`:

- Native `.xp` package format (X Package, a `tar.zst` archive) with `.PKGINFO`, `.BUILDINFO`, and
  `.MTREE` metadata.
- Compatibility with Arch Linux `.pkg.tar.zst` packages and ALPM-style repository databases
  (`.db` / `.files`).
- SAT-based dependency resolution powered by the `resolvo` crate.
- TOML configuration file at `/etc/xpm.conf`.
- OpenPGP detached signature verification with a configurable `sig_level`
  (`required` / `optional` / `never`).
- Repository management with predefined repositories plus user-added repositories under
  `/etc/xpm.d/`.

The project belongs to the `kavrion` organization. Packages are built by the companion builder
tool `xpkg` (repo `kavrion/xpkg`); `xpm` consumes what `xpkg` produces.

## What it does

| Area | Function |
|---|---|
| Packages | `sync`, `install`, `upgrade`, `remove`, `build`, `bootstrap`; local `.xp` and Arch packages; SAT dependency resolution. |
| Repositories | Arch `.db`/`.files` databases, multiple mirrors, conditional sync (ETag/304) and the native GitHub-hosted `.xp` endpoint. |
| Verification | Detached OpenPGP signatures for packages and databases, per-repository `sig_level`, native and Arch trust stores, and a verification cache for unchanged artifacts. |
| Compatibility | Pacman-style aliases, `query`/`check`/`file-db` commands, and `check --repair` for corrupted local manifests. |
| Performance | Parallel downloads, signature checks, metadata parsing and extraction; regular-file extraction buffered with a 1 MiB `BufWriter` (avoids fragmentation and write amplification on ext4-ro); memory-aware clean-chroot build jobs (`XPM_BUILD_JOBS` override); cache reuse; opt-in parallel extraction of safe upgrades. |

## Where xpm sits

Current components live in GitHub repositories under `kavrion` (`repos/kernel`
is a thin composition crate, services live in `repos/services`, the neutral ABI
in `repos/abi`, and the Linux layer in `repos/abi-linux`). The default endpoint
configured in code points to the historical host
`equislinux.github.io/x-repo/x/$arch`.

| Component | Repo | Role |
|-----------|------|------|
| `xpm` | `kavrion/xpm` | Rust package manager (this repo) |
| `xpkg` | `kavrion/xpkg` | Rust packaging tool (builder) |
| `xpm-aur` | `kavrion/xpm-aur` | AUR helper using xpm as the transaction backend |
| `packaging` | `kavrion/packaging` | Provisioning payload, `x` CLI, installer and initramfs |
| `mkxiso` | `kavrion/mkxiso` | Official X (Kavrion) live ISO builder |

## Current status

`xpm` is wired end to end, and the native `.xp` endpoint it serves is live:

- The SAT resolver runs inside `install` and `upgrade`: dependency closure, dependency order,
  `name=version` requirements and unversioned `provides`.
- Local `.xp` installs, package removal and dependency-aware upgrades work through the same
  transaction engine; `sync`/`search` read the local and sync databases.
- The endpoint at `https://equislinux.github.io/x-repo/x/$arch` (built by `x-repo`'s
  `scripts/build-xp.sh`, separate from the pacman endpoint under `/repo/x86_64`) was validated
  with `xpm sync/search/deps/install` against the published URL.
- The active install flow is online: `xpm` is the native package manager, `xpm-aur` builds AUR
  packages through `xpm build` clean chroots and routes every transaction through xpm, and the
  native `.xp` endpoint is consumed by xpm. The pacman-compatible `[x]` repository remains
  available as a compatibility channel.

Previously tracked blockers are resolved and covered by regression tests:

1. Resolver self-conflict/`provides` handling (including the `gcc-libs` class) is covered by
   resolver and depcheck tests; a package no longer conflicts with itself.
2. Hardlink extraction replaces an existing non-directory target; covered by the extraction
   test `hardlink_replaces_an_existing_target`.

## Internal roadmap and milestones

`xpm` keeps its own ROADMAP.md inside this repo with phases 0-10. Progress highlights:

- Phases 0-1 complete: scaffolding, the full CLI (sync/install/build/bootstrap/remove/upgrade/query/check/etc.), TOML config.
- Phase 2 (libalpm FFI bridge) skipped by design — the project went straight to native Rust to
  avoid C dependencies.
- Phase 3 complete: SAT resolver using `resolvo`, ALPM `vercmp` version comparison, dependency
  parsing, conflict handling, integration tests.
- Phase 4 complete: `.xp` / `.pkg.tar.zst` readers, metadata parsers, archive extraction, and
  post-install integrity validation.
- Phase 5 largely complete: ALPM `.db` / `.files` parsing, local database under
  `/var/lib/xpm/local/`, remote sync with HTTP downloads, GitHub Pages backend, URL variable
  substitution, conditional sync (ETag/304 with local SHA validation) and stale `.files`
  refresh.
- Phase 10 security execution track: detached `.db.sig` and package `.sig` verification plus
  keyring loading are implemented.

The versioning convention in the repo roadmap is:

| Version  | Milestone |
|----------|-----------|
| `v0.1.0` | Phases 0-1 complete (functional CLI with configuration) |
| `v0.2.0` | Phase 2 skipped (no libalpm dependency) |
| `v0.5.0` | Phases 3-5 complete (native engine operational) |
| `v0.8.0` | Phases 6-7 complete (security + transactions) |
| `v1.0.0` | Phase 8 complete (benchmarked, tested, production-ready) |

The `Cargo.toml` currently reports version `0.1.1`.

## About the command state

Not every subcommand is fully wired to engine logic yet. From `crates/xpm/src/commands/`:

- `sync`, `install`, `build`, `bootstrap`, `remove`, `upgrade`, `repo` and `clean` dispatch
  to real transaction/download/build logic.
- `install` runs the SAT resolver over the sync databases: dependency closure, dependency order,
  `name=version` requirements and unversioned `provides`.
- `query` (including `--orphans`, `--owner`, `--foreign` and `--native`), `search`, `info`,
  `files`, `groups`, `list` and `file-db` read the local and sync databases.
- `check` verifies installed files (`--full` hashes/modes) and repairs corrupted `files`
  manifests from `.MTREE` with `--repair`.
- `mark` changes install reasons and `deptest` tests dependency specifications.
- `history` links each transaction to the generation it produced (`gen:NNNN`), `diff <generation>`
  compares the live database against a generation's `packages.tsv`, and `rollback --last`
  replays the inverse of the newest successful transaction from the package cache
  (`--dry-run` supported).
- `.pacnew`/`.pacsave` handling follows the `backup` entries of `.PKGINFO`: modified
  configuration files are never silently overwritten and survive removals unless `--nosave`.
- Pacman-style ALPM hooks (`/usr/share/libalpm/hooks`, `/etc/pacman.d/hooks`) run around every
  transaction, so the distribution's generation hooks work under xpm as well.
- Installs are extracted in parallel; safe upgrades join the parallel batch only with
  `parallel_upgrade_extract = true`. Clean-chroot builds choose jobs from host memory
  (`XPM_BUILD_JOBS` override). Package signatures use the native xpm keyring (`/etc/xpm/gnupg`)
  with the Arch keyring (`/etc/pacman.d/gnupg`, `arch_keyring_dir`) as an additional trust
  store, plus a verification cache for unchanged artifacts.

See [Usage](usage.md) for the full reference and [Architecture](architecture.md) for the
implementation details.
