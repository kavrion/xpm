# Consulta y bases de datos

Volver al índice: [Referencia CLI](../cli.md) · English: [Query and databases](../../en/cli/query-db.md)

---

### `query` — Consultar la base local

Consulta la base local de paquetes instalados.

```bash
xpm query [FILTER] [OPTIONS]
xpm Q [FILTER] [OPTIONS]         # alias estilo pacman
```

| Flag | Corta | Descripción |
|------|-------|-------------|
| `--format` | — | Formato de salida: `plain` (default) o `tsv` |
| `--explicit` | `-e` | Solo paquetes instalados explícitamente |
| `--deps` | `-d` | Solo paquetes instalados como dependencias |
| `--search` | — | Trata `FILTER` como subcadena en vez de nombre exacto |
| `--quiet` | `-q` | Imprime solo nombres de paquete |
| `--owner` | — | Encuentra el paquete instalado propietario de `PATH` |
| `--foreign` | `-m` | Paquetes ausentes de todas las bases sync configuradas |
| `--native` | `-n` | Paquetes presentes en alguna base sync |
| `--file` | — | Consulta un archivo de paquete en vez de la base local |
| `--changelog` | — | Muestra el changelog guardado de un paquete instalado |
| `--unrequired` | — | Paquetes que ningún otro instalado requiere directamente |
| `--orphans` | `-t` | Paquetes huérfanos (ya no requeridos) |
| `--upgrades` | `-u` | Paquetes con actualizaciones disponibles |

**Argumento posicional:**

| Argumento | Descripción |
|-----------|-------------|
| `FILTER` | Filtro opcional por nombre (exacto por defecto) |

**Ejemplos:**

```bash
xpm query                         # Listar todos los instalados
xpm Q -e                          # Solo explícitos
xpm query --orphans               # Buscar huérfanos
xpm Q -u                          # Listar actualizables
xpm query vim                     # Filtrar por nombre
```

---

### `search` — Buscar paquetes

Busca paquetes en las bases sync o local.

```bash
xpm search <QUERY> [OPTIONS]
xpm Ss <QUERY> [OPTIONS]         # alias estilo pacman
```

| Flag | Corta | Descripción |
|------|-------|-------------|
| `--local` | `-l` | Busca en la base local en vez de sync |

**Ejemplos:**

```bash
xpm search firefox                # Buscar en sync
xpm Ss "text editor"              # Buscar por descripción
xpm search --local vim            # Buscar instalados
```

---

### `info` — Información de paquete

Muestra información detallada de un paquete instalado: nombre, versión, razón
de instalación (`explicit`/`dep`) y repositorio de origen. Cuando la base sync
está disponible, añade descripción y dependencias del repositorio (gana el de
mayor prioridad, mismo orden que `xpm query --upgrades`). Para paquetes no
instalados muestra solo la entrada sync.

```bash
xpm info <PACKAGE> [OPTIONS]
xpm Si <PACKAGE> [OPTIONS]       # alias estilo pacman
```

| Flag | Corta | Descripción |
|------|-------|-------------|
| `--local` | `-l` | Consulta solo la base local (sin enriquecer con sync) |

**Ejemplos:**

```bash
xpm info linux                    # Info local + descripción/deps sync
xpm Si firefox                    # Igual, estilo pacman
xpm info --local vim              # Solo metadata instalada
```

**Salida (paquete instalado):**

```
Name            : kitty
Version         : 0.44.0-1
Install Reason  : explicit
Origin          : x
Repository      : x
Description     : A cross-platform, fast, feature full, GPU based terminal emulator
Depends On      : glfw  libglvnd  wayland
```

Las instalaciones legacy sin archivos `reason`/`origin` usan `explicit` y
`unknown` por defecto en vez de fallar.

---

### `files` — Listar archivos de un paquete

Lista los archivos de un paquete instalado desde
`<db_path>/local/<pkg>/files`. El manifiesto es compatible con pacman: se
deriva del `.MTREE` del paquete, así que incluye directorios (con `/` final) y
symlinks. Es el mismo manifiesto que consume `x gen restore --pkg`.

```bash
xpm files <PACKAGE>
xpm Ql <PACKAGE>                 # alias estilo pacman
```

**Ejemplos:**

```bash
xpm files bash                    # Listar archivos de bash
xpm Ql linux                      # estilo pacman
```

**Salida:**

```
usr/
usr/bin/
usr/bin/bash
```

---

### `repo` — Gestión de repositorios

Gestiona repositorios de paquetes (añadir, eliminar, listar).

```bash
xpm repo <ACTION>
```

#### `repo list`

Lista todos los repositorios activos (predefinidos + añadidos por el usuario).

```bash
xpm repo list
```

#### `repo add`

Añade un repositorio temporal de usuario.

```bash
xpm repo add <NAME> <URL>
```

| Argumento | Descripción |
|-----------|-------------|
| `NAME` | Identificador del repositorio (por ejemplo `my-repo`) |
| `URL` | URL del mirror (por ejemplo `https://example.com/repo/os/x86_64`) |

**Ejemplos:**

```bash
xpm repo add chaotic-aur https://cdn-mirror.chaotic.cx/$repo/$arch
xpm repo add x-repo https://equislinux.github.io/x-repo/x/$arch
```

#### `repo remove`

Elimina un repositorio añadido por el usuario.

```bash
xpm repo remove <NAME>
```

---

### `usage` — Ayuda detallada

Muestra ayuda detallada del conjunto o de un tema/comando.

```bash
xpm usage [TOPIC]
```

| Tema | Descripción |
|------|-------------|
| (ninguno) | Resumen general y referencia rápida |
| `commands` | Lista todos los comandos disponibles |
| `config` | Formato y opciones del archivo de configuración |
| `repos` | Configuración y gestión de repositorios |
| `<command>` | Ayuda detallada de un comando |

**Ejemplos:**

```bash
xpm usage                         # Ayuda general
xpm usage install                 # Ayuda extendida de install
xpm usage config                  # Ayuda de configuración
xpm usage repos                   # Ayuda de repositorios
xpm help check                    # ayuda clap de un subcomando
xpm check --help                  # la misma ayuda clap desde el subcomando
```

---

### `mark` — Cambiar la razón de instalación

Cambia un paquete instalado entre `explicit` y `dep` sin reinstalarlo.

```bash
xpm mark --as-deps <PACKAGES>...
xpm mark --as-explicit <PACKAGES>...
xpm D --as-deps <PACKAGES>...
```

Se requiere al menos una de `--as-deps` o `--as-explicit`.

---

### `deptest` — Probar especificaciones de dependencia

Comprueba si las especificaciones de dependencia están satisfechas por los
paquetes instalados.

```bash
xpm deptest <DEPENDENCIES>...
xpm T <DEPENDENCIES>...
```

**Ejemplos:**

```bash
xpm deptest glibc>=2.39 bash
xpm T libfoo.so=1-64
```

---

### `groups` — Listar grupos de paquetes

Lista grupos y miembros desde las bases sync o local.

```bash
xpm groups [GROUP] [OPTIONS]
```

| Flag | Corta | Descripción |
|------|-------|-------------|
| `--local` | — | Usa la base local en vez de sync |
| `--quiet` | `-q` | Imprime solo nombres de paquete |
| `--names` | — | Sin grupo, imprime nombres de grupo en vez de miembros |

---

### `list` — Listar paquetes disponibles

Lista paquetes de las bases sync, opcionalmente restringido a un repositorio.

```bash
xpm list [REPO] [OPTIONS]
```

| Flag | Corta | Descripción |
|------|-------|-------------|
| `--quiet` | `-q` | Imprime solo nombres de paquete |

---

### `clean` — Eliminar paquetes de la caché

Elimina archivos de paquete de la caché. Sin `--all`, solo elimina los que no
corresponden a una versión instalada.

```bash
xpm clean [--all]
```

| Flag | Descripción |
|------|-------------|
| `--all` | Elimina todos los paquetes cacheados, incluidas las versiones instaladas |

**Ejemplos:**

```bash
xpm clean           # Eliminar paquetes no instalados de la caché
xpm clean --all     # Vaciar la caché de paquetes
```

---

### `file-db` — Consultar las bases de archivos de sync

Busca rutas en las bases `.files` de sync, o lista los archivos de un paquete.

```bash
xpm file-db [OPTIONS] [TARGETS]...
xpm -F [OPTIONS] [TARGETS]...
```

| Flag | Corta | Descripción |
|------|-------|-------------|
| `--refresh` | `-y` | Refresca bases primero; repite (`-yy`) para forzar |
| `--list` | `-l` | Trata los objetivos como paquetes y lista sus archivos |
| `--quiet` | `-q` | Imprime solo `repo/paquete` |
| `--repo` | — | Restringe a un repositorio |

Cuando la base local `.files` está stale (por ejemplo tras un `upgrade`), el
comando la refresca automáticamente antes de responder.

**Ejemplos:**

```bash
xpm -F usr/bin/bash
xpm -Fy usr/bin/bash
xpm -Fl bash
xpm -Fq usr/bin/bash
```
