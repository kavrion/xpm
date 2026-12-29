# Configuración y compatibilidad

Volver al índice: [Referencia CLI](../cli.md) · English: [Configuration and compatibility](../../en/cli/configuration.md)

---

## Configuración

`/etc/xpm.conf` es TOML. El ejemplo completo está en
[`etc/xpm.conf.example`](../../../etc/xpm.conf.example).

| Opción | Default | Descripción |
|--------|---------|-------------|
| `root_dir` | `/` | Root de instalación |
| `db_path` | `/var/lib/xpm/` | Bases local y sync |
| `cache_dir` | `/var/cache/xpm/pkg/` | Caché de paquetes |
| `log_file` | `/var/log/xpm.log` | Log de transacciones |
| `gpg_dir` | `/etc/xpm/gnupg/` | Directorio del keyring |
| `hold_pkg` | `[]` | Paquetes que nunca se actualizan |
| `ignore_pkg` | `[]` | Paquetes omitidos en upgrades |
| `ignore_group` | `[]` | Grupos omitidos en upgrades |
| `architecture` | autodetectada | Arquitectura destino |
| `sig_level` | `required` | Firmas de paquete: `required` / `optional` / `never` |
| `database_sig_level` | hereda de `sig_level` (por defecto `required`) | Firmas de bases |
| `color` | `true` | Salida con color |
| `parallel_downloads` | `10` | Descargas concurrentes |
| `parallel_upgrade_extract` | `false` | Extracción paralela opt-in de upgrades seguros |
| `check_space` | `true` | Comprueba espacio libre |
| `alpm_hooks` | `false` | Ejecuta hooks ALPM estilo pacman (opt-in) |
| `shell_integration` | `false` | Crea shims en `~/.local/bin` para roots no-root |
| `scriptlet_mode` | `auto` | Scriptlets: `auto` / `skip` / `require` |

Cada bloque `[[repo]]` acepta `name`, una lista ordenada `server` (se expanden
`$repo` y `$arch`) y overrides opcionales `sig_level` / `database_sig_level`.
Gana el primer repositorio que provee el paquete; el orden de mirrors dentro
de un repositorio es preferencia/fallback.

---

## Matriz de compatibilidad con pacman

xpm acepta los nombres nativos y los aliases cortos estilo pacman. La matriz
cubre los mapeos principales; ver `xpm --help` para la lista completa.

| Comando xpm | Equivalente pacman | Notas |
|-------------|--------------------|-------|
| `xpm sync` / `xpm Sy` | `pacman -Sy` | Sincronizar bases |
| `xpm install <pkg>` / `xpm S` | `pacman -S` | Instalar paquetes |
| `xpm install --needed` | `pacman -S --needed` | Omitir paquetes al día |
| `xpm install -w` | `pacman -Sw` | Solo descargar |
| `xpm upgrade` / `xpm Su` | `pacman -Su` | Actualizar instalados |
| `xpm upgrade -w` | `pacman -Suw` | Solo descargar upgrades |
| `xpm remove` / `xpm R` | `pacman -R` | Eliminar paquetes |
| `xpm remove -s` | `pacman -Rs` | Eliminar dependencias no usadas |
| `xpm remove --cascade` | `pacman -Rc` | Eliminar paquetes dependientes |
| `xpm remove -u` | `pacman -Ru` | Conservar objetivos aún requeridos |
| `xpm remove -n` | `pacman -Rn` | Purgar archivos de configuración |
| `xpm import-pacman` | migración `pacman -Q` | Importación local de una dirección |
| `xpm check` / `xpm Qk` | `pacman -Qk` | Verificar archivos instalados |
| `xpm check --full` | `pacman -Qkk` | Verificar hashes, modos y enlaces |
| `xpm check --repair` | — | Reconstruir manifiestos `files` corruptos |
| `xpm mark` / `xpm D` | `pacman -D` | Cambiar razón de instalación |
| `xpm deptest` / `xpm T` | `pacman -T` | Probar dependencias |
| `xpm file-db` / `xpm -F` | `pacman -F` | Consultar bases de archivos |
| `xpm list` / `xpm -Sl` | `pacman -Sl` | Listar paquetes sync |
| `xpm groups` / `xpm -Sg` | `pacman -Sg` | Listar grupos |
| `xpm clean` / `xpm -Sc` | `pacman -Sc` | Eliminar caché no instalada |
| `xpm clean --all` / `xpm -Scc` | `pacman -Scc` | Eliminar toda la caché |
| `xpm query` / `xpm Q` | `pacman -Q` | Consultar base local |
| `xpm query -e` | `pacman -Qe` | Paquetes explícitos |
| `xpm query -d` | `pacman -Qd` | Paquetes dependencia |
| `xpm query -u` | `pacman -Qu` | Paquetes actualizables |
| `xpm query --owner PATH` | `pacman -Qo` | Propietario de una ruta |
| `xpm query --foreign` | `pacman -Qm` | Paquetes foreign |
| `xpm query --native` | `pacman -Qn` | Paquetes nativos |
| `xpm query --file PATH` | `pacman -Qp` | Consultar archivo de paquete |
| `xpm query --changelog` | `pacman -Qc` | Changelog instalado |
| `xpm query --unrequired` | `pacman -Qt` | Paquetes no requeridos |
| `xpm query --orphans` | `pacman -Qdt` | Paquetes huérfanos |
| `xpm search` / `xpm Ss` | `pacman -Ss` | Buscar en sync |
| `xpm info` / `xpm Si` | `pacman -Si` | Información de paquete |
| `xpm files` / `xpm Ql` | `pacman -Ql` | Listar archivos |

Comandos solo de xpm sin equivalente directo en pacman: `build`, `bootstrap`,
`history`, `rollback`, `diff` y `usage`. `xpm build`/`bootstrap` son puntos de
entrada de build y bootstrap; `repo` gestiona repositorios de xpm.

El manejo de configuración sigue a pacman: las entradas `backup` de `.PKGINFO`
reciben `.pacnew` al instalar/actualizar y `.pacsave` al eliminar (`--nosave`
desactiva esto último).

---

## Barras de progreso

El progreso se renderiza por fase, nunca como una línea combinada
`download | verify | extract`:

| Fase | Relleno | Ejemplo |
|------|---------|---------|
| Descargas (por paquete y agregadas) | `x` | `[xxxxxxxxxx----------]` |
| Verificación | `/` | `Verifying signatures [//////////----------]` |
| Install/upgrade | `/` | `Installing packages [//////////----------]` |
| Eliminación | `/` | `Removing packages [//////////----------]` |
| xpm-aur sync/resolve | `x` | `[xxxxxxxxxx----------]` |
| xpm-aur checkout/build/install | `/` | `[//////////----------]` |

`--noprogressbar` (compatible con pacman) y `XPM_NO_PROGRESS=1` desactivan el
renderizado.

## Variables de entorno

| Variable | Descripción |
|----------|-------------|
| `XPM_KAVRION` | `1` fuerza el modo Kavrion, `0` lo desactiva; sin definir usa la detección por root/perfil |
| `XPM_KERNEL_POLICY` | Fichero de política explícito; definirlo activa el modo Kavrion |
| `XPM_KERNEL_POLICY_DIR` | Directorio de overrides de la política activa (default `<root>/etc/kavrion/kernel-policy.d`) |
| `XPM_KAVRION_PROFILE` | Override del perfil activo; definirlo activa el modo Kavrion |
| `XPM_HOOKS_DIR` | Override del root de hooks de transacción (default `/usr/lib/xpm/hooks`) |
| `XPM_ALPM_HOOKS_DIRS` | Directorios `.hook` ALPM separados por `:` (default `/usr/share/libalpm/hooks:/etc/pacman.d/hooks`) |
| `XPM_PACMAN_SHIM` | `0` desactiva el shim temporal de consultas pacman usado por hooks ALPM |
| `XPM_ALPM_HOOKS_NO_CHROOT` | `1` ejecuta hooks ALPM sin chroot a `--root` |
| `XPM_EXTRACT_WORKERS` | Override del límite de workers de extracción (default `min(CPUs disponibles, 8)`) |
| `XPM_BUILD_JOBS` | Entero positivo que anula los jobs de build del chroot limpio (`xpm build --chroot`); si no, `1` con menos de 10 GiB de RAM, `min(CPUs, 4)` con menos de 16 GiB y `min(CPUs, 8)` en el resto |
| `XPM_NO_PROGRESS` | Desactiva el progreso (`1`) |
| `X_GEN_STATE` | Directorio de estado de generaciones (default `<root>/var/lib/x`) usado por `history`/`diff` |
| `RUST_LOG` | Nivel de logging (por ejemplo `debug`, `trace`) |
| `http_proxy` / `https_proxy` / `no_proxy` | Proxy del cliente HTTP |

`XPM_CONFIG`, `XPM_CACHE_DIR` y `NO_COLOR` no los lee xpm actualmente; usa
`--config`, `--cachedir` y `--no-color`.

---

## Códigos de salida

| Código | Descripción |
|--------|-------------|
| `0` | Éxito |
| `1` | Fallo de runtime (no encontrado, resolver/conflicto, firma, transacción, check, etc.) |
| `2` | Argumentos o uso del CLI inválidos (clap) |

xpm actualmente emite `0`, `1` y `2`; cualquier otro código debe tratarse como
fallo.

---

## Ver también

- [Índice de documentación](../README.md)
- [Guía de uso](../usage.md) / [Usage (English)](../../en/usage.md)
- [Arquitectura](../architecture.md) / [Architecture (English)](../../en/architecture.md)
- [Configuración de ejemplo](../../../etc/xpm.conf.example)
- [Destinos de fetch](../fetch-targets.md)
- [ROADMAP](../../../ROADMAP.md)
