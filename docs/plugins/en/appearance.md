# Appearance

The SDK includes Tisty's styles. A plugin that uses them takes on the person's theme, the light or dark mode, the text size and the accent colour, and updates when they change.

## Use the styles

Link `look.css` in every HTML file and keep the `color-scheme` tag:

```html
<meta name="color-scheme" content="light dark" />
<link rel="stylesheet" href="../sdk/look.css" />
```

Basic HTML elements are already styled: headings, paragraphs, links, buttons, fields and lists. There are also classes for the most common cases:

| Class | Use |
| :-- | :-- |
| `button.main` | The main button |
| `button.plain` | A button that looks like text |
| `ul.rows` | A list with rows |
| `.card` | A box that groups content |
| `.trouble` | An error or a warning |
| `.glyph` | An icon |
| `.scroller` | An area that scrolls on its own |

Your styles always take priority over those in `look.css`.

## Use the colours

Use the `--tisty-*` variables instead of fixed colours:

| Variable | Use |
| :-- | :-- |
| `--tisty-ink` | Main text |
| `--tisty-soft` | Secondary text |
| `--tisty-faint` | Less important text |
| `--tisty-accent` | Interactive or selected elements |
| `--tisty-on-accent` | Text over the accent colour |
| `--tisty-line` | Dividing lines |
| `--tisty-hover` | Background of the element under the pointer |
| `--tisty-panel` | Background of a floating panel |
| `--tisty-hue-teal`, `--tisty-hue-red`… | Colours to tell elements apart |

Do not set a background for the whole interface. Tisty's background changes with the theme and shows behind the plugin.

If you draw on a `canvas`, draw again when `look.changed` arrives.

## Build the interface

`sdk/draw.ts` creates and updates elements without losing the focus or the selection:

```ts
const title = made("h2");
const rows = made("ul", { className: "rows" });
const drawRows = each((task) => task.id, row);

say(title, words.pending);
place(rows, drawRows(tasks, words));
```

| Function | Use |
| :-- | :-- |
| `made` | Creates an HTML element |
| `drawn`, `icon` | Create an SVG element or an icon |
| `say` | Changes the text of an element |
| `name` | Gives an accessible name to a button with no text |
| `place` | Orders the elements inside another |
| `each` | Draws a list and keeps each row by its id |

You can also use another interface library. See [Libraries](libraries.md) first.

## Use the keyboard

`sdk/keys.ts` handles the differences between systems:

- `modKey(event)` detects `⌘` on macOS and `Ctrl` on Windows.
- `letterOf(event)` returns the letter on any keyboard layout.
- `isComposed(event)` says that the person is still composing a character, as in Japanese. In that case, ignore the `Enter` key.

## Differences from a web page

- Forms (`<form>`) are not submitted. Use a button with `type="button"`.
- Scripts inside the HTML do not run. Use separate files.
- In a view with `"header": "own"`, the top 44 pixels move the window. Do not place buttons there, and leave the right end free, where Tisty says which plugin shows the view.
- In a block, add `:root[data-pointed]` next to `:hover`. The block may appear under a pointer that has not moved.

## States of the interface

A view should show four states: loading, no data, data and error. The template includes all four.
