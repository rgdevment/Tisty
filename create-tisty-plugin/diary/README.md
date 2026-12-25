# Diary

A plugin for [Tisty](https://www.tisty.app/) that starts as a copy of its Diary:
a place to write above your days, and a mode of the quick capture.

- Above the days it adds the place to write today and to stick a short note.
- In the quick capture it adds a mode that keeps what you write on today's page.
- What you write and have not sent yet stays on this computer until you send it.

It works on the diary you already have. Tisty keeps the days, draws them, dates
what you write and decides who reads them: the plugin only hands over your words.
It reaches the diary and nothing else, and never the network. It brings no
libraries.

## What is where

Read `manifest.json` first: what the plugin is, what it adds to Tisty and each
permission it asks for, with its reason.

```text
manifest.json     what it is, what it adds and what it asks for
CHANGELOG.md      what changes in each version, for whoever uses it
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
sdk/              how it talks to Tisty and looks like it: build on it, do not edit it
```

## How it acts

1. You write above the days. `src/ui/composer.ts` hands the entry to
   `src/sheet.ts`, which adds it to today through `src/api/diary.ts`.
2. If today is not the page on screen, Tisty takes you to it.
3. If Tisty says no, the box says why and your words stay in it. If Tisty is
   busy, the entry waits its turn there, even once you leave the page.

The quick capture goes by `src/index.ts` and `src/handlers/keep-capture.ts`, and
Tisty shows the reason when it was not kept.

## What it takes to try it

Three of its permissions are risky: to draw a document that is not its own, to
open your diary and to add a mode to the quick capture. When you install it from
its folder, Tisty says what each one means and gives it only with your yes.

Where both are installed, Tisty asks which of the two Diaries opens your days, and
you change it in Settings › Plugins. What you wrote stays the same.

## Work on it

You need [Node](https://nodejs.org) 22.18 or later. You do not need Tisty's code.

```sh
npm install
npm run build    # leaves the plugin in package/
npm run check    # everything a plugin has to pass
npm run update   # brings the last sdk/ Tisty published, for you to look at
```

How to talk to Tisty, test it and offer it to others is in
[sdk/README.md](sdk/README.md).

## License

What came from Tisty's Diary is under [MIT](LICENSE) together with the
[AI Reciprocity Terms](ART.md), `LicenseRef-ART-1.0`. Those terms travel with
every copy or substantial part of that code, so keep both files and the line of
its author, and leave `license` in `manifest.json` as it is while that code is
there. Together they are not an open source license as the OSI defines it: read
[ART.md](ART.md) before you offer your plugin. What you write is yours.
`sdk/` is MIT, and the icons are Lucide's, under the ISC License:
[icons-notice.txt](icons-notice.txt).

To start with no terms but your own, start from the template:
`npm create tisty-plugin my-plugin`.
