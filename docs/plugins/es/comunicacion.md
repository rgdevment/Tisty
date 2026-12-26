# Comunicación con Tisty

El plugin y Tisty se comunican en ambos sentidos: el plugin hace llamadas a la API, y Tisty envía comandos y eventos al plugin. El SDK incluye las funciones necesarias en `sdk/bridge.ts`.

## Hacer una llamada

`call` recibe el nombre de la llamada y sus parámetros, y devuelve una promesa:

```ts
import { call } from "../../sdk/bridge.ts";

const { id } = await call("tasks.create", { title: "Llamar al banco" });
```

Los tipos de cada llamada están en `sdk/api.d.ts`, así que el editor completa los parámetros y revisa la respuesta. Todas las llamadas están en la [referencia de la API](api.md).

En la plantilla, solo los archivos de `src/api/` usan `call`. El resto del código llama a esas funciones.

## Leer una lista completa

Una lista puede llegar en partes. Si hay más elementos, la respuesta incluye `next`. Envía ese valor en `after` para obtener la parte siguiente:

```ts
let after: string | null = null;
do {
  const { items, next } = await call("tasks.list", after === null ? {} : { after });
  tasks.push(...items);
  after = next;
} while (after !== null);
```

## Responder a un comando

Registra una función por cada comando declarado en el manifiesto:

```ts
onCommands({
  count: ({ doc }) => countWords(doc),
});
```

La función recibe el elemento sobre el que se ejecutó el comando: `doc`, `task`, `folder`, `list` o `view`. Desde la paleta de acciones llega solo `doc`, si la persona estaba leyendo un documento.

## Responder a un evento

Usa `onAsked` para recibir los eventos de Tisty:

```ts
onAsked("events.changed", refresh);
onAsked("look.changed", draw);
```

`events.changed` avisa que cambió una tarea, un documento, un enlace o la sincronización. Requiere el permiso `events.hear`.

Registra estas funciones al inicio, antes de cualquier espera, porque Tisty envía cada evento una sola vez.

## Tiempo de respuesta

| Situación | Tiempo máximo |
| :-- | :-- |
| Responder a un comando o a un evento | 10 segundos |
| Dibujar un bloque para imprimir o exportar (`block.draw`) | 8 segundos |
| Compartir un documento (`share.*`) | 60 segundos |

Si el trabajo toma más tiempo, responde primero y continúa después. `oneAtATime`, en `sdk/line.ts`, evita que una misma tarea se ejecute varias veces en paralelo.

## Pedir confirmación a la persona

Algunas llamadas, como `linked.propose` o `processes.run`, abren una ventana de Tisty para que la persona decida. La referencia lo indica en cada una.

- Haz la llamada en el segundo siguiente a un clic o una tecla en la vista. La mayoría se admite también mientras se ejecuta un comando del plugin: la referencia lo indica. En cualquier otro caso, Tisty la rechaza con `denied`.
- Si la persona no acepta, la llamada responde `declined`. No es un error. La excepción es `permissions.ask`, que devuelve los permisos que siguen sin autorizar.
- Si la persona rechaza un cambio en un archivo, un cambio en sus agentes o un script, Tisty no vuelve a preguntar por ese mismo. Después de tres rechazos seguidos, responde `declined` sin preguntar hasta que se reinicie Tisty.

## Manejar un error

Cuando Tisty rechaza una llamada, `call` lanza un error `Refused`. La propiedad `why` indica el motivo:

```ts
try {
  await call("tasks.create", { title });
} catch (error) {
  if (error instanceof Refused && error.why === "denied") return;
  showError(saidOf(error) ?? words().failed);
}
```

- `saidOf` devuelve el texto que Tisty muestra para ese motivo, en el idioma de la persona.
- `unminded` ignora el error de una llamada. Úsalo solo cuando no se pierde nada.

Decide siempre con `why`. El texto del error puede cambiar según el idioma o la versión. La lista completa está en [Errores y límites](errores.md).

## Buenas prácticas

- **Conserva lo que ya se mostró.** Si una segunda lectura falla, deja en pantalla los datos anteriores.
- **Protege el texto de la persona.** Si algo que escribió puede perderse, avísale antes de cualquier otro mensaje.
- **Contempla valores nuevos.** Una versión posterior de Tisty puede agregar campos o valores a una respuesta. Usa los que conoces e ignora el resto.
- **Muestra los datos como texto,** nunca como HTML. Una tarea puede tener cualquier título.
