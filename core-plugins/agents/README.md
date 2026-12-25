# Agents

Tisty's official plugin for assistants: their rules, skills, hooks and memory,
kept in the AGENTS folder and written to each assistant's files only after the
person approves them.

- Over each file, a card: whom it reaches, where it is written, how it stands and
  how much it is used.
- When a file changed outside Tisty, compare it there and choose which side stays.
- Copy a rule to an assistant, change whom a skill is for, register a hook,
  try it once or take it out.
- In the sidebar, the AGENTS folder by skills, rules and hooks.

Tisty draws the first line of the card, every question and every row: the plugin
asks, and nothing is written outside Tisty without a yes to what Tisty shows. It
never reaches the network and brings no libraries. Turned off, the files already
written stay as they are.

## What is where

Read `manifest.json` first: what the plugin is, what it adds to Tisty and each
permission it asks for, with its reason.

```text
manifest.json     what it is, what it adds and what it asks for
locales/          what Tisty says of it without opening it, by language
guide*.md         what an assistant reads of it, behind mcp.guide
src/
  index.ts        behind the window: the commands of the sidebar and when it changes
  handlers/       create.ts makes what each + asks for; show-tree.ts tells the rows
  card.ts         the card: joins what is read with what is drawn and what a person can do
  card.css        the sheets of ui/, one for each part, over what sdk/look.css gives
  ui/             the card: draws what it is given, and never calls Tisty
    facts.ts      whom it reaches, where it is written and how it stands
    outside.ts    a file changed outside Tisty, and which side to keep
    hook-*.ts     where a hook runs, its grade, one try and the entry it came from
    parts.ts      a line, a button and what more than one of the others draws
    folding.ts    what opens under a button, and Escape
    saying/       the sentences that need both a rule and the words
  api/            the calls to Tisty, by name; card.ts and sidebar.ts read all of theirs
  core/           its own rules, with no screen and no Tisty
  words/          what the card says, by language, its dates and its numbers
tests/            unit, integration and e2e, in Node and in a real browser
sdk/              how it talks to Tisty and looks like it: do not edit it
package/          what the build leaves, byte by byte what the installer carries
```

## How it acts

1. Tisty opens the card with the document it is over, and tells it again each time
   that changes. `src/card.ts` reads it through `src/api/card.ts`; of several
   answers on the way, only the last one asked for counts.
2. `src/ui/card.ts` draws what there is now. Each part makes its elements once and
   changes only what differs, so the focus, what is selected and what is open stay
   where they were.
3. A person presses a button. The part calls one of the actions `src/card.ts` gave
   it, and Tisty is asked within that same click: later than a second, it takes
   no question. Meanwhile what writes is disabled.
4. Tisty asks the person. When it is done, the card reads its document again and
   tells the sidebar its rows.

Whatever Tisty refuses is said on the card, in Tisty's own words when it sends
them. What was read before stays, and what could not be read can be tried again.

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
