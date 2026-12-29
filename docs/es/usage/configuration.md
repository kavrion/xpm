# Configuración y mirrors

Volver al índice: [Uso](../usage.md) · English: [Configuration and mirrors](../../en/usage/configuration.md)

---

### Archivo de configuración y mirrors

Los repositorios predefinidos se definen en `/etc/xpm.conf` (TOML). Cada bloque `[[repo]]` es
un repositorio lógico, y su clave `server` es una lista ordenada de mirrors para ese mismo
repositorio:

```toml
[[repo]]
name = "core"
server = [
    "https://mirror.rackspace.com/archlinux/$repo/os/$arch",
    "https://geo.mirror.pkgbuild.com/$repo/os/$arch",
    "https://mirror.osbeck.com/archlinux/$repo/os/$arch",
]
sig_level = "required"
database_sig_level = "optional"
```

`$repo` y `$arch` se expanden al descargar. xpm prueba los mirrors en el orden indicado y usa el
primero que sirve la base de datos; las descargas de paquetes usan la misma lista. El orden es
de preferencia y failover, no una medición de latencia, así que pon primero el mirror más
confiable para tu red.

Reglas a tener en cuenta:

- Declara cada repositorio una sola vez. Dos bloques `[[repo]]` con el mismo `name` escriben el
  mismo archivo `<name>.db` y entran en conflicto; para agregar mirrors, amplía la lista
  `server` existente.
- `xpm repo add <NAME> <URL>` agrega un repositorio distinto (se guarda en
  `/etc/xpm.d/<name>.toml`), no agrega un mirror a uno existente, y se niega a sobrescribir un
  nombre ya presente.
- El orden de los repositorios es prioridad de paquetes: gana el primero que provee el paquete.
  Los repositorios testing y unstable deben ir antes que sus equivalentes estables para tener
  efecto; los staging son para trabajo de empaquetado.
- `/etc/xpm.conf` es un archivo de configuración plano y no pertenece a ningún paquete. Los
  cambios sobreviven reinicios y actualizaciones de paquetes. Reinstalar X regenera el archivo
  con el valor por defecto del instalador (`X_XPM_ARCH_MIRROR`, que usa
  `geo.mirror.pkgbuild.com`).
- Después de editar el archivo, ejecuta `sudo xpm sync --force`. `xpm clean` solo elimina
  paquetes cacheados; no reinicia las bases de datos de sync. Si un sync falla y queda una base
  vieja, los paquetes de esa base pueden devolver 404 hasta el próximo sync exitoso.

Cobertura de mirrors para los repositorios oficiales de Arch:

| Mirror | Repositorios | Notas |
|--------|--------------|-------|
| `https://mirror.rackspace.com/archlinux/$repo/os/$arch` | los 14 | Incluye `*-debug` |
| `https://geo.mirror.pkgbuild.com/$repo/os/$arch` | los 14 | GeoDNS oficial; la velocidad varía |
| `https://mirror.osbeck.com/archlinux/$repo/os/$arch` | todos menos `*-debug` | Debug devuelve 404 |

#### Copiar y pegar: X más todos los repositorios oficiales de Arch

El siguiente archivo es un `/etc/xpm.conf` completo. Mantiene primero el repositorio firmado
`[x]` y agrega todos los repositorios oficiales de Arch: estables, testing, staging, debug y
unstable. Los repositorios testing, staging y unstable cambian rápido, así que habilita solo
los bloques que necesites. El ejemplo sigue el layout de repositorios de x86_64; otras
arquitecturas usan los repositorios publicados para esa arquitectura.

```toml
[options]
root_dir = "/"
db_path = "/var/lib/xpm"
cache_dir = "/var/cache/xpm/pkg"
log_file = "/var/log/xpm.log"
gpg_dir = "/etc/xpm/gnupg"
sig_level = "required"
database_sig_level = "optional"
parallel_downloads = 10
# parallel_upgrade_extract = true   # extracción paralela opt-in de upgrades seguros
# scriptlet_mode = "auto"           # auto | skip | require
# shell_integration = false

[[repo]]
name = "x"
server = ["https://equislinux.github.io/x-repo/x/$arch"]
sig_level = "required"
database_sig_level = "required"

# Los repositorios testing y unstable deben ir antes que sus equivalentes
# estables para tener efecto: gana el primero que provee el paquete.
[[repo]]
name = "core-testing"
server = [
    "https://mirror.rackspace.com/archlinux/$repo/os/$arch",
    "https://geo.mirror.pkgbuild.com/$repo/os/$arch",
]
sig_level = "required"
database_sig_level = "optional"

[[repo]]
name = "extra-testing"
server = [
    "https://mirror.rackspace.com/archlinux/$repo/os/$arch",
    "https://geo.mirror.pkgbuild.com/$repo/os/$arch",
]
sig_level = "required"
database_sig_level = "optional"

[[repo]]
name = "multilib-testing"
server = [
    "https://mirror.rackspace.com/archlinux/$repo/os/$arch",
    "https://geo.mirror.pkgbuild.com/$repo/os/$arch",
]
sig_level = "required"
database_sig_level = "optional"

[[repo]]
name = "kde-unstable"
server = [
    "https://mirror.rackspace.com/archlinux/$repo/os/$arch",
    "https://geo.mirror.pkgbuild.com/$repo/os/$arch",
]
sig_level = "required"
database_sig_level = "optional"

[[repo]]
name = "gnome-unstable"
server = [
    "https://mirror.rackspace.com/archlinux/$repo/os/$arch",
    "https://geo.mirror.pkgbuild.com/$repo/os/$arch",
]
sig_level = "required"
database_sig_level = "optional"

[[repo]]
name = "core"
server = [
    "https://mirror.rackspace.com/archlinux/$repo/os/$arch",
    "https://geo.mirror.pkgbuild.com/$repo/os/$arch",
]
sig_level = "required"
database_sig_level = "optional"

[[repo]]
name = "extra"
server = [
    "https://mirror.rackspace.com/archlinux/$repo/os/$arch",
    "https://geo.mirror.pkgbuild.com/$repo/os/$arch",
]
sig_level = "required"
database_sig_level = "optional"

[[repo]]
name = "multilib"
server = [
    "https://mirror.rackspace.com/archlinux/$repo/os/$arch",
    "https://geo.mirror.pkgbuild.com/$repo/os/$arch",
]
sig_level = "required"
database_sig_level = "optional"

# Los repositorios staging se colocan después de los estables a propósito. Son
# para trabajo de empaquetado; muévelos antes de los estables solo si estás
# preparando paquetes.
[[repo]]
name = "core-staging"
server = [
    "https://mirror.rackspace.com/archlinux/$repo/os/$arch",
    "https://geo.mirror.pkgbuild.com/$repo/os/$arch",
]
sig_level = "required"
database_sig_level = "optional"

[[repo]]
name = "extra-staging"
server = [
    "https://mirror.rackspace.com/archlinux/$repo/os/$arch",
    "https://geo.mirror.pkgbuild.com/$repo/os/$arch",
]
sig_level = "required"
database_sig_level = "optional"

[[repo]]
name = "multilib-staging"
server = [
    "https://mirror.rackspace.com/archlinux/$repo/os/$arch",
    "https://geo.mirror.pkgbuild.com/$repo/os/$arch",
]
sig_level = "required"
database_sig_level = "optional"

# Los repositorios debug contienen paquetes con el sufijo -debug; su orden
# respecto de los demás no importa.
[[repo]]
name = "core-debug"
server = [
    "https://mirror.rackspace.com/archlinux/$repo/os/$arch",
    "https://geo.mirror.pkgbuild.com/$repo/os/$arch",
]
sig_level = "required"
database_sig_level = "optional"

[[repo]]
name = "extra-debug"
server = [
    "https://mirror.rackspace.com/archlinux/$repo/os/$arch",
    "https://geo.mirror.pkgbuild.com/$repo/os/$arch",
]
sig_level = "required"
database_sig_level = "optional"

[[repo]]
name = "multilib-debug"
server = [
    "https://mirror.rackspace.com/archlinux/$repo/os/$arch",
    "https://geo.mirror.pkgbuild.com/$repo/os/$arch",
]
sig_level = "required"
database_sig_level = "optional"
```

#### Variante: preferir osbeck (no disponible para `*-debug`)

`mirror.osbeck.com` es rápido desde muchas redes pero no replica los repositorios debug. Para
preferirlo, ponlo primero en todos los bloques excepto `core-debug`, `extra-debug` y
`multilib-debug`:

```toml
[[repo]]
name = "core"
server = [
    "https://mirror.osbeck.com/archlinux/$repo/os/$arch",
    "https://mirror.rackspace.com/archlinux/$repo/os/$arch",
    "https://geo.mirror.pkgbuild.com/$repo/os/$arch",
]
sig_level = "required"
database_sig_level = "optional"

[[repo]]
name = "core-debug"
server = [
    "https://mirror.rackspace.com/archlinux/$repo/os/$arch",
    "https://geo.mirror.pkgbuild.com/$repo/os/$arch",
]
sig_level = "required"
database_sig_level = "optional"
```

Repite el mismo patrón para el resto de los repositorios.
