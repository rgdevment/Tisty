# Diary

Tisty's official plugin for the diary. It ships with the installer, turned
on; turn it off and your days stay where they are, as Markdown.

- Above the days it adds the place to write today and to stick a short note.
- In the quick capture it adds the Diary mode.

Tisty keeps the days, draws them, dates what you write and decides who reads
them: the plugin only hands over your words. It reaches the diary and nothing
else, and never the network. It brings no libraries.

What you write and do not send stays on this computer, in the plugin's own
place, until you send it or empty the box. There is one draft for the whole
diary; it is never synced, and it goes with the plugin when you remove it.

## What is where

Read `manifest.json` first: what the plugin is, what it adds to Tisty and each
permission it asks for, with its reason.

```text
manifest.json     what it is, what it adds and what it asks for
locales/          what Tisty says of it without opening it, by language
src/
  index.ts        behind the window: gives the quick capture to its handler
  handlers/       behind the window: one file for each thing Tisty asks
  sheet.ts        above the days: joins what Tisty says with what is drawn
  sheet.css       how the place to write looks, over what sdk/look.css gives
  ui/             above the days: draws, and never calls Tisty
  api/            the calls to Tisty, by name
  core/           what an entry is, with no screen and no Tisty
  words/          what its pages say, by language
tests/            unit, integration and e2e
sdk/            what comes from Tisty: do not edit it
package/          what the build leaves, byte by byte what the installer carries
```

## How it acts

1. You write above the days. `src/ui/composer.ts` hands the entry to
   `src/sheet.ts`, which adds it to today through `src/api/diary.ts`.
2. If today is not the page on screen, Tisty takes you to it.
3. If Tisty says no, the box says why and your words stay in it. If Tisty is
   busy, the entry waits its turn there, even once you leave the page.

The quick capture goes by `src/index.ts` and `src/handlers/keep-capture.ts`, and
Tisty shows the reason when it was not kept.

The box is always in one of four states: empty, written, being kept, or not kept
and saying why. All it reads is its own draft, never your days.

`src/api/unsaved.ts` keeps the draft: after a pause in the typing, when you go
elsewhere, and when Tisty is about to let the page go. Sending an entry takes it
off the draft at once, and it comes back if Tisty says no. Another page of the
diary finds the draft when you turn to it; if both were written at once, the box
shows the two. While the draft cannot be read, what you write is kept apart, and
the box joins the two once it can.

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

Some of its styles and pieces began in Tisty's own window, which is
AGPL-3.0-only; its author gives these copies under this license. The icons are
Lucide's, under the ISC License: [icons-notice.txt](icons-notice.txt).

The French words began in the translation of Tisty by
[sebasconvert-tech](https://github.com/sebasconvert-tech).

AI reciprocity (training, research, and study): see [ART.md](ART.md).
