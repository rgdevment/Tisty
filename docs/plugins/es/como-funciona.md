# Cómo funciona un plugin

Un plugin es una extensión que agrega funciones a Tisty. Se ejecuta dentro de la aplicación, en un entorno aislado, y se comunica con ella mediante una API. Cada vez que necesita leer una tarea, guardar un dato o conectarse a internet, Tisty comprueba que tenga el permiso.

## Partes de un plugin

| Parte | Función |
| :-- | :-- |
| **`manifest.json`** | Describe el plugin: qué agrega a Tisty, qué permisos pide y por qué. |
| **Interfaz** | Lo que ve la persona, como una vista en la barra lateral o un bloque en un documento. Se escribe con HTML, CSS y TypeScript. |
| **`index`** | Código en segundo plano, sin interfaz. En la plantilla está en `src/index.ts`. Responde a comandos y eventos. Es opcional. |
| **`locales/`** | Los textos que Tisty muestra sobre el plugin en cada idioma. |

## Comunicación con Tisty

El plugin llama a Tisty con `call`:

```ts
const { items } = await call("tasks.list", {});
```

Tisty también avisa al plugin cuando la persona ejecuta un comando o cuando cambian los datos:

```ts
onCommands({ "add-review": addReview });
onAsked("events.changed", refresh);
```

Por ejemplo, cuando la persona selecciona una tarea en la plantilla:

1. El plugin llama a `ui.open` con el identificador de la tarea.
2. Tisty comprueba que el plugin tiene el permiso `ui.open`.
3. Si lo tiene, Tisty abre la tarea. Si no, rechaza la llamada y avisa a la persona.

La persona puede retirar un permiso en cualquier momento. Por eso, cada llamada debe contemplar un posible rechazo.

## Ciclo de vida

- **La interfaz** se ejecuta mientras está abierta.
- **`index`** se inicia cuando Tisty lo necesita y se detiene un minuto después de su última llamada. Para mantenerlo siempre activo, agrega `"awake": true` al manifiesto.

Al cerrarse, se pierde lo que estaba solo en memoria. Usa `store.set` para conservar datos entre una ejecución y otra.

## Dónde se guardan los datos

| Dato | Dónde queda | Al eliminar el plugin |
| :-- | :-- | :-- |
| Lo que guarda con `store.set` | Solo en este equipo, sin sincronizar | Se borra |
| Sus ajustes y claves | Solo en este equipo, sin sincronizar | Se borran |
| Las tareas y los documentos que crea | En Tisty, como los demás de la persona | Se conservan |

## Límites

Un plugin no puede:

- Acceder a archivos, a la red o al sistema sin un permiso autorizado por la persona.
- Cargar código o recursos desde otros sitios.
- Leer los datos de otro plugin.
- Saber qué documento está abierto. Lo recibe solo si la persona ejecuta un comando sobre él o abre una vista a su lado, y si el plugin tiene permiso para leerlo.
