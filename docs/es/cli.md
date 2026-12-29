# Referencia CLI de xpm

Referencia completa de comandos, flags, aliases y formas de invocación de xpm.
La versión en inglés está en [`../en/cli.md`](../en/cli.md).

Esta referencia está dividida en páginas temáticas para mantener cada bloque
por debajo del límite de tamaño del repositorio; las páginas conservan todos
los comandos, flags y ejemplos.

## Subpáginas

| Página | Contenido |
|---|---|
| [Operaciones de paquetes](cli/operations.md) | Flags globales y comandos de transacción y journal: `sync`, `install`, `remove`, `upgrade`, `import-pacman`, `check`, `history`, `rollback` y `diff`. |
| [Consulta y bases de datos](cli/query-db.md) | Comandos de consulta y gestión de datos: `query`, `search`, `info`, `files`, `repo`, `usage`, `mark`, `deptest`, `groups`, `list`, `clean` y `file-db`. |
| [Build, bootstrap y Kavrion](cli/build-kavrion.md) | `build`, `bootstrap` y los subcomandos `kavrion`. |
| [Configuración y compatibilidad](cli/configuration.md) | Configuración TOML, matriz de compatibilidad con pacman, barras de progreso, variables de entorno, códigos de salida y referencias. |

## Orden de lectura

1. [Operaciones de paquetes](cli/operations.md)
2. [Consulta y bases de datos](cli/query-db.md)
3. [Build, bootstrap y Kavrion](cli/build-kavrion.md)
4. [Configuración y compatibilidad](cli/configuration.md)
