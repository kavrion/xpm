# Build, bootstrap y Kavrion

Volver al índice: [Referencia CLI](../cli.md) · English: [Build, bootstrap and Kavrion](../../en/cli/build-kavrion.md)

---

### `build` — Construir paquetes desde fuentes

Construye un paquete fuente con `makepkg` a través de `xpm-makepkg` y recoge
los artefactos.

```bash
xpm build [DIR] [OPTIONS] [-- MAKEPKG_ARGS...]
```

`DIR` es un directorio que contiene `PKGBUILD` (default: `.`).

| Flag | Valor | Descripción |
|------|-------|-------------|
| `--pkgdest` | `PATH` | Directorio de salida (default `<DIR>/.xpm-packages`) |
| `--srcdest` | `PATH` | Caché de fuentes de makepkg |
| `--builddir` | `PATH` | Directorio de build de makepkg |
| `--nocheck` | — | Omite la función `check()` |
| `--clean` | — | Borra paquetes existentes de `--pkgdest` antes de construir |
| `--chroot` | — | Construye en un chroot limpio |
| `--chroot-dir` | `PATH` | Directorio de plantilla compartida (default `/var/lib/archbuild/xpm-aur`) |
| `--chroot-install` | `PKG` | Instala un paquete oficial en el chroot (repetible) |
| `--nodeps` | — | Pasa `--nodeps` a makepkg; instala las dependencias tú mismo |
| `--chroot-refresh` | — | Fuerza un refresh de la plantilla |
| `--chroot-ttl` | `DAYS` | Antigüedad máxima de la plantilla (default 7; 0 = cada build) |
| `--preinstall` | `PKG` | Instala un paquete local en el chroot (repetible) |
| `--install` | — | Instala los paquetes construidos con xpm |
| `--as-deps` / `--as-explicit` | — | Razón de instalación para `--install` |
| `--json` | `PATH` | Escribe el resultado del build como JSON |
| `--` | | Pasa los argumentos restantes a makepkg |

Los builds en chroot limpio (`--chroot`) eligen el número de jobs de build
según la memoria disponible: un entero positivo en `XPM_BUILD_JOBS` anula la
heurística; en caso contrario son `1` cuando `MemTotal` está por debajo de
10 GiB, `min(CPUs, 4)` por debajo de 16 GiB y `min(CPUs, 8)` en el resto. El
valor se exporta a makepkg como `MAKEFLAGS=-j<jobs>`, `CARGO_BUILD_JOBS` y
`CMAKE_BUILD_PARALLEL_LEVEL`. Aplica a los chroots limpios de
`xpm build --chroot`/`xpm-makepkg`, no a ejecuciones directas de `makepkg` sin
chroot.

**Ejemplos:**

```bash
xpm build .
xpm build ./pkg --chroot --install
xpm build --json result.json -- --skippgpcheck
```

---

### `bootstrap` — Preparar un root vacío

Instala el sistema base en el root configurado sin pacman ni pacstrap. Primero
se preparan el filesystem, `/bin/bash` y el keyring; el resto de paquetes se
instalan con el motor de transacciones normal.

```bash
xpm bootstrap [PACKAGES]...
```

`PACKAGES` usa `base-devel` por defecto. El root destino sale de `--root` o de
`root_dir` en la configuración.

**Ejemplos:**

```bash
xpm --root /mnt bootstrap
xpm --root /mnt bootstrap base linux linux-firmware
```

---

### `kavrion` — Política, perfiles y módulos de Kavrion

Consulta la política de kernels Kavrion, el perfil activo, el proveedor de
`linux` y los módulos KMA instalados. Todos los comandos respetan `--root` y
las rutas de configuración. Solo `profile` y `modules index` modifican el
sistema.

La integración Kavrion es opt-in: un xpm genérico no carga la política, no
filtra candidatos, no bloquea `linux`, no omite scriptlets/hooks ni ejecuta
acciones Kavrion. El modo se activa con `XPM_KAVRION=1`, definiendo
`XPM_KERNEL_POLICY`/`XPM_KAVRION_PROFILE`, con `<root>/etc/kavrion/profile` o
con `<root>/usr/share/kavrion/kernel-policy/policy.toml`; `XPM_KAVRION=0` lo
desactiva explícitamente. Los comandos siguientes siguen disponibles como
diagnóstico cuando está desactivado, y `status` muestra `enabled`/`activation`.

```bash
xpm kavrion status [--json]
xpm kavrion profile [NAME] [--dry-run] [--json]
xpm kavrion policy [show|check|rules] [--json]
xpm kavrion modules [list|index|check] [--json]
xpm kavrion providers [--json]
```

| Subcomando | Descripción |
|------------|-------------|
| `status` | `enabled`/`activation`, perfil activo, ruta/estado de la política, proveedor, módulos y paquetes protegidos |
| `profile` | Consulta, simulación o cambio atómico de `<root>/etc/kavrion/profile`; valida el nombre contra la política |
| `policy` | `show` (por defecto), `check` (sale con 1 si la política no valida) o `rules` |
| `modules` | `list` (por defecto), `index` (`modules.dep` atómico e idempotente) o `check` (metadata, kernel y ABI) |
| `providers` | Mapeo `linux` -> proveedor y kernels/patrones bloqueados |

```bash
xpm kavrion status
xpm kavrion profile arch-compat --dry-run
xpm kavrion policy check
xpm kavrion modules check --json
xpm kavrion modules index
xpm kavrion providers --json
```

Los paquetes de módulo instalan `<kernel>/<name>.kmod` y
`<kernel>/<name>.toml` bajo `/usr/lib/kavrion/modules`. El índice escribe una
línea estable por módulo: `name<TAB>version<TAB>kernel<TAB>kernel/name.kmod`.
Consulta [Integración con Kavrion](../kavrion-integration.md) para el esquema de
metadatos, la validación y el diagnóstico de `linux` versionado.
