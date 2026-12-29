# xpm CLI Reference

Complete reference for all xpm commands, flags, aliases, and invocation patterns.
The Spanish version is [`../es/cli.md`](../es/cli.md).

This reference is split into topic pages to keep each block below the repository
size limit; the pages preserve every command, flag, and example.

## Subpages

| Page | Contents |
|---|---|
| [Package operations](cli/operations.md) | Global flags and transaction/journal commands: `sync`, `install`, `remove`, `upgrade`, `import-pacman`, `check`, `history`, `rollback` and `diff`. |
| [Query and databases](cli/query-db.md) | Query and data-management commands: `query`, `search`, `info`, `files`, `repo`, `usage`, `mark`, `deptest`, `groups`, `list`, `clean` and `file-db`. |
| [Build, bootstrap and Kavrion](cli/build-kavrion.md) | `build`, `bootstrap` and the `kavrion` subcommands. |
| [Configuration and compatibility](cli/configuration.md) | TOML configuration, pacman compatibility matrix, progress bars, environment variables, exit codes and references. |

## Reading order

1. [Package operations](cli/operations.md)
2. [Query and databases](cli/query-db.md)
3. [Build, bootstrap and Kavrion](cli/build-kavrion.md)
4. [Configuration and compatibility](cli/configuration.md)
