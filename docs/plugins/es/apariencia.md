# Apariencia

El SDK incluye los estilos de Tisty. Un plugin que los usa adopta el tema de la persona, el modo claro u oscuro, el tamaño del texto y el color de acento, y se actualiza cuando cambian.

## Usar los estilos

Enlaza `look.css` en cada archivo HTML y conserva la etiqueta `color-scheme`:

```html
<meta name="color-scheme" content="light dark" />
<link rel="stylesheet" href="../sdk/look.css" />
```

Los elementos HTML básicos ya tienen estilo: títulos, párrafos, enlaces, botones, campos y listas. Además hay clases para los casos más comunes:

| Clase | Uso |
| :-- | :-- |
| `button.main` | El botón principal |
| `button.plain` | Un botón con aspecto de texto |
| `ul.rows` | Una lista con filas |
| `.card` | Un recuadro que agrupa contenido |
| `.trouble` | Un error o una advertencia |
| `.glyph` | Un icono |
| `.scroller` | Un área con desplazamiento propio |

Tus estilos siempre tienen prioridad sobre los de `look.css`.

## Usar los colores

Usa las variables `--tisty-*` en lugar de colores fijos:

| Variable | Uso |
| :-- | :-- |
| `--tisty-ink` | Texto principal |
| `--tisty-soft` | Texto secundario |
| `--tisty-faint` | Texto de menor importancia |
| `--tisty-accent` | Elementos interactivos o seleccionados |
| `--tisty-on-accent` | Texto sobre el color de acento |
| `--tisty-line` | Líneas divisorias |
| `--tisty-hover` | Fondo del elemento bajo el puntero |
| `--tisty-panel` | Fondo de un panel flotante |
| `--tisty-hue-teal`, `--tisty-hue-red`… | Colores para distinguir elementos |

No definas un fondo para toda la interfaz. El fondo de Tisty cambia con el tema y se ve detrás del plugin.

Si dibujas en un `canvas`, vuelve a dibujar cuando llegue `look.changed`.

## Construir la interfaz

`sdk/draw.ts` crea y actualiza elementos sin perder el foco ni la selección:

```ts
const title = made("h2");
const rows = made("ul", { className: "rows" });
const drawRows = each((task) => task.id, row);

say(title, words.pending);
place(rows, drawRows(tasks, words));
```

| Función | Uso |
| :-- | :-- |
| `made` | Crea un elemento HTML |
| `drawn`, `icon` | Crean un elemento SVG o un icono |
| `say` | Cambia el texto de un elemento |
| `name` | Da un nombre accesible a un botón sin texto |
| `place` | Ordena los elementos dentro de otro |
| `each` | Dibuja una lista y conserva cada fila por su identificador |

También puedes usar otra librería de interfaz. Consulta antes [Librerías](librerias.md).

## Usar el teclado

`sdk/keys.ts` resuelve las diferencias entre sistemas:

- `modKey(event)` detecta `⌘` en macOS y `Ctrl` en Windows.
- `letterOf(event)` devuelve la letra en cualquier distribución de teclado.
- `isComposed(event)` indica que la persona todavía está componiendo un carácter, como en japonés. En ese caso, ignora la tecla `Enter`.

## Diferencias con una página web

- Los formularios (`<form>`) no se envían. Usa un botón con `type="button"`.
- Los scripts dentro del HTML no se ejecutan. Usa archivos aparte.
- En una vista con `"header": "own"`, los 44 píxeles superiores mueven la ventana. No coloques botones ahí y deja libre el extremo derecho, donde Tisty indica qué plugin muestra la vista.
- En un bloque, agrega `:root[data-pointed]` junto a `:hover`. El bloque puede aparecer bajo un puntero que no se ha movido.

## Estados de la interfaz

Una vista debe mostrar cuatro estados: cargando, sin datos, con datos y con error. La plantilla incluye los cuatro.
