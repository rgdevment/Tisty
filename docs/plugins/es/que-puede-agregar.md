# Qué puede agregar un plugin

Un plugin puede agregar una o varias funciones a Tisty. Cada una se declara en `contributes`, dentro de `manifest.json`, y requiere un permiso. La excepción es el tema, que se declara en `theme` y no requiere ninguno.

## Elige la función que necesitas

| Para… | Usa | Permiso |
| :-- | :-- | :-- |
| Mostrar información en una página propia | [Vista](#vistas) | `ui.views` |
| Ejecutar una acción desde la paleta | [Comando](#comandos) | `ui.commands` |
| Agregar una opción al menú de un documento, una tarea, una carpeta o una lista | [Opción de menú](#opciones-de-menú) | `ui.bars` y `ui.commands` |
| Mostrar contenido interactivo dentro de un documento | [Bloque](#bloques) | `ui.blocks` |
| Mostrar un tipo de documento con una interfaz propia | Hoja (`sheets`) | `ui.sheets` y `docs.read`, limitados al tipo de documento del plugin |
| Recibir texto desde la captura rápida | Modo de captura (`captures`) | `ui.capture` |
| Ofrecer modelos para crear documentos | Modelo (`create`) | `ui.blocks` |
| Permitir que la persona configure el plugin | [Ajustes](#ajustes) | `settings.own` |
| Cambiar los colores de Tisty | Tema (`theme`) | Ninguno |

## Vistas

Una vista es una página con su propia entrada en la barra lateral. Junto al nombre puede mostrar un número, como la cantidad de tareas pendientes.

```json
"views": [{ "id": "open", "title": "Open tasks", "icon": "list", "entry": "view.html" }]
```

Un plugin puede tener hasta 5 vistas.

## Comandos

Un comando es una acción que la persona ejecuta desde la paleta. Puede crear una tarea, modificar un documento o mostrar un aviso, pero no puede abrir una vista.

```json
"commands": [{ "id": "add-review", "title": "Add a task to review the open ones" }]
```

```ts
onCommands({ "add-review": addReview });
```

Si el comando falla, Tisty avisa a la persona. Un plugin puede tener hasta 30 comandos.

## Opciones de menú

Una opción de menú ejecuta uno de los comandos del plugin sobre el elemento seleccionado. El campo `where` indica en qué menú aparece: `doc`, `task`, `folder`, `list` o `view`.

```json
"commands": [{ "id": "count", "title": "Count its words" }],
"bars": [{ "id": "count", "title": "Count its words", "where": "doc", "command": "count" }]
```

La opción aparece solo si el plugin tiene permiso para leer ese elemento. Un plugin puede tener hasta 20.

## Bloques

Un bloque muestra contenido interactivo dentro de un documento. Su contenido se guarda como texto en el mismo documento, dentro de un bloque de código, y se puede leer en cualquier editor de Markdown:

````text
```mi-plugin:steps
[x] Comprar pintura
[ ] Pintar
```
````

```json
"blocks": [{
  "language": "mi-plugin:steps",
  "title": "Steps",
  "entry": "block.html",
  "window": "edit.html",
  "starter": "[ ] First step"
}]
```

- `entry` muestra el bloque en el documento, en modo de solo lectura.
- `window` abre una ventana para modificarlo. Para guardar los cambios, el plugin necesita `blocks.write`.
- `starter` es el contenido inicial de un bloque nuevo.

Un plugin puede tener hasta 10 bloques.

## Ajustes

Los ajustes aparecen en **Configuración › Complementos**. Pueden ser un interruptor, una lista de opciones, un texto, un número, una carpeta, una lista de tareas o una clave.

Las claves se guardan en el sistema y el plugin no puede leerlas. Cuando necesita usar una, Tisty la envía directamente al sitio declarado en el manifiesto.

## Carpeta de agentes

Un plugin también puede mostrar tarjetas (`cards`) y filas en la barra lateral (`trees`) para la carpeta **Agentes**, que guarda las reglas, las skills y los hooks de los agentes de IA. Se usan solo si la persona elige ese plugin para mostrar la carpeta.

## Ejemplos

El código de los plugins oficiales es público:

| Plugin | Qué agrega |
| :-- | :-- |
| [Agentes](https://github.com/rgment-dev/tisty-plugin-agents) | Comandos, y las tarjetas y filas de la carpeta **Agentes** |
| [Brainsty](https://github.com/rgment-dev/tisty-plugin-brainsty) | Una vista |
| [Diagramas](https://github.com/rgment-dev/tisty-plugin-diagrams) | Un bloque, con su ventana de edición, y modelos |
| [Diario](https://github.com/rgment-dev/tisty-plugin-diary) | Una hoja y un modo de captura |
| [Ideas](https://github.com/rgment-dev/tisty-plugin-ideas) | Una hoja y un modo de captura |
