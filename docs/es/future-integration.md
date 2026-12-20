# xpm — Notas de integración

Cómo encaja `xpm` en el flujo de la distribución X (Kavrion), notas de
integración actuales y qué interfaces conviene mantener estables.

---

## Dónde está xpm hoy

`xpm` está **conectado de extremo a extremo**:

- El resolver SAT corre dentro de `install` y `upgrade`: cierre de
  dependencias, orden de dependencias, requisitos `name=version` y `provides`
  sin versión.
- La instalación de `.xp` locales, la eliminación y las actualizaciones con
  dependencias funcionan sobre el mismo motor de transacciones.
- El endpoint nativo (`https://equislinux.github.io/x-repo/x/$arch`, separado
  del endpoint pacman en `/repo/x86_64`) está publicado y validado con
  `xpm sync/search/deps/install`.
- El sync de repositorios soporta peticiones condicionales (ETag/304 con
  validación SHA-256 local), descargas paralelas de `.db`/`.files` y refresco
  de `.files` stale.
- Los installs y upgrades seguros pueden extraerse en paralelo; la verificación
  de firmas usa el keyring nativo de xpm (`/etc/xpm/gnupg`) con el keyring de
  Arch (`/etc/pacman.d/gnupg`, `arch_keyring_dir`) como trust store adicional,
  y una caché para artefactos sin cambios.
- El flujo de instalación activo es online: los sistemas se instalan con `xpm`
  desde el endpoint nativo `.xp`, y `xpm-aur` construye paquetes AUR mediante
  los chroots limpios de `xpm build` y tramita las transacciones por `xpm`. El
  repositorio `[x]` compatible con pacman sigue disponible como canal de
  compatibilidad.

## Endurecimiento de producción pendiente

El canal nativo `.xp` es la vía de instalación activa. Trabajo de producción
pendiente:

1. **Hitos de producción** (Fases 8 y 9 de la ROADMAP del repo): los tests de
   escala sobre repositorios grandes ya están en suite; el benchmark directo
   contra pacman necesita root y queda manual. Restan: fuzzing, auditoría de
   errores (descargas parciales, paquetes corruptos, disco lleno) y objetivos
   post-v1.0 (bindings Python, i18n, TUI, selección de mirrors, caché
   configurable).

Los bloqueos seguidos anteriormente del resolvedor (`gcc-libs`) y de extracción
de hardlinks están resueltos y cubiertos por tests de regresión.

## Integración con xpkg

`xpm` y `xpkg` son binarios complementarios que comparten el formato de paquete:

| Herramienta | Rol | Analogía |
|------|------|---------|
| `xpm` | Gestor de paquetes — instalar, eliminar, actualizar, resolver dependencias | `pacman` |
| `xpkg` | Constructor de paquetes — compilar, empaquetar, lint, gestionar repos | `makepkg` + `repo-add` + `namcap` |

Ciclo de vida: receta (XBUILD/PKGBUILD) → `xpkg build` → paquete `.xp` → base
del repositorio → hosting estático → `xpm sync` → `xpm install`/`upgrade`
(verificar firma, extraer, ejecutar `.INSTALL`, registrar localmente). xpkg
también puede emitir una base ALPM estándar; xpm lee tanto campos estándar
como extendidos de xpkg (`FILENAME`, `SHA256SUM`, `URL`), manteniendo
compatibilidad con repositorios Arch. La integración del helper AUR vive fuera
de `xpkg`, en `xpm-aur`, que construye mediante los chroots limpios de
`xpm build` e instala con `xpm`.

## Interfaces que conviene mantener estables

- **Formato de paquete**: `.xp` == estructura ALPM `.pkg.tar.zst` (tar.zst con
  `.PKGINFO`, `.BUILDINFO`, `.MTREE`, `.INSTALL` opcional). La versión del
  formato es implícita en `.PKGINFO`; ambas herramientas deben moverse en
  lockstep.
- **Layout del repositorio**: endpoint `<server>/<repo>.db` (+ `.files`), árbol
  nativo en `https://equislinux.github.io/x-repo/x/$arch`, firmas detached
  `.sig`, keyring `trustedkeys.gpg`.
- **Configuración**: `/etc/xpm.conf` (TOML), repos de usuario en `/etc/xpm.d/`,
  variables `$repo`/`$arch`, semántica de `sig_level`.
- **Trust stores**: keyring nativo de xpm `/etc/xpm/gnupg` con el keyring de
  Arch `/etc/pacman.d/gnupg` (`arch_keyring_dir`) como trust store adicional.
  Los certificados públicos de Arch se exportan e importan al home del keyring
  de xpm en `sync`/transacciones; las claves privadas nunca se copian y la
  verificación recurre a ambos keyrings si la rotación no puede escribir. La
  base local de pacman sigue siendo un opt-in explícito de compatibilidad.
- **Base local**: `/var/lib/xpm/local/<pkg>/` con `version`, `reason`, `origin`,
  `files`, `depends` y `provides`; bases de sync en `/var/lib/xpm/sync/`.
- **Contrato de scriptlets**: funciones de shell de `.INSTALL` ejecutadas con
  `/bin/sh` y `XPM_ROOT_DIR`, `XPM_PKG_NAME`, `XPM_PKG_VERSION`.

## Ver también

- Roadmap del repo: `../../ROADMAP.md`
- Integración xpm/xpkg: [`integration.md`](integration.md)
- Arquitectura del resolver: [`resolver.md`](resolver.md)
