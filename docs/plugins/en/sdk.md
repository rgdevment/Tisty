# SDK

The SDK is the folder `sdk/` of the template. It holds the functions to communicate with Tisty, build the interface and test the plugin. It is not modified: it is updated with `npm run update`.

## Files

| File | Content |
| :-- | :-- |
| `bridge.ts` | Calls, commands, events and errors |
| `draw.ts` | Creating and updating the interface |
| `keys.ts` | Keyboard on Windows and macOS |
| `line.ts` | Order and repetition of asynchronous work |
| `look.css`, `look.ts` | Tisty's styles and colours |
| `api.d.ts` | Types of the API and of the manifest |
| `rules.json` | Permissions, limits, categories and licences |
| `simulated.mjs` | The simulated Tisty of the tests |
| `check.mjs` | What `npm run check` runs |

## bridge.ts

| Function | Description |
| :-- | :-- |
| `call(method, parameters)` | Makes a call to Tisty. Returns the answer or throws `Refused`. |
| `hello` | Promise with the initial data: the authorized permissions, the language, the colours and which part of the plugin was opened. |
| `onCommands(functions)` | Registers one function for each command of the manifest. |
| `onAsked(method, function)` | Registers the response to an event or a request from Tisty. |
| `Refused` | Error of a refused call. `why` gives the reason and `data`, the details. |
| `saidOf(error, texts)` | Returns the text of the error for the person. `texts` lets you replace it for some reasons. |
| `decline(reason)` | Refuses a request from Tisty with `busy`, `full`, `too-big`, `unfit` or `absent`. |
| `unminded(promise)` | Ignores the error of a call and leaves it in the console. |

## draw.ts

| Function | Description |
| :-- | :-- |
| `made(tag, properties, …children)` | Creates an HTML element. |
| `drawn(tag, attributes, …children)` | Creates an SVG element. |
| `icon(…strokes)` | Creates an icon as tall as the text next to it. |
| `searchField(properties)` | Creates a search field without autocorrection. |
| `say(element, text)` | Changes the text of an element. |
| `name(element, text)` | Sets the accessible name of an element with no text. |
| `place(container, elements)` | Places the elements in order and keeps the focus. Skips those that are `null`. |
| `each(key, create)` | Draws a list and keeps each element by its key. |
| `isPlacing()` | Says whether `place` is moving elements. Use it so as not to save on a `blur` caused by that move. |

## keys.ts

| Function | Description |
| :-- | :-- |
| `onMac()` | Says whether the system is macOS. |
| `modKey(event)` | Says whether `⌘` is pressed on macOS, or `Ctrl` on Windows. |
| `letterOf(event)` | Returns the letter of the key on any layout. |
| `isComposed(event)` | Says whether the person is composing a character. |

## line.ts

| Function | Description |
| :-- | :-- |
| `oneAtATime(function)` | Returns a version that does not run in parallel. If it is asked for again while it runs, it repeats once at the end. |

## simulated.mjs

| Function | Description |
| :-- | :-- |
| `tisty(t, options)` | Opens the built plugin in a simulated Tisty. The options are `answers`, `without`, `language` and `uses`. |
| `refuses(reason, data)` | Creates an answer that refuses the call. |
| `eventually(condition, text)` | Waits up to 5 seconds until the condition is met. |

[Tests](tests.md) explains how to use them.

## Commands

| Command | Description |
| :-- | :-- |
| `npm run build` | Builds the plugin in `package/`. |
| `npm test` | Runs the tests on the built plugin. |
| `npm run types` | Checks the types. |
| `npm run check` | Builds and checks everything the directory requires. |
| `npm run update` | Downloads the last published version of the SDK. |

## Structure of the project

| Folder of `src/` | Content | May use |
| :-- | :-- | :-- |
| `handlers/` | One function for each command or request from Tisty | `api/`, `core/`, `words/`, `sdk/` |
| `ui/` | The interface, with no calls to Tisty | `core/`, `words/`, `sdk/draw.ts`, `sdk/keys.ts` |
| `api/` | The calls to Tisty | `core/`, `sdk/` |
| `core/` | Your own logic, with no interface or calls | Libraries that compute |
| `words/` | The texts of each language | Nothing |

`npm run check` checks this structure. The HTML files and their `.ts` join all the parts.
