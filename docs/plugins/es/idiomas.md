# Idiomas

Tisty está disponible en inglés, español y francés. Un plugin usa el idioma que la persona eligió en Tisty. El inglés es obligatorio, y los demás se recomiendan.

Los textos de un plugin están en dos lugares:

| Lugar | Contenido |
| :-- | :-- |
| `locales/` | Lo que Tisty muestra sobre el plugin: nombre, descripción, títulos y motivos de los permisos |
| `src/words/` | Lo que muestra la interfaz del plugin |

## Textos del manifiesto

Los textos de `manifest.json` van en inglés. En `locales/` hay un archivo por idioma (`en.json`, `es.json` y `fr.json`), con las traducciones:

```json
{
  "name": "Mi plugin",
  "description": "Muestra las tareas abiertas.",
  "permissions": {
    "tasks.read": "Mostrar tus tareas abiertas.",
    "events.hear event:tasks": "Actualizar la lista cuando cambia una tarea."
  },
  "commands": { "add-review": "Agregar una tarea para revisar las abiertas" },
  "views": { "open": "Tareas abiertas" }
}
```

Cada texto usa el identificador del elemento que traduce. Si el plugin pide el mismo permiso dos veces, agrega su alcance: `events.hear event:tasks`.

## Textos de la interfaz

En `src/words/` hay un archivo de TypeScript por idioma. Todos tienen el mismo tipo: si falta un texto, el proyecto no compila.

```ts
export const es: Words = {
  loading: "Leyendo tus tareas…",
  count: (tasks) => (tasks === 1 ? "1 tarea abierta" : `${tasks} tareas abiertas`),
};
```

Usa una función cuando el texto cambia según un valor, como un plural.

Tisty indica el idioma en `document.documentElement.lang`. Si la persona lo cambia con el plugin abierto, llega `look.changed`: vuelve a dibujar la interfaz.
