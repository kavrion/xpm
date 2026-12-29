# Operaciones de paquetes

Volver al índice: [Referencia CLI](../cli.md) · English: [Operations](../../en/cli/operations.md)

---

## Flags globales

Estas flags se aceptan en cualquier subcomando.

| Flag | Corta | Valor | Descripción |
|------|-------|-------|-------------|
| `--config` | `-c` | `PATH` | Ruta al archivo de configuración (por defecto `/etc/xpm.conf`) |
| `--verbose` | `-v` | — | Aumenta la verbosidad (`-v`, `-vv`, `-vvv`) |
| `--no-confirm` | — | — | Omite confirmaciones (alias `--noconfirm`) |
| `--root` | `-r` | `PATH` | Root de instalación alternativo |
| `--sysroot` | — | `PATH` | Opera sobre un sistema invitado montado |
| `--dbpath` | `-b` | `PATH` | Directorio alternativo de bases de datos |
| `--cachedir` | — | `PATH` | Directorio alternativo de caché |
| `--no-color` | — | — | Desactiva la salida con color |
| `--no-alpm-hooks` | — | — | Omite los `.hook` ALPM estilo pacman en esta transacción |
| `--shell-integration` | — | — | Activa shims en `~/.local/bin` y edición de rc para roots no-root |
| `--no-shell-integration` | — | — | Desactiva la integración de shell (default) |
| `--scriptlets` | — | `MODE` | Política de scriptlets: `auto`, `skip` o `require` |
| `--noscriptlet` | — | — | Alias de `--scriptlets skip` |
| `--noprogressbar` | — | — | Desactiva el progreso (flag de compatibilidad oculta) |
| `--no-pacman-mirror` | — | — | No-op obsoleto y oculto |
| `--version` | `-V` | — | Imprime la versión de xpm |
| `--help` | `-h` | — | Imprime la ayuda |

---

## Comandos

### `sync` — Sincronizar bases de paquetes

Refresca las bases desde los repositorios configurados. `.db` es obligatoria y
`.files` es best-effort.

```bash
xpm sync [OPTIONS]
xpm Sy [OPTIONS]          # alias estilo pacman
```

| Flag | Corta | Descripción |
|------|-------|-------------|
| `--force` | `-f` | Ignora validadores ETag/If-Modified-Since y descarga ambas bases |

Comportamiento:

- `.db` y `.files` se descargan en paralelo desde el mismo mirror.
- El sync HTTP envía `If-None-Match`/`If-Modified-Since`. Un `304` solo se
  acepta si el archivo local coincide con el SHA-256 guardado al verificar.
- Los validadores están asociados al mirror que los emitió; cambiar de mirror
  fuerza una descarga completa.
- Un `.db` nuevo marca `.files` como stale. `upgrade` omite `.files` en su sync
  interno; `xpm file-db` lo refresca automáticamente.
- Un fallo de `.files` conserva la lista anterior y no falla el sync.

**Ejemplos:**

```bash
xpm sync                  # Sincronizar todas las bases
xpm sync --force          # Forzar refresh completo
xpm Sy -f                 # Igual, estilo pacman
```

---

### `install` — Instalar paquetes

Instala uno o más paquetes desde las bases sync. Las dependencias se resuelven
con el solver SAT. Los argumentos que apuntan a un archivo `.xp` o
`.pkg.tar.*` existente se instalan desde disco (`origin=local`) y pueden
mezclarse con nombres de repositorio (`name`, `name=version` o
`name>=version`).

```bash
xpm install <PACKAGES>... [OPTIONS]
xpm S <PACKAGES>... [OPTIONS]    # alias estilo pacman
```

| Flag | Corta | Descripción |
|------|-------|-------------|
| `--download-only` | `-w` | Descarga paquetes sin instalar |
| `--as-deps` | — | Marca los paquetes como dependencias |
| `--as-explicit` | — | Marca los paquetes como explícitos |
| `--needed` | — | Omite paquetes ya instalados en la misma versión |
| `--no-optional` | — | Flag de compatibilidad; las dependencias opcionales no se instalan automáticamente |
| `--print` | `-p` | Imprime el plan resuelto sin descargar ni instalar |
| `--overwrite` | — | Permite archivos en conflicto que casen con PATTERN (repetible, `!` niega) |
| `--ignoregroup` | — | Aceptado por compatibilidad pacman; solo lo aplica `xpm upgrade` |
| `--assume-installed` | — | Asume `PKG=VER` instalado durante la resolución |
| `--force` | — | Anula reglas `block` de la política de kernels en esta instalación (nunca `deny`) |

**Ejemplos:**

```bash
xpm install firefox               # Instalar un paquete
xpm install vim neovim tmux       # Instalar varios
xpm S -w linux linux-headers      # Solo descargar
xpm install --as-deps libfoo      # Instalar como dependencia
```

---

### `remove` — Eliminar paquetes

Elimina paquetes instalados del sistema.

```bash
xpm remove <PACKAGES>... [OPTIONS]
xpm R <PACKAGES>... [OPTIONS]    # alias estilo pacman
```

| Flag | Corta | Descripción |
|------|-------|-------------|
| `--recursive` | `-s` | Elimina dependencias no necesarias; repite (`-ss`) para incluir explícitas |
| `--nodeps` | `-d` | Ignora versiones de dependencias (`-d`) o todas las comprobaciones (`-dd`) |
| `--cascade` | — | Elimina paquetes que dependen de los objetivos (`-Rc`) |
| `--unneeded` | `-u` | Conserva objetivos aún requeridos por otro paquete (`-Ru`) |
| `--nosave` | `-n` | Elimina también archivos de configuración (purga) |
| `--force` | — | Elimina paquetes protegidos y anula reglas `protect` de la política (nunca `deny`) |

**Ejemplos:**

```bash
xpm remove firefox                # Eliminar un paquete
xpm R -s vim                      # Eliminar con dependencias no usadas
xpm remove -n --recursive pkg     # Purgar con dependencias
```

---

### `upgrade` — Actualización del sistema

Actualiza todos los paquetes instalados a la última versión.

```bash
xpm upgrade [OPTIONS]
xpm Su [OPTIONS]          # alias estilo pacman
```

| Flag | Corta | Descripción |
|------|-------|-------------|
| `--force` | — | Fuerza la reinstalación de paquetes ya al día y anula reglas `block` de la política |
| `--ignore` | — | Omite paquetes concretos (repetible) |
| `--print` | `-p` | Imprime el plan sin descargar ni instalar |
| `--download-only` | `-w` | Descarga sin confirmar la actualización |
| `--overwrite` | — | Permite archivos en conflicto que casen con PATTERN (repetible, `!` niega) |
| `--ignoregroup` | — | Omite upgrades de paquetes del GROUP (repetible) |
| `--assume-installed` | — | Asume `PKG=VER` instalado durante la resolución |

**Ejemplos:**

```bash
xpm upgrade                       # Actualización completa
xpm Su --ignore linux             # Actualizar omitiendo linux
xpm upgrade --ignore pkg1 --ignore pkg2
```

---

### `import-pacman` — Adoptar la base local de pacman

Importa los paquetes instalados desde la base local de pacman a la base local
de xpm. La base de pacman no se modifica.

```bash
xpm import-pacman [--from /var/lib/pacman/local] [--force]
```

| Flag | Descripción |
|------|-------------|
| `--from PATH` | Directorio local de pacman (por defecto `/var/lib/pacman/local`) |
| `--force` | Sobrescribe entradas ya existentes |

xpm nunca escribe la base local de pacman en operaciones normales.
`import-pacman` es una migración de una sola dirección; los hooks ALPM que
consultan `pacman -Q...` corren con un shim temporal respaldado por la base de
xpm.

---

### `check` — Verificar o reparar archivos instalados

Verifica los archivos instalados contra la base local, o reconstruye un
manifiesto `files` corrupto desde el `.MTREE` guardado. Reparar manifiestos no
toca los archivos instalados.

```bash
xpm check [--full] [PACKAGE...]
xpm check --repair [PACKAGE...]
xpm Qk [--full] [PACKAGE...]
```

| Flag | Descripción |
|------|-------------|
| `--full` | Verifica también hashes, modos y enlaces simbólicos del `.MTREE` |
| `--repair` | Reescribe los manifiestos `files` desde `.MTREE` (incompatible con `--full`) |

---

### `history` — Journal de transacciones

Muestra las transacciones registradas, la más nueva primero. Cada `install`,
`remove`, `upgrade` y `rollback` escribe una entrada JSON bajo
`<db_path>/journal/<epoch>-<pid>.json` antes de tocar el filesystem y la
finaliza como `ok`/`failed` tras el commit. Cada entrada de paquete guarda
`repo`/`sha256`/`source`, y las transacciones terminadas enlazan la generación
vigente al terminar (`generation`, mostrada como `gen:NNNN`; leída de
`<state>/current`, con override `X_GEN_STATE`). Los hooks
`pre-transaction.d`/`post-transaction.d` (default `/usr/lib/xpm/hooks`, override
`XPM_HOOKS_DIR`) corren alrededor con `XPM_ROOT_DIR`, `XPM_ACTION`,
`XPM_JOURNAL`, `XPM_PKG_NAMES` y `XPM_PKG_VERSIONS`; también corren los hooks
ALPM de `/usr/share/libalpm/hooks` y `/etc/pacman.d/hooks`. Ver
[`generations.md`](../generations.md).

```bash
xpm history [OPTIONS]
```

| Flag | Descripción |
|------|-------------|
| `--json` | Emite un objeto JSON por transacción (consumo por máquinas) |

**Ejemplos:**

```bash
xpm history                # Resumen humano (timestamps ISO-8601)
xpm history --json         # Una línea JSON por transacción
```

Las transacciones que quedan en estado `running` (por ejemplo tras un crash)
permanecen en el journal como evidencia. El siguiente
`install`/`upgrade`/`remove`/`rollback` las reconcilia antes de hacer nada:
la metadata del paquete se reconstruye desde el paquete cacheado y el journal
se finaliza como `recovered` (o `failed` si el paquete ya no está en caché).
`rollback` sigue encargándose del revert a nivel de paquete y la capa de
generaciones (`x gen rollback`) del sistema completo.

---

### `rollback` — Deshacer la última transacción

Calcula la inversa de la transacción correcta más reciente y la reaplica usando
la caché local: los installs se deshacen con removes; los removes y upgrades
con reinstalls de las versiones antiguas registradas
(`<cache_dir>/name-version-*.{xp,pkg.tar.zst}`). Si falta algún paquete en
caché, el plan aborta **antes** de cambiar nada e indica
`xpm install name=version`. Solo a nivel de paquete: la recuperación completa
del sistema sigue siendo `x gen rollback`.

```bash
xpm rollback [OPTIONS]
```

| Flag | Descripción |
|------|-------------|
| `--last` | Deshace la transacción correcta más reciente (default) |
| `--journal <ID>` | Deshace un journal concreto (ver `xpm history`) |
| `--dry-run` | Imprime el plan inverso sin cambiar nada |

**Ejemplos:**

```bash
xpm rollback --dry-run            # Ver qué se desharía
xpm rollback --last               # Deshacer la última transacción
xpm rollback --journal 1727900000-1234
```

---

### `diff` — Comparar contra una generación

Compara la base local viva contra el `packages.tsv` de una generación
(`<state>/generations/<id>/packages.tsv`) y reporta paquetes añadidos,
eliminados y cambiados. Usa `current` para la generación por defecto leída de
`<state>/current`. El directorio de estado es `<root>/var/lib/x` salvo override
`X_GEN_STATE`; un estado ilegible solo de root produce un error claro.

```bash
xpm diff <GENERATION> [OPTIONS]
```

| Flag | Descripción |
|------|-------------|
| `--json` | Emite el diff como un único objeto JSON |

**Ejemplos:**

```bash
xpm diff 0003
xpm diff current --json
```
