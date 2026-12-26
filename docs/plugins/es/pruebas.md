# Pruebas

Un plugin tiene tres tipos de pruebas. Las tres son necesarias para publicarlo en el directorio, y juntas deben ejecutar al menos el 80 % de su código.

| Carpeta | Qué comprueba |
| :-- | :-- |
| `tests/unit/` | Las reglas y los textos del plugin, sin interfaz |
| `tests/integration/` | Cada llamada a Tisty, cuando responde y cuando la rechaza |
| `tests/e2e/` | Lo que hace la persona, de principio a fin |

## Ejecutar las pruebas

```sh
npm run build
npm test
```

Las pruebas de integración y las e2e abren el plugin compilado en Edge o Chrome, con un Tisty simulado. Por eso hay que compilar antes.

## Tisty simulado

`tisty` abre el plugin con el mismo aislamiento y los mismos permisos que la aplicación:

```ts
import { tisty } from "../../sdk/simulated.mjs";

test("the command adds a task", async (t) => {
  const mine = await tisty(t, { answers: { "tasks.list": { items: [], next: null } } });
  assert.equal(await mine.command("add-review"), true);
  assert.equal(mine.asked("tasks.create").length, 1);
});
```

| Opción | Uso |
| :-- | :-- |
| `answers` | Define la respuesta de una llamada: un valor o una función |
| `without` | Retira permisos, para probar un rechazo |
| `language` | Elige el idioma |

| Función | Uso |
| :-- | :-- |
| `mine.open("view.html")` | Abre una vista, un bloque o una hoja |
| `mine.command("count", { doc })` | Ejecuta un comando |
| `mine.ask(view, "events.changed", …)` | Envía un evento al plugin |
| `mine.asked("tasks.create")` | Devuelve una lista con las veces que el plugin hizo esa llamada y sus parámetros |
| `refuses("busy")` | Responde con un rechazo |
| `eventually(…)` | Espera a que se cumpla una condición |

## Probar un rechazo

La persona puede retirar cualquier permiso, así que cada llamada necesita una prueba con el permiso y otra sin él:

```ts
const mine = await tisty(t, { without: ["tasks.write"] });
assert.equal(await mine.command("add-review"), false);
```

## Qué no comprueba

El Tisty simulado no es la aplicación. Antes de publicar, instala el plugin en Tisty y revisa la interfaz, los menús y los avisos.

## Revisión completa

```sh
npm run check
```

Este comando compila el plugin, ejecuta todas las pruebas y revisa la estructura, los tipos, el tamaño, los permisos, las licencias y el aislamiento. El directorio exige que termine sin errores en Windows y macOS.
