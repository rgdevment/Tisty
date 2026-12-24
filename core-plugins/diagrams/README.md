# Diagrams

Tisty's official plugin for diagrams: it draws the `mermaid` and `mmd` blocks of
a document, opens each in a window to work on it by hand or in its text, and
gives the drawing for paper, Word and what is shared. Turn it off and no
document loses a word.

It writes only the block you work on, when you press Save, and never reaches the
network.

## What is where

Read `manifest.json` first: what the plugin is, the block it draws and each
permission it asks for, with its reason. Its long list of `bundles` names every
library in the window.

```text
manifest.json     what it is, what it adds and what it asks for
locales/          what Tisty says of it without opening it, by language
starts/           what each new diagram begins with, by language
src/
  block.ts        in a document: the drawing in its place, with its buttons
  window.tsx      in its own window: where a diagram is worked on
  picture.ts      out of sight: the drawing for paper, Word and what is shared
  ui/             draws, and never calls Tisty
  ui/studio/      the diagram studio, copied from Tisty: see below
  api/            the calls to Tisty, by name, and the Mermaid it lends
  core/           which words are drawn, how Mermaid is set, the ways to export
  words/          what its pages say, by language
tests/            unit, integration and e2e
sdk/              what comes from Tisty: do not edit it
package/          what the build leaves, byte by byte what the installer carries
```

## How it acts

1. Tisty opens `src/block.ts` over a block. It reads the words and draws them:
   mind maps, tables, flows and classes with the studio, and every other kind
   with Mermaid. Words that draw nothing are shown as code.
2. "Open" asks Tisty for the window, `src/window.tsx`. Each change by hand
   rewrites the Mermaid text, and Save writes it back to the document. If the
   block changed there meanwhile, the window asks which of the two stays.
3. "Export" offers the same ways out in both. Tisty saves the file or fills the
   clipboard.

## The studio is a copy, for now

`src/ui/studio/` and `src/words/studio/` are Tisty's own diagram studio, copied
from `packages/tisty-diagrams` and `locales/`. Tisty still carries its own. When
it no longer does, that one goes and this stays as the only one, to be laid out
as the rest of the plugin. There it is under AGPL-3.0-only, as the
rest of Tisty; its author gives this copy under this plugin's license.

Until then, change it in `packages/tisty-diagrams` first and bring it here whole:
`app/src/tests/diagramsPluginStudio.test.ts` fails when the two part. Three files
are apart on purpose, and it says why: `macKeys.ts`, `starting.ts` and
`words.ts`.

Its code is left out of the 80 % the tests of a plugin must reach, by `tistyCopies`
in `package.json`, since it is tested where it comes from. Tisty reads that field
only in its own plugins, so in yours it does nothing: all your code counts. It
goes with the other studio.

## Its libraries

- **React Flow**, and the **React** it is made with, only in the window: they
  carry the canvas where shapes are moved, joined and sized. The block and the
  picture are drawn without them.
- **Mermaid** is not in the package. The manifest declares `mermaid@12` in
  `uses`, and Tisty lends the one copy it carries.
- **Tailwind** is there only to build the window: the studio is written with its
  classes, as Tisty is.

## Work on it

```sh
npm ci
npm run build    # leaves the plugin in package/, which is committed with the code
npm run check    # everything a plugin has to pass, with its tests
```

`sdk/` is written by `node scripts/plugin-kit.mjs`, from the root of the
repository, and is the same as in `templates/plugin`.

## License

[MIT with the AI Reciprocity Terms 1.0](LICENSE). `sdk/` is the template's, and
stays under MIT alone.

The licences of its libraries go in the package, in `NOTICES.txt`.

The French words began in the translation of Tisty by
[sebasconvert-tech](https://github.com/sebasconvert-tech).

AI reciprocity (training, research, and study): see [ART.md](ART.md).
