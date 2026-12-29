# Build, Bootstrap and Kavrion

Back to index: [CLI reference](../cli.md) · Español: [Build, bootstrap y Kavrion](../../es/cli/build-kavrion.md)

---

### `build` — Build Source Packages

Build a source package with `makepkg` through `xpm-makepkg` and collect the
artifacts.

```bash
xpm build [DIR] [OPTIONS] [-- MAKEPKG_ARGS...]
```

`DIR` is a directory containing `PKGBUILD` (default: `.`).

| Flag | Value | Description |
|------|-------|-------------|
| `--pkgdest` | `PATH` | Output directory (default: `<DIR>/.xpm-packages`) |
| `--srcdest` | `PATH` | makepkg source cache |
| `--builddir` | `PATH` | makepkg build directory |
| `--nocheck` | — | Skip the `check()` function |
| `--clean` | — | Remove existing package files from `--pkgdest` first |
| `--chroot` | — | Build in a clean chroot |
| `--chroot-dir` | `PATH` | Shared chroot template directory (default: `/var/lib/archbuild/xpm-aur`) |
| `--chroot-install` | `PKG` | Install an official package into the chroot (repeatable) |
| `--nodeps` | — | Pass `--nodeps` to makepkg; install dependencies yourself |
| `--chroot-refresh` | — | Force a template refresh |
| `--chroot-ttl` | `DAYS` | Maximum template age (default: 7; 0 = every build) |
| `--preinstall` | `PKG` | Install a local package into the chroot (repeatable) |
| `--install` | — | Install the built packages with xpm |
| `--as-deps` / `--as-explicit` | — | Install reason for `--install` |
| `--json` | `PATH` | Write the build result as JSON |
| `--` | | Pass the remaining arguments to makepkg |

Clean-chroot builds (`--chroot`) choose their build job count from available
memory: a positive integer `XPM_BUILD_JOBS` overrides the heuristic; otherwise
jobs are `1` when `MemTotal` is below 10 GiB, `min(CPUs, 4)` below 16 GiB and
`min(CPUs, 8)` otherwise. The value is exported to makepkg as
`MAKEFLAGS=-j<jobs>`, `CARGO_BUILD_JOBS` and `CMAKE_BUILD_PARALLEL_LEVEL`. This
applies to `xpm build --chroot`/`xpm-makepkg` clean chroots, not to direct
non-chroot `makepkg` runs.

**Examples:**

```bash
xpm build .
xpm build ./pkg --chroot --install
xpm build --json result.json -- --skippgpcheck
```

---

### `bootstrap` — Bootstrap an Empty Root

Install the base system into the configured root without pacman or pacstrap.
The filesystem, `/bin/bash` and the keyring are prepared first; additional
packages are installed with the normal transaction engine.

```bash
xpm bootstrap [PACKAGES]...
```

`PACKAGES` defaults to `base-devel`. The target root comes from `--root` or
`root_dir` in the configuration.

**Examples:**

```bash
xpm --root /mnt bootstrap
xpm --root /mnt bootstrap base linux linux-firmware
```

---

### `kavrion` — Kavrion Policy, Profiles and Modules

Inspect the Kavrion kernel policy, the active profile, the `linux` provider and
the installed KMA modules. Every command honours the global `--root` and
configuration paths. `profile` and `modules index` are the only mutating
operations.

Kavrion integration is opt-in: a generic xpm does not load the policy, filter
candidates, block `linux`, skip scriptlets/hooks or run Kavrion actions. The
mode is enabled by `XPM_KAVRION=1`, by defining
`XPM_KERNEL_POLICY`/`XPM_KAVRION_PROFILE`, by `<root>/etc/kavrion/profile`, or
by the `<root>/usr/share/kavrion/kernel-policy/policy.toml` file;
`XPM_KAVRION=0` disables it explicitly. The commands below remain available for
diagnostics when it is disabled, and `status` reports `enabled`/`activation`.

```bash
xpm kavrion status [--json]
xpm kavrion profile [NAME] [--dry-run] [--json]
xpm kavrion policy [show|check|rules] [--json]
xpm kavrion modules [list|index|check] [--json]
xpm kavrion providers [--json]
```

| Subcommand | Description |
|------------|-------------|
| `status` | `enabled`/`activation`, active profile, policy path/state, provider, module count and protected packages |
| `profile` | Query, dry-run or atomically change `<root>/etc/kavrion/profile`; validates the name against the policy |
| `policy` | `show` (default), `check` (exit 1 on invalid policy) or `rules` |
| `modules` | `list` (default), `index` (atomic, idempotent `modules.dep`) or `check` (metadata, kernel and ABI) |
| `providers` | `linux` -> provider mapping plus blocked kernels and patterns |

```bash
xpm kavrion status
xpm kavrion profile arch-compat --dry-run
xpm kavrion policy check
xpm kavrion modules check --json
xpm kavrion modules index
xpm kavrion providers --json
```

Module packages install `<kernel>/<name>.kmod` and `<kernel>/<name>.toml` under
`/usr/lib/kavrion/modules`. The index writes one stable line per module:
`name<TAB>version<TAB>kernel<TAB>kernel/name.kmod`. See
[Kavrion integration](../kavrion-integration.md) for the metadata schema,
validation rules and versioned-`linux` diagnostics.
