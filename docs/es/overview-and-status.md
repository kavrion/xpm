# xpm — Resumen y estado

Este documento describe qué es `xpm`, dónde se sitúa dentro del ecosistema X y
su estado actual en el toolchain. Se basa en el contenido del repositorio tal y
como está hoy (README.md, ROADMAP.md, código, tests, docs/), no en un estado
futuro deseado.

---

## Qué es xpm

`xpm` es un gestor de paquetes moderno y de alto rendimiento, escrito en Rust
puro para la distribución X. Está diseñado como reemplazo nativo en Rust de
`pacman` y `libalpm`:

- Formato de paquete nativo `.xp` (X Package, un archivo `tar.zst`) con
  metadata `.PKGINFO`, `.BUILDINFO` y `.MTREE`.
- Compatibilidad con paquetes `.pkg.tar.zst` de Arch Linux y bases de
  repositorio estilo ALPM (`.db` / `.files`).
- Resolución de dependencias con SAT, impulsada por el crate `resolvo`.
- Archivo de configuración TOML en `/etc/xpm.conf`.
- Verificación de firmas detached OpenPGP con `sig_level` configurable
  (`required` / `optional` / `never`).
- Gestión de repositorios con repos predefinidos y repos de usuario en
  `/etc/xpm.d/`.

El proyecto pertenece a la organización `kavrion`. Los paquetes los
construye la herramienta compañera `xpkg` (repo `kavrion/xpkg`); `xpm`
consume lo que `xpkg` produce.

## Qué hace

| Área | Función |
|---|---|
| Paquetes | `sync`, `install`, `upgrade`, `remove`, `build`, `bootstrap`; paquetes `.xp` locales y de Arch; resolución de dependencias SAT. |
| Repositorios | Bases `.db`/`.files` de Arch, múltiples mirrors, sync condicional (ETag/304) y el endpoint nativo `.xp` alojado en GitHub. |
| Verificación | Firmas detached OpenPGP para paquetes y bases, `sig_level` por repositorio, trust stores nativo y de Arch y caché de verificación para artefactos sin cambios. |
| Compatibilidad | Alias estilo pacman, comandos `query`/`check`/`file-db` y `check --repair` para manifiestos locales corruptos. |
| Rendimiento | Descargas, comprobaciones de firma, parsing de metadata y extracción en paralelo; extracción regular amortiguada con `BufWriter` de 1 MiB (evita fragmentación y amplificación de escrituras en ext4-ro); jobs de build por memoria en chroot limpio (override `XPM_BUILD_JOBS`); reutilización de caché; extracción paralela opt-in de upgrades seguros. |

## Dónde se sitúa xpm

Los componentes actuales viven en repositorios de GitHub bajo `kavrion`
(`repos/kernel` es composición fina, los servicios están en `repos/services`,
el ABI neutral en `repos/abi` y la capa Linux en `repos/abi-linux`). El
endpoint configurado por defecto en el código apunta al host histórico
`equislinux.github.io/x-repo/x/$arch`.

| Componente | Repo | Rol |
|------------|------|-----|
| `xpm` | `kavrion/xpm` | Gestor de paquetes Rust (este repo) |
| `xpkg` | `kavrion/xpkg` | Herramienta de empaquetado Rust (builder) |
| `xpm-aur` | `kavrion/xpm-aur` | Helper AUR que usa xpm como backend de transacciones |
| `packaging` | `kavrion/packaging` | Payload de aprovisionamiento, CLI `x`, instalador e initramfs |
| `mkxiso` | `kavrion/mkxiso` | Generador oficial de ISO live de X (Kavrion) |

## Estado actual

`xpm` está conectado de extremo a extremo y el endpoint nativo `.xp` que sirve
está vivo:

- El resolver SAT corre dentro de `install` y `upgrade`: cierre de
  dependencias, orden de dependencias, requisitos `name=version` y `provides`
  sin versión.
- La instalación de `.xp` locales, la eliminación de paquetes y las
  actualizaciones con dependencias funcionan sobre el mismo motor de
  transacciones; `sync`/`search` leen las bases local y de sync.
- El endpoint en `https://equislinux.github.io/x-repo/x/$arch` (construido por
  `scripts/build-xp.sh` de `x-repo`, separado del endpoint pacman en
  `/repo/x86_64`) se validó con `xpm sync/search/deps/install` contra la URL
  publicada.
- El flujo de instalación activo es online: `xpm` es el gestor de paquetes
  nativo, `xpm-aur` construye paquetes AUR mediante los chroots limpios de
  `xpm build` y tramita todas las transacciones por xpm, y el endpoint nativo
  `.xp` lo consume xpm. El repositorio `[x]` compatible con pacman sigue
  disponible como canal de compatibilidad.

Los bloqueos seguidos anteriormente están resueltos y cubiertos por tests de
regresión:

1. El manejo de self-conflicts/`provides` del resolvedor (incluido el caso
   `gcc-libs`) está cubierto por tests del resolvedor y de depcheck; un paquete
   ya no entra en conflicto consigo mismo.
2. La extracción de hardlinks sustituye destinos existentes que no sean
   directorios; cubierto por el test de extracción
   `hardlink_replaces_an_existing_target`.

## Roadmap interno e hitos

`xpm` mantiene su propia ROADMAP.md con fases 0-10. Lo más relevante:

- Fases 0-1 completas: scaffolding, CLI completa (sync/install/build/bootstrap/remove/upgrade/query/check/etc.) y configuración TOML.
- Fase 2 (puente FFI de libalpm) omitida por diseño — el proyecto fue directo a
  Rust nativo para evitar dependencias C.
- Fase 3 completa: resolver SAT con `resolvo`, comparación de versiones
  `vercmp` de ALPM, parseo de dependencias, manejo de conflictos, tests de
  integración.
- Fase 4 completa: lectores `.xp` / `.pkg.tar.zst`, parsers de metadata,
  extracción de archivos y validación de integridad post-instalación.
- Fase 5 mayormente completa: parseo de `.db` / `.files` de ALPM, base local
  bajo `/var/lib/xpm/local/`, sync remoto con descargas HTTP, backend de GitHub
  Pages, sustitución de variables en URLs, sync condicional (ETag/304 con
  validación SHA local) y refresco de `.files` stale.
- Fase 10, pista de seguridad: verificación de `.db.sig` y `.sig` de paquetes
  más carga de keyring.

La convención de versiones del roadmap del repo es:

| Versión  | Hito |
|----------|-----------|
| `v0.1.0` | Fases 0-1 completas (CLI funcional con configuración) |
| `v0.2.0` | Fase 2 omitida (sin dependencia de libalpm) |
| `v0.5.0` | Fases 3-5 completas (motor nativo operativo) |
| `v0.8.0` | Fases 6-7 completas (seguridad + transacciones) |
| `v1.0.0` | Fase 8 completa (con benchmarks, testeado, listo para producción) |

El `Cargo.toml` declara actualmente la versión `0.1.1`.

## Sobre el estado de los comandos

No todos los subcomandos están totalmente cableados al motor. De
`crates/xpm/src/commands/`:

- `sync`, `install`, `build`, `bootstrap`, `remove`, `upgrade`, `repo` y
  `clean` despachan a lógica real de transacciones/descargas/build.
- `install` corre el resolver SAT sobre las bases de sync: cierre de
  dependencias, orden de dependencias, requisitos `name=version` y `provides`
  sin versión.
- `query` (incluidos `--orphans`, `--owner`, `--foreign` y `--native`),
  `search`, `info`, `files`, `groups`, `list` y `file-db` leen las bases local
  y de sync.
- `check` verifica archivos instalados (`--full` hashes/modos) y repara
  manifiestos `files` corruptos desde `.MTREE` con `--repair`.
- `mark` cambia la razón de instalación y `deptest` prueba especificaciones de
  dependencias.
- `history` enlaza cada transacción con la generación que produjo (`gen:NNNN`),
  `diff <generation>` compara la base viva contra el `packages.tsv` de una
  generación, y `rollback --last` reproduce la inversa de la última transacción
  exitosa desde la caché de paquetes (`--dry-run` soportado).
- El manejo de `.pacnew`/`.pacsave` sigue las entradas `backup` de `.PKGINFO`:
  los archivos de configuración modificados nunca se sobrescriben en silencio
  y sobreviven a las eliminaciones salvo `--nosave`.
- Los hooks ALPM estilo pacman (`/usr/share/libalpm/hooks`,
  `/etc/pacman.d/hooks`) corren alrededor de cada transacción, así que los
  hooks de generaciones de la distro funcionan también bajo xpm.
- Los installs se extraen en paralelo; los upgrades seguros se unen al lote
  solo con `parallel_upgrade_extract = true`. Los builds en chroot limpio eligen
  jobs según la memoria del host (override `XPM_BUILD_JOBS`). Las firmas usan el
  keyring nativo de xpm (`/etc/xpm/gnupg`) con el keyring de Arch
  (`/etc/pacman.d/gnupg`, `arch_keyring_dir`) como trust store adicional, y una
  caché para artefactos sin cambios.

Ver [Usage](usage.md) para la referencia completa y [Architecture](architecture.md)
para los detalles de implementación.
