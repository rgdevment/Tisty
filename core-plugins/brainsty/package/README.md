# Brainsty

Tisty's official plugin that draws the network: your tasks and documents as a
living graph, joined by the links between them. It ships with the installer,
turned on; turn it off and Tisty goes on without the view.

- Walk the network with the arrows, the mouse or the search, and open what you
  find.
- Filter it by kind, state, date or tag.
- Pick a node to read its card: what it is, what points at it and what Tisty
  thinks is alike.

It only reads. What it keeps is four choices of yours: whether the graph turns,
whether its travellers and the agents' files show, and whether the legend is open.
The search and the filters start anew each time.
What you add or link while it is open shows the next time you open it; the names
and colours of your folders and lists change at once. It never reaches the internet.

## What is where

Read `manifest.json` first: what the plugin is, what it adds to Tisty and each
permission it asks for, with its reason.

```text
manifest.json     what it is, what it adds and what it asks for
guide.md          what an assistant reads of it, and guide.en.md and guide.fr.md
locales/          what Tisty says of it without opening it, by language
src/
  view.ts         the page: reads the network and gives the view all it may do
  view.css        how it looks, over what sdk/look.css gives
  ui/             the panels: draw what they are given, and never call Tisty
  ui/graph/       the graph itself, on canvases: sigma, and what is drawn over it
  api/            the calls to Tisty, by name
  core/           its own rules, with no screen: what is hidden, found, alike, and
                  where each node goes, which a worker works out
  words/          what its pages say, by language
tests/            unit, integration and e2e run in Node; those beside them, with
                  Tisty's window
sdk/              how it talks to Tisty and looks like it: do not edit it
package/          what the build leaves, byte by byte what the installer carries
```

There is no `src/index.ts`: nothing of it runs behind the window.

## How it acts

1. Tisty opens `view.html` and keeps it covered until the page asks for the
   network. `src/view.ts` asks for it and for what you left chosen.
2. `src/ui/network.ts` draws the panels and holds what you do on them: what is
   picked, searched and filtered. `src/core/seeing.ts` works out what is seen with
   that. Each change draws the panels again and tells the graph only what is other
   now, so the cursor stays where you write.
3. `src/ui/graph/graph.ts` builds the canvas while a worker, `src/core/layout.worker.ts`,
   finds the place of each node. It moves them as the worker tells.

The page is always in one of four states: reading, with nothing to draw, with the
network, or saying why it could not be read, with a button to try again.

## What comes from Tisty

Tisty still has a brain of its own, and this plugin was made from it. Until that
one goes, these are twins of `app/src/ui/brainsty`, and a fix in one is due in the
other: `src/ui/graph/`, and in `src/core/` the layout, the shape, the filters, the
guesses and the zoom. The drawing of the wait is the one Tisty shows over the
page, and `tests/joining.test.ts` holds them equal.

## Its libraries

[Sigma](https://www.sigmajs.org) draws thousands of nodes on WebGL without holding
the page, and [graphology](https://graphology.github.io) with ForceAtlas2 lays
them out: both would take long to make again, and worse. The build changes the
shaders of sigma so the globe turns, in `src/ui/graph/globe-shader.ts`. All are
MIT, and `package/NOTICES.txt` carries their notices. The panels use none.

## Work on it

```sh
npm ci
npm run build    # leaves the plugin in package/, which is committed with the code
npm run check    # everything a plugin has to pass, with its tests in Node
```

The tests beside those run from `app/`, with `pnpm exec vitest run core-plugins/brainsty`.

`sdk/` is written by `node scripts/plugin-kit.mjs`, from the root of the
repository, and is the same as in `templates/plugin`.

## License

[MIT with the AI Reciprocity Terms 1.0](LICENSE). `sdk/` is the template's, and
stays under MIT alone.

Some of its pieces began in Tisty's own window, which is
AGPL-3.0-only; its author gives these copies under this license. The icons are
Lucide's and Feather's: [icons-notice.txt](icons-notice.txt).

The French words began in the translation of Tisty by
[sebasconvert-tech](https://github.com/sebasconvert-tech).

AI reciprocity (training, research, and study): see [ART.md](ART.md).
