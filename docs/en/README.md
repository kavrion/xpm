# xpm Documentation (English)

Project version: `0.1.1`. The canonical command reference is [`cli.md`](cli.md).

## Core

- [Quick start](quick-start.md) — install, build from source, first commands and configuration.
- [CLI reference](cli.md) — index of all commands, flags, environment variables and exit codes, with subpages under [`cli/`](cli/).
- [Usage](usage.md) — index of the practical command guide and configuration examples, with subpages under [`usage/`](usage/).
- [Architecture](architecture.md) — internal design, modules, transactions and data layout.
- [Overview and status](overview-and-status.md) — project scope, current status and resolved blockers.
- [Future integration](future-integration.md) — integration notes, stable interfaces and remaining production work.
- [Module map](module-map.md) — source tree index and "where do I find…?".

## Operations

- [Fetch targets](fetch-targets.md) — repository layout, mirror URLs and network behavior.
- [Install and upgrade](install-and-upgrade.md) — install/upgrade quick guide.
- [Kavrion kernel policy](kernel-policy.md) — opt-in policy data, `--force` and the active profile.
- [Kavrion integration](kavrion-integration.md) — opt-in `xpm kavrion` commands, module metadata/index and versioned `linux` diagnostics.
- [Signing and keyring](signing.md) — signed repository bootstrap and signature troubleshooting.
- [Generations](generations.md) — generations, snapshots and boot integration.
- [Resolver](resolver.md) — dependency resolver and provider model.
- [Integration](integration.md) — relationship with xpkg, x-repo and the X distro.
- [Independence](independence.md) — independence from pacman/libalpm.
- [End-to-end fetch example](xfetch-full-flow.md) — full install flow example.

## Repository documents

- [Project README](../../README.md)
- [Contributing](../../CONTRIBUTING.md)
- [Security policy](../../SECURITY.md)
- [Support](../../SUPPORT.md)
- [Code of conduct](../../CODE_OF_CONDUCT.md)
- [Contributors](../../ACKNOWLEDGMENTS.md)
- [Roadmap](../../ROADMAP.md)
- [License](../../LICENSE)

## Reference subpages

- CLI: [Package operations](cli/operations.md), [Query and databases](cli/query-db.md), [Build, bootstrap and Kavrion](cli/build-kavrion.md), [Configuration and compatibility](cli/configuration.md).
- Usage: [Commands](usage/commands.md), [Configuration and mirrors](usage/configuration.md), [Workflow, compatibility and references](usage/workflow-compatibility.md).

## Conventions

- `docs/en/cli.md` is the canonical command reference index; each index links
  its subpages and the equivalent Spanish page.
- Spanish guides live in [`../es/`](../es/README.md).
- Configuration examples must match `etc/xpm.conf.example` and the defaults in
  `crates/xpm-core/src/config/types.rs`.
