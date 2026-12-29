# Flujo, compatibilidad y referencias

Volver al índice: [Uso](../usage.md) · English: [Workflow and compatibility](../../en/usage/workflow-compatibility.md)

---

## Barras de progreso

El progreso se divide por fase: las descargas usan `x`; verificación,
instalación, actualización y eliminación usan `/`. La línea combinada
`:: [bar] download | verify | extract` ya no existe.

## Aliases estilo pacman

| Alias | Se asigna a | Equivalente en pacman |
|-------|-------------|-----------------------|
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

Los aliases sin guion (`Sy`, `S`, `R`, ...) son subcomandos; las entradas con guion (`-F`, `-Sl`, `-Sc`) son flags estilo pacman gestionados por la capa de compatibilidad.

## Flujo de trabajo típico

```bash
xpm sync                       # refresca las bases de datos de paquetes
xpm install <package>          # instala un paquete
xpm upgrade                    # actualiza los paquetes instalados (hace sync primero)
xpm query                      # lista los paquetes instalados
xpm remove <package>           # elimina un paquete
```

El uso no interactivo (scripts) necesita `--no-confirm`. Para experimentos aislados/sin root usa
`--config`, `--root`, `--dbpath` y `--cachedir` apuntando a directorios temporales; cuando la
raíz de instalación no es `/`, xpm activa la integración de shell y crea shims de comandos en
`~/.local/bin` (con líneas de export de PATH en `~/.bashrc` y `~/.zshrc`).

## Variables de entorno y códigos de salida

`RUST_LOG` se respeta a través del `EnvFilter` de `tracing-subscriber` para controlar la
verbosidad de los logs. [`cli.md`](../cli.md) documenta además `XPM_HOOKS_DIR`,
`XPM_ALPM_HOOKS_DIRS`, `XPM_PACMAN_SHIM`, `XPM_ALPM_HOOKS_NO_CHROOT`,
`XPM_EXTRACT_WORKERS`, `XPM_BUILD_JOBS` (override de jobs de build en chroot
limpio), `XPM_NO_PROGRESS` y `X_GEN_STATE`. La extracción regular usa un
`BufWriter` de 1 MiB por fichero para mantener datos contiguos y reducir
escrituras pequeñas en filesystems como ext4-ro; en el instalador de X se
combina con `XPM_EXTRACT_WORKERS=1` y `parallel_downloads = 32`. `XPM_CONFIG`, `XPM_CACHE_DIR` y
`NO_COLOR` no los lee xpm; usa `--config`, `--cachedir` y `--no-color`.

Códigos de salida actuales: `0` éxito, `1` fallo de runtime (paquete no encontrado,
resolver/conflicto, firma, transacción, check, etc.) y `2` error de uso del CLI (clap).
Cualquier otro código debe tratarse como fallo.

## Referencias

- Índice de documentación: [`README.md`](../README.md)
- Referencia CLI: [`cli.md`](../cli.md)
- Objetivos de fetch y layout de mirrors: [`fetch-targets.md`](../fetch-targets.md)
- Guía rápida de install/upgrade: [`install-and-upgrade.md`](../install-and-upgrade.md)
- Repositorio firmado y keyring: [`signing.md`](../signing.md)
- Configuración de ejemplo: [`etc/xpm.conf.example`](../../../etc/xpm.conf.example)
- Definición de comandos: [`crates/xpm/src/cli/`](../../../crates/xpm/src/cli),
  despacho: [`crates/xpm/src/commands/mod.rs`](../../../crates/xpm/src/commands/mod.rs)
