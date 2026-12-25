# Ideas

Tisty's official plugin for Ideas: loose ideas as notes on one wall. It ships
with the installer, turned on; turn it off and the sheet stays where it is, as
Markdown.

- Write, sort and remove notes, or mark off what an assistant says is old.
- Turn an idea into a task, or file it in a document or on a day of the diary, and
  open where it went.
- Read the wall of a locked or archived sheet, and of any document whose front
  matter says `view: notes`.
- In the quick capture it adds the Idea mode.

Tisty keeps the sheet, holds an idea to 140 characters and carries it to where
it goes in one step. The plugin never reads the diary, reads a task only when the
mark on an idea points to it, and never reaches the network. It brings no
libraries.

## What is where

Read `manifest.json` first: what the plugin is, what it adds to Tisty and each
permission it asks for, with its reason.

```text
manifest.json     what it is, what it adds and what it asks for
locales/          what Tisty says of it without opening it, by language
src/
  index.ts        behind the window: gives the quick capture to its handler
  handlers/       behind the window: one file for each thing Tisty asks
  sheet.ts        the wall: joins what is read with what is drawn and what the person can do
  sheet.css       how the wall looks, over what sdk/look.css gives
  ui/             the wall: draws what it is given, and never calls Tisty
  api/            the calls to Tisty, by name; keeper.ts keeps each change until it is written
  core/           its own rules, with no screen and no Tisty: ideas, marks and their order
  words/          what its pages say, by language
tests/            unit, integration and e2e
sdk/              how it talks to Tisty and looks like it: do not edit it
package/          what the build leaves, byte by byte what the installer carries
```

`tests/sheet.md` and `tests/sheet.json` are read by Tisty's own tests too, so that
both read a sheet alike.

## How it acts

1. You write on a note. `src/ui/sticky.ts` tells `src/sheet.ts`, which makes a
   change and gives it to `src/api/unsaved.ts`.
2. The keeper leaves the words with Tisty at once, and writes them when you
   pause. If someone else wrote first, it reads the sheet again and makes your
   change on the newest words.
3. `src/ui/wall.ts` draws what there is now. `src/ui/hanging.ts` keeps each note
   as it was and changes only what differs, so the cursor stays where you are
   writing.

The page is always in one of four states: reading, with no ideas, with ideas, or
saying why it could not. What was already read stays on the wall when reading it
again fails.

A sheet past what Tisty gives in one answer is read part by part. The wall shows
all of it and says that it can only be read there: Tisty writes a sheet over the
words it gave whole.

## Work on it

```sh
npm ci
npm run build    # leaves the plugin in package/, which is committed with the code
npm run check    # everything a plugin has to pass
```

`sdk/` is written by `node scripts/plugin-kit.mjs`, from the root of the
repository, and is the same as in `templates/plugin`.

## License

[MIT with the AI Reciprocity Terms 1.0](LICENSE). `sdk/` is the template's, and
stays under MIT alone.

Some of its styles and pieces began in Tisty's own window, which is
AGPL-3.0-only; its author gives these copies under this license. The icons are
Lucide's, under the ISC License: [icons-notice.txt](icons-notice.txt).

The French words began in the translation of Tisty by
[sebasconvert-tech](https://github.com/sebasconvert-tech).

AI reciprocity (training, research, and study): see [ART.md](ART.md).
