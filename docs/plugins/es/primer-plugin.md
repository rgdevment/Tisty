# Crea tu primer plugin

Los plugins agregan funciones a Tisty: páginas, comandos, bloques para los documentos y conexiones con otros servicios. Cada uno usa solo los permisos que la persona acepta.

Esta guía parte de una plantilla que muestra tus tareas abiertas. Al terminar, tendrás el plugin instalado en Tisty y modificado por ti.

**Requisitos**

- Node.js 22.18 o posterior
- Git
- Tisty 1.61 o posterior. Hasta que sea la versión estable, descarga una versión de prueba en [GitHub](https://github.com/rgment-dev/Tisty/releases).
- Edge o Chrome, para ejecutar las pruebas
- Conocimientos básicos de TypeScript

## Paso 1: Crea el proyecto

Ejecuta estos comandos en la carpeta de tus proyectos:

```sh
git clone --depth 1 --filter=blob:none --sparse https://github.com/rgment-dev/Tisty tisty-creator
git -C tisty-creator sparse-checkout set npm/create-plugin
node tisty-creator/npm/create-plugin/create.mjs mi-plugin
```

Los dos primeros descargan el creador de plugins en la carpeta `tisty-creator`. El tercero lo ejecuta: pide el nombre que se muestra, el autor y tu usuario de GitHub, y deja el proyecto en `mi-plugin`. El nombre de esa carpeta es el identificador del plugin.

## Paso 2: Compila el plugin

```sh
cd mi-plugin
git init -b main
npm install
npm run build
```

La versión compilada queda en `mi-plugin/package`. Esa es la carpeta que se instala en Tisty.

## Paso 3: Instálalo en Tisty

1. Abre **Configuración › Complementos**. En Tisty, los plugins se llaman complementos.
2. Activa **Permitir complementos de la comunidad**.
3. Selecciona **Instálalo desde su carpeta** y elige la carpeta `package`.
4. Revisa los permisos. Marca también los opcionales, porque esta guía los usa.
5. Confirma la instalación.

El plugin agrega dos cosas:

- **Tareas abiertas**, una página en la barra lateral.
- **Agregar una tarea para revisar las abiertas**, un comando en la paleta de acciones (`Ctrl`/`⌘` + `Shift` + `P`).

![La página «Tareas abiertas» del plugin, con tres tareas y una de ellas vencida](../../../assets/screens/plugins/es-tareas-abiertas.png)

## Paso 4: Modifica el plugin

La página muestra el total de tareas abiertas. Este cambio agrega cuántas están vencidas: «3 tareas abiertas · 1 vencida».

Los textos están en `src/words/`, con un archivo por idioma. En cada archivo, agrega el texto `late` debajo de `count`:

```ts
// src/words/en.ts
late: (tasks: number) => `${tasks} overdue`,

// src/words/es.ts
late: (tasks) => (tasks === 1 ? "1 vencida" : `${tasks} vencidas`),

// src/words/fr.ts
late: (tasks) => `${tasks} en retard`,
```

La lista se dibuja en `src/ui/task-list.ts`. Reemplaza la línea que empieza con `say(summary` por este código:

```ts
const today = dayOf(new Date());
const late = tasks?.filter((task) => isOverdue(task, today)).length ?? 0;
const total = tasks?.length ? words.count(tasks.length) : words.none;
say(summary, loading ? words.loading : late ? `${total} · ${words.late(late)}` : total);
```

## Paso 5: Agrega una prueba

Las pruebas abren el plugin en un navegador, con un Tisty simulado. Agrega esta al final de `tests/e2e/review.test.ts`:

```ts
test("the list says how many tasks are overdue", async (t) => {
  const tasks = [task("Pagar el arriendo", { deadline: "2020-01-31" }), task("Llamar a casa")];
  const mine = await tisty(t, { language: "es", answers: { "tasks.list": { items: tasks, next: null } } });
  const view = await mine.open("view.html");
  await view.getByText("2 tareas abiertas · 1 vencida").waitFor();
});
```

## Paso 6: Revisa el plugin

```sh
npm run check
```

Este comando compila el plugin, ejecuta las pruebas y comprueba los permisos y el aislamiento. Si encuentra un problema, indica cuál es. Si todo está bien, termina con `ok all that was checked passes`.

Para ver el cambio en Tisty, elimina el plugin en **Configuración › Complementos** y vuelve a instalar la carpeta `package`. La página **Tareas abiertas** indica cuántas están vencidas, si hay alguna. Al eliminarlo se borran sus datos, pero no tus tareas ni tus documentos.

## Errores comunes

| Mensaje | Solución |
| :-- | :-- |
| `cannot be the id of a plugin` | Usa entre 3 y 40 letras minúsculas, números o guiones. El nombre empieza con una letra. |
| `no Chromium, Edge or Chrome opens here` | Ejecuta `npx playwright-core install chromium`. |
| La opción de instalar no aparece | Actualiza Tisty y activa **Permitir complementos de la comunidad**. |
