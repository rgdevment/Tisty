# Manifiesto

`manifest.json` describe el plugin: quién lo hace, qué agrega a Tisty y qué permisos pide. Tisty lo lee sin ejecutar el código del plugin y rechaza el manifiesto si tiene un campo que no conoce.

## Ejemplo

```json
{
  "id": "mi-plugin",
  "name": "My plugin",
  "version": "1.0.0",
  "api": "1.0.0",
  "tisty": ">=1.61.0",
  "description": "Lists the open tasks.",
  "categories": ["planning"],
  "author": { "name": "Ana", "url": "https://github.com/ana" },
  "repository": "https://github.com/ana/mi-plugin",
  "license": "MIT",
  "platforms": ["windows", "macos"],
  "permissions": [
    { "id": "tasks.read", "required": true, "why": "Show your open tasks." },
    { "id": "ui.views", "required": true, "why": "Add the view of your open tasks." }
  ],
  "contributes": {
    "views": [{ "id": "open", "title": "Open tasks", "icon": "list", "entry": "view.html" }]
  }
}
```

## Campos obligatorios

| Campo | Tipo | Descripción |
| :-- | :-- | :-- |
| `id` | `string` | Identificador único: de 3 a 40 letras minúsculas, números o guiones, con una letra al inicio. No se puede cambiar después de publicar. |
| `name` | `string` | Nombre del plugin. Máximo 60 caracteres. |
| `version` | `string` | Versión del plugin, como `1.0.0`. |
| `api` | `string` | Versión de la API para la que se escribió. |
| `tisty` | `string` | Primera versión de Tisty en la que funciona, como `>=1.61.0`. |
| `description` | `string` | Qué hace el plugin. Máximo 300 caracteres. |
| `author` | `object` | Nombre (`name`) y dirección (`url`) del autor. |
| `repository` | `string` | Dirección del repositorio en GitHub. |
| `license` | `string` | Una de las [licencias admitidas](librerias.md#licencias-admitidas). |
| `platforms` | `string[]` | Sistemas en los que funciona: `windows`, `macos` o `linux`. |
| `permissions` | `object[]` | [Permisos](permisos.md) que pide. |
| `contributes` | `object` | Lo que [agrega a Tisty](#contributes). |

## Campos opcionales

| Campo | Tipo | Descripción |
| :-- | :-- | :-- |
| `categories` | `string[]` | Una o dos [categorías](#categorías). El directorio las exige. |
| `keywords` | `string[]` | Palabras para la búsqueda. Máximo 8, de hasta 30 caracteres. |
| `about` | `string` | Descripción ampliada, en texto sin formato. Máximo 1000 caracteres. |
| `awake` | `boolean` | Mantiene siempre activo `index`, el [código en segundo plano](como-funciona.md). |
| `bundles` | `object[]` | [Librerías](librerias.md) incluidas en el plugin. |
| `uses` | `string[]` | Librerías que presta Tisty. Hoy es `mermaid@13`, solo para un plugin que dibuja los bloques `mermaid`. |
| `linked` | `string[]` | Archivos fuera de Tisty que el plugin puede pedir, como `{home}/.claude/skills/**`. |
| `documents` | `object[]` | Tipos de documento propios del plugin. |
| `theme` | `object` | Colores para los modos claro (`light`) y oscuro (`dark`). |

## Categorías

| Valor | Nombre en Tisty |
| :-- | :-- |
| `developers` | Desarrollo |
| `writing` | Escritura |
| `planning` | Tareas y planificación |
| `visuals` | Diagramas y visualización |
| `agents` | Agentes e IA |
| `integrations` | Integraciones |
| `personal` | Personal |
| `appearance` | Apariencia |

## contributes

Cada elemento tiene un identificador (`id`) y un título (`title`), salvo que la tabla indique otra cosa. [Qué puede agregar un plugin](que-puede-agregar.md) explica cuándo usar cada uno.

### views

| Campo | Descripción |
| :-- | :-- |
| `icon` | [Icono](#iconos) de la entrada en la barra lateral. |
| `entry` | Archivo HTML de la vista. |
| `header` | Quién dibuja el encabezado: `tisty` (por defecto) u `own`, el plugin. |
| `ahead` | Hasta 3 llamadas de lectura que Tisty hace por adelantado mientras la vista se abre. |
| `opening` | Qué se ve mientras la vista se abre: `tisty` (por defecto), la espera de Tisty; `own`, lo que dibuja la vista; `until-asked`, la espera de Tisty hasta que la vista hace todas las llamadas de `ahead`. |

### commands

Solo tiene `id` y `title`. El código que lo ejecuta se registra con `onCommands`.

### bars

| Campo | Descripción |
| :-- | :-- |
| `where` | Menú en el que aparece: `doc`, `task`, `folder`, `list`, `view` o `block`. |
| `command` | Comando que ejecuta. |
| `icon` | [Icono](#iconos) de la opción. |
| `when` | Condición para mostrarla: tipos de documento (`kinds`), bloqueado (`locked`) o archivado (`archived`). |
| `menu` | En `block`, indica que el botón abre un menú. |
| `reason` | Texto que explica por qué está desactivada. |

### blocks

No tiene `id`.

| Campo | Descripción |
| :-- | :-- |
| `language` | Lenguaje del bloque de código: el identificador del plugin, dos puntos y un nombre. |
| `entry` | Archivo HTML que muestra el bloque en el documento. |
| `window` | Archivo HTML de la ventana para modificarlo. |
| `picture` | Archivo HTML que dibuja el bloque para imprimir y exportar. |
| `starter` | Contenido inicial de un bloque nuevo. Máximo 2000 caracteres. |

### settings

| Campo | Descripción |
| :-- | :-- |
| `kind` | `toggle`, `choice`, `text`, `number`, `folder`, `list` o `secret`. |
| `hint` | Texto de ayuda. Máximo 200 caracteres. |
| `default` | Valor inicial. Obligatorio en `toggle`, `choice`, `text` y `number`. |
| `options` | Opciones de `choice`, cada una con `id` y `title`. |
| `min`, `max`, `step` | Límites e intervalo de `number`. |
| `host` | En `secret`, el sitio al que Tisty puede enviar la clave. |

### captures

| Campo | Descripción |
| :-- | :-- |
| `icon` | [Icono](#iconos) del modo. |
| `hint` | Texto de ayuda del campo. |
| `to` | Texto que indica dónde se guarda lo escrito. |
| `most` | Cantidad máxima de caracteres. |

### sheets

No tiene `id` ni `title`.

| Campo | Descripción |
| :-- | :-- |
| `kind` | Tipo de documento que muestra. |
| `entry` | Archivo HTML de la hoja. |
| `layout` | `own`, si el plugin dibuja todo el documento, o `days`, si Tisty dibuja los días. |
| `menu` | Hasta 3 comandos para el menú de su entrada en la barra lateral. |

### create

| Campo | Descripción |
| :-- | :-- |
| `language` | Lenguaje del bloque que se crea. |
| `folder` | Carpeta propuesta para los documentos nuevos. |
| `starts` | Modelos disponibles, cada uno con `id`, `title` y el archivo (`source`). |

### cards y trees

Muestran la carpeta de agentes. `root` es siempre `agents`. Una tarjeta tiene además `entry`, su archivo HTML. Las filas se declaran con `sections`, `states`, `notes` y `actions`, y se envían con [`tree.show`](api.md).

## Iconos

`puzzle`, `grid`, `list`, `chart`, `calendar`, `star`, `bolt`, `book`, `layout`, `code`, `table`, `kanban`, `flag`, `tag`, `clock`, `map`, `bell`, `pencil`, `leaf`, `network`, `robot`, `idea`, `book-heart` y `graph`.

## Límites

| Elemento | Máximo |
| :-- | :-- |
| Comandos | 30 |
| Opciones de menú | 20 |
| Ajustes | 20 |
| Bloques | 10 |
| Tipos de documento | 10 |
| Vistas, hojas, tarjetas y modos de captura | 5 de cada uno |
| Título de un elemento | 60 caracteres |
| Motivo de un permiso | 200 caracteres |
| Archivos del paquete | 2000 |
| Paquete comprimido | 2 MB |
