# Languages

Tisty is available in English, Spanish and French. A plugin uses the language the person chose in Tisty. English is mandatory, and the others are recommended.

The texts of a plugin are in two places:

| Place | Content |
| :-- | :-- |
| `locales/` | What Tisty shows about the plugin: name, description, titles and reasons for the permissions |
| `src/words/` | What the plugin's interface shows |

## Texts of the manifest

The texts in `manifest.json` are in English. In `locales/` there is one file for each language (`en.json`, `es.json` and `fr.json`), with the translations:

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

Each text uses the id of the item it translates. If the plugin asks for the same permission twice, add its scope: `events.hear event:tasks`.

## Texts of the interface

In `src/words/` there is one TypeScript file for each language. They all have the same type: if a text is missing, the project does not compile.

```ts
export const es: Words = {
  loading: "Leyendo tus tareas…",
  count: (tasks) => (tasks === 1 ? "1 tarea abierta" : `${tasks} tareas abiertas`),
};
```

Use a function when the text depends on a value, such as a plural.

Tisty gives the language in `document.documentElement.lang`. If the person changes it while the plugin is open, `look.changed` arrives: draw the interface again.
