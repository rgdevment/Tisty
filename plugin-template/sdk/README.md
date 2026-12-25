# How to write a plugin for Tisty

This folder comes from Tisty, and each plugin carries its own copy. Build on it
from `src/`, and do not write in it: `npm run update` brings the last one Tisty
published, and stops at a file you changed.

- To add to what it does, wrap it: a file of `src/api/` around `call`, a part of
  `src/ui/` around `made`.
- To change how something looks, write it in your own style sheet. Yours always
  wins over `look.css`.

- [What it can add](#what-it-can-add)
- [Make it yours](#make-it-yours)
- [Let it be found](#let-it-be-found)
- [Where each thing goes](#where-each-thing-goes)
- [Talk to Tisty](#talk-to-tisty)
- [Draw](#draw)
- [Look like Tisty](#look-like-tisty)
- [Say it in each language](#say-it-in-each-language)
- [Test it](#test-it)
- [Check it](#check-it)
- [Libraries](#libraries)
- [Keep up with Tisty](#keep-up-with-tisty)
- [Offer it to others](#offer-it-to-others)
- [What is in this folder](#what-is-in-this-folder)
- [License](#license)

## What it can add

Choose first where the person will find it. Each one goes in `contributes`, in
`manifest.json`, under a permission of its own:

| `contributes` | Where the person finds it | What your code gets | It asks for |
| :-- | :-- | :-- | :-- |
| `commands` | The palette | `command.run` in `index`, with the `doc` they are reading, if any | `ui.commands` |
| `bars` | The menu of a document, a task, a folder, a list or your own entry in the sidebar, as `where` says | One of your `commands` runs, with the `doc`, `task`, `folder`, `list` or `view` | `ui.bars`, `ui.commands`, and `docs.read` or `tasks.read` to see what it is on |
| `views` | An entry in the sidebar, with a number beside it if you like, that opens a page | Nothing: the page reads what it shows | `ui.views` |
| `blocks` | Inside a document, in the place of a code fence of your own | `block.get` gives its text; only a window of its own may write it | `ui.blocks`, and `blocks.write` to write |
| `create` | The menus that make a document or insert in one | Nothing: Tisty writes one of your files of `starts/` | `ui.blocks` |
| `settings` | Settings › Plugins, drawn by Tisty | `settings.get`, and `settings.changed`. Of a `secret`, only whether there is one: `network.fetch` sends it | `settings.own`; a secret also needs `network.fetch` |
| `sheets` | A whole document of one type, yours or another's | `hello` and `sheet.changed` say which | `ui.sheets` and `docs.read`; for another's, `ui.sheets-others`, `docs.read` and `docs.write` |
| `captures` | A mode of the quick capture | `capture.keep`, with what they wrote | `ui.capture` |
| `cards`, `trees` | Only over the documents of the AGENTS folder, and in its rows of the sidebar, once the person chooses your plugin to show it | `hello` and `card.changed`; `tree.show` draws the rows | `ui.cards` and `docs.read`; `ui.trees` |

`PluginManifest`, in `api.d.ts`, names the type of each, with the rest it takes.
The icons are in `rules.json`, under `manifest`.

- **Which task or document is open is told only as a view opens or a command
  runs**, and only when your plugin may read it: a view gets it in `near`, and a
  command gets an `id`. No call asks it, and nothing tells you when the person
  moves to another.
- **A command opens no view and shows no words of its own.** It answers with
  what it did: a task or a text written, a number beside your entry
  (`ui.setItems`, up to 9,999), or a notice (`notices.show`, one in 30 seconds
  and 30 a day).
- **When a command throws**, Tisty tells the person that your plugin did not do
  it, and why only if what stopped it was a refusal of Tisty's.
- **Your pages do not hear each other.** Pass it on with `store.set`, and read
  it again when the page is shown.

An option in the menu of a document takes these in the manifest, and a handler
that is told which one:

```json
"commands": [{ "id": "count", "title": "Count its words" }],
"bars": [{ "id": "count", "title": "Count its words", "where": "doc", "command": "count" }]
```

```ts
onCommands({ count: ({ doc }) => count(doc) }); // no doc: it was run from elsewhere

// In a file of api/. What does not fit in `body` goes on with next, sent as after.
const { title, body, next } = await call("docs.get", { id: doc });
```

To follow it from then on, ask for `events.hear` of `docs` and read it again when
`events.changed` comes: it does once what the person writes is saved. What Tisty
works out of a document, such as how many words it has or what cites it, is in
`links.getCard`, under `links.read`.

### A block

It stands in a document in the place of a fence whose language is your id, a
colon and a name, and what is in the fence is all it has:

````text
```my-plugin:steps
[x] Buy paint
[ ] Paint
```
````

- `entry` is its page in the document. It reads the fence with `block.get`, says
  its height with `block.resize` and draws again on `block.changed`. **It cannot
  write**, and neither can a press on it: `block.open` opens the window, from a
  button of yours too, so that the keyboard reaches it.
- `window` is another page, where the block is worked on. It writes the fence with
  `block.update`, under `blocks.write`, or shows the person the change with
  `block.propose` when `block.get` says `asks`. Tisty then draws the block in the
  document again, with the new words. Refused as `changed`, the document says
  something else by now: read it with `block.get` before you write.
- `picture` is a third one, out of sight, that answers `block.draw` for paper and
  for the documents that leave Tisty.
- `starter` is what the fence holds when the person inserts a new one, from the
  menu that inserts in a document. It offers each block without your asking.

## Make it yours

1. Run `npm create tisty-plugin my-plugin`, and `git init` and `npm install` in
   that folder. Its name is the id of your plugin.
2. In `manifest.json`, write what it does in `description`, and your page and
   repository if you left them out. `package.json` says the same version and
   license, and has a `description` too.
3. There too, say how it is found: see [Let it be found](#let-it-be-found).
4. Write the README anew: it travels in your package. Of `src/`, `locales/` and
   `tests/` keep the shape and write the rest over: `sdk/` needs none of it.
5. Change what the plugin adds, in `contributes`, and what it asks for, in
   `permissions`. A person reads each `why` before they give it, so ask for
   little and say what for. What it can do without is `"required": false`.

A plugin that explains itself to assistants adds a `guide.md` and asks for
`mcp.guide`. One without the other is refused. It holds up to 24,000 characters,
and `guide.es.md`, `guide.en.md` and `guide.fr.md` say it in each language.

From a folder or a `.zip`, whoever installs your plugin accepts each risky or
critical permission on its own. To be listed in Community, a person of Tisty
decides on those first; `npm run check` tells you which of yours are.

After a change, build again, remove the plugin in Settings › Plugins and install
the folder again. Removing it deletes what it saved, not your tasks or
documents.

## Let it be found

Four fields of `manifest.json` say what your plugin is before anyone installs it:

- `description`: one line, for the list.
- `categories`: one or two of those in `categories`, in `rules.json`. Tisty writes
  their names. `npm run check` asks for them, and fails for one that is not there.
- `keywords`: up to 8 words of yours, for whoever searches. What no category says
  goes here, as `git`.
- `about`: what it does, for whoever wants to read more, in up to 1,000 characters
  of plain text. A blank line parts its paragraphs.

`keywords` and `about` are optional, and go in `locales/` for each language, as
`description` does.

## Where each thing goes

A plugin has no server of its own. On screen it has a page for each view, sheet,
card or block of the manifest. Behind the window runs `index`, never shown, which
hears what Tisty asks: a plugin that adds no commands, captures or `trees`, and
hears of nothing out of sight, goes without it. All they do goes through Tisty.

Tisty opens `index` when it is needed and closes it a minute after its last call,
so what it holds only in memory is lost, a timer or a draft included: keep it
with `store.set`, or say `"awake": true` in the manifest to be open all along.
Say it too when you have views but no commands or `trees`, and want to hear of
changes with none of them open: without it, only an open view hears.

| Folder of `src/` | What it does | What it takes from |
| :-- | :-- | :-- |
| the pages | Join the rest, and hold no work of their own | all of them, and `sdk/` |
| `handlers/` | One file for each thing Tisty asks | `api/`, `core/`, `words/`, `sdk/` |
| `ui/` | Draws what it is given | `core/`, `words/`, `sdk/draw.ts`, `sdk/keys.ts` |
| `api/` | The calls to Tisty, by name, and what one needs over time, as a pause or a second try. What the person wrote waits in `unsaved.ts` until Tisty takes it | `core/`, `sdk/` |
| `core/` | Your rules: a value in, a value out, and nothing of the screen | a library that computes |
| `words/` | What your pages say, a file for each language | nothing |

- Any of them may import the types of `tisty-api`.
- Nobody imports a page, and only `api/` takes `call` from `sdk/`. `npm run
  check` holds all of this.
- Work that takes long, such as laying out a graph, goes in a worker beside its
  rule in `core/`. On a Mac your page shares its process with Tisty's window, so
  what holds your page holds Tisty.
- A new command is a file in `handlers/` and a line in `index.ts`.
- A page where the person writes keeps each change until Tisty says it is done,
  and sends one at a time. A block's window also says with `block.hold` that one
  is left, so Tisty asks before it closes. A sheet that draws the document itself
  gives it to `sheet.hold`, and Tisty saves it if the page goes. Any other page
  keeps it with `store.set`.

## Talk to Tisty

```ts
// In a file of api/
const { items, next } = await call("tasks.list", {}); // ask Tisty for something

// In a page
const { permissions } = await hello; // what the person gave, and which page this is
onCommands({ "add-review": addReview }); // a handler for each command
onAsked("events.changed", refresh); // anything else Tisty asks of a page
```

`TistyMethods` and `PluginMethods`, in `api.d.ts`, hold every call, with what it
takes, what it gives and the permission it needs. All of the above comes from
`sdk/bridge.ts`. How long or how big each argument may be is in `rules.json`,
under `calls`. What passes it is refused as `too-big` or as `invalid`, as each
call says, in Tisty and in the one of your tests.

A task made from a web page takes its address as `source`, and one page makes one
task: a page that has one already gives it back, with `created` as `false`. Tisty
keeps the address whole in the task, where the person reads it: never send one
with a key in it, or a link that works once. It is rare, but if two computers
make the task of one page almost at once, before they sync, both may stay.

A setting of kind `list` lets the person choose one of the lists your plugin
reaches: `settings.get` gives its id, or `null` until they do.

A key or a password goes in a setting of kind `secret`, never in one of `text`,
which your code would read. It names one `host`, which has to be among those of
`network.fetch`, and Tisty sends it there for you:

```ts
await call("network.fetch", {
  url: "https://api.example.com/user",
  secret: { as: "bearer", setting: "token" },
});
```

`settings.get` says only `true` or `false` of it. With none saved, or one saved
for another host, the call is refused as `unfit`, of cause `unset`: tell the
person, and offer to open your settings.

### When it says no

- Any call may be refused, and then it throws a `Refused`: the person may take
  away any permission, at any time. Decide on `why`; its words change with the
  language and the version.
- Turn it into words in one line: `saidOf(error, words().reasons) ??
  words().failed`. `reasons` holds a sentence of yours for the reasons where it
  says more than Tisty's own, such as `{ full: "Take a note out first." }`; leave
  it out if you have none. Tisty has a sentence for each reason, so `failed` is
  for what it did not refuse, as a mistake of your own.
- When what the person wrote may be lost, say that first, whatever the reason.
- `unminded(call(…))` lets a refusal go, for what Tisty tells by itself, as when
  `ui.open` is denied. Never for `block.hold` or `sheet.hold`, which keep what the
  person wrote.
- A person who says no to what a call asks them is no error: the call answers
  `declined`. Leave things as they were, and do not ask again by yourself.
- What was read before stays on screen when reading it again fails.

### When it answers

- Reads take turns, two at a time, since Tisty runs four calls of a plugin at
  once. The rest goes at once, save `ui.setItems` and `tree.show`, which go in
  order. What finds Tisty busy waits for its place by itself: a refusal as `busy`
  is one that waited in vain, or one of `block.hold`, `sheet.hold` and the like
  that a newer one replaced.
- A read gives up after 35 seconds, more than Tisty takes to refuse one that is
  late. What writes, and what waits for the person, never gives up: made again,
  it would be done twice.
- `network.fetch` does give up, after eight seconds: what it sends may have
  arrived though it is refused as `failed`.
- What you write to one place is written in the order you sent it. A page sends
  16 at a time, and Tisty keeps up to 256 of a plugin in line: the next one is
  refused as `busy`.
- A list comes some at a time: `next` says where to go on, as the template's
  `src/api/tasks.ts` does. A call that takes no `after` gives its whole list at
  once.
- An answer may bring more in a later version: another field, or another word in
  a list of them. Read what you know, with a `default` in each `switch`.
- A message of more than 1,000,000 characters is refused as `too-big`. Quotes
  and line breaks count twice, since each travels escaped.

### When it asks

- Listen before you wait for anything: Tisty tells each change once.
- Answer within ten seconds, eight for `block.draw` and sixty for the calls of
  `share`. Past that, a command is told to the person as failed. Its time stops
  while they answer a question of Tisty's, and then starts again whole.
- Do the long work after, as `oneAtATime` in `line.ts` does: asked many times
  while it runs, it runs once more at the end.
- To say no to what Tisty asks, call `decline` with `busy`, `full`, `too-big`,
  `unfit` or `absent`. Whatever else is thrown is told as `failed`, and never
  why.

### In the page

- Put what a person wrote as text, never as HTML: a task may be called anything.
- Tisty serves your page its own files and nothing from other sites. A script
  inside the HTML does not run: keep it in a file of its own.
- A `<form>` does nothing: Tisty's isolation stops it before its `submit` event.
  Use a `type="button"`, its click and the Enter key, unless `isComposed(event)`,
  in `sdk/keys.ts`: that Enter chooses a word, as in Japanese.
- A block's page may appear under a mouse at rest, and then nothing in it
  matches `:hover` until the mouse moves. Tisty sets `data-pointed` on `<html>`
  meanwhile: write `:root[data-pointed]` beside the `:hover` that shows your
  buttons.

## Draw

A part of a page makes its elements once and gives back what draws it each time,
as the template's `src/ui/task-list.ts` does: what is there stays, and only what
changed is touched. `sdk/draw.ts` has all it takes:

- `made` and `drawn` make an element, of the page or of a picture. `icon` makes
  one from its lines, as tall as the words beside it.
- `searchField` makes a field to look for something, where macOS is asked to
  correct nothing.
- `say` puts words in one. `name` gives them to one that shows none, as a button
  with only an icon.
- `place` leaves in one the parts of now, in their order. The one that holds the
  focus keeps it, so nobody loses the place where they were writing.
- `each` draws the rows of a list, and keeps each by its id while it is there. A
  row that is written in or pressed needs it; one only read can be made anew.

A shortcut asks `sdk/keys.ts`: `modKey(event)` is Command on a Mac and Ctrl
elsewhere, `letterOf(event)` is its letter on any keyboard, and `onMac()` tells
which one to write.

When `place` takes out what holds the focus, Windows tells `blur` and macOS does
not. If you save on `blur`, do nothing while `isPlacing()` is true: the person did
not leave.

## Look like Tisty

Link `look.css` and your page looks like Tisty: its letters, buttons, fields,
rows, cards and icons, and the thin bar of what scrolls, be it the page or
whatever has the class `scroller`. It follows by itself the look, the tone, the
light or the dark, the size of the words and the theme the person picks.

- Paint no ground of your own: what lies behind your page changes with the look,
  and shows through.
- Keep `<meta name="color-scheme" content="light dark">` in each page: without it,
  a dark Tisty shows it over white until the bridge dresses it.
- Take each colour from a `--tisty-*`, never one written by hand. They are the
  `Look` of `api.d.ts`, with its `Theme` and its `Hues`: `--tisty-ink`,
  `--tisty-hue-teal`, `--tisty-on-accent` over the accent, `--tisty-block` behind
  a block at the side, `--tisty-shade` under what rests on the page.
- With `"header": "own"` your page draws the header of its view. The top 44 px
  still move the window, so your page never gets the pointer there: nothing can
  be pressed, nor a `title` read. Tisty writes at their right end which plugin
  shows the view: leave that end free.
- Never ask which look it is. There will be others.
- Every rule of `look.css` weighs nothing, so one of yours always wins.
- What you draw by hand, as in a canvas, hears `look.changed` and draws again.

A view says when it is loading, when there is nothing, what it read and what
failed.

## Say it in each language

- `locales/` is what Tisty says of your plugin without opening it: its name, the
  titles of what it adds and the reason of each permission. There is one file
  for each language Tisty speaks, `en`, `es` and `fr`.
- `src/words/` is what your pages say once open: a `.ts` for each language, of the
  type `Words`, so a missing one is an error. What varies is a function, as
  `count(tasks)`.

Each title goes by the id of what it names, under `commands`, `views`, `bars` and
so on, as `PluginLocale` says in `api.d.ts`. Each reason goes under `permissions`,
by its id. If you ask for one permission
twice, add what narrows it, as the manifest writes it:

```json
"permissions": {
  "tasks.read": "Mostrar tus tareas abiertas.",
  "events.hear event:tasks": "Mantener la lista al día cuando cambia una tarea."
}
```

## Test it

Every plugin has the three kinds, as `*.test.ts` for Node's own test runner:

- `tests/unit/`: your rules and your words, with no page.
- `tests/integration/`: each call to Tisty, once answered and once denied,
  because a person may take any permission away.
- `tests/e2e/`: what a person does from beginning to end.

The last two open the package your build left, in a real browser, under Tisty's
isolation and with your permissions; a block opens inside a document. That Tisty
is `simulated.mjs`. It is not the app: what only Tisty can show, look at in
Tisty. A permission that only part of a call needs is not missed here either:
refuse that part yourself, with `answers`. So do with a call no one can reach
once its permission is gone: `refuses("denied")`.

```ts
const mine = await tisty(t, { without: ["tasks.write"], answers: { "tasks.list": TASKS } });
const view = await mine.open("view.html"); // a frame of Playwright's
await mine.command("add-review"); // whether the plugin did it
await mine.command("count", { doc: "2026-01-01-notes.md" }); // on a document
await mine.ask(view, "events.changed", { kind: "tasks", items: [], more: true });
const index = await mine.open("index.html"); // the page that runs the commands
mine.calls; // what it asked Tisty, and what was refused
await eventually(() => mine.asked("tasks.create").length === 1, "the task is added");
```

`answers` gives a value, or a function of the arguments; `refuses("busy")`
refuses a call with that reason. Your editor tells you when an answer is not one
Tisty gives. A call you give no answer to gets the one of a Tisty with nothing
written yet, which refuses as `missing` what is asked by its id. It remembers
what you keep with `store.set`, and nothing else: for a task, a document or a
block that changes, answer from a value of your test, as the one in `tests/e2e/`
does. A library named in `uses` draws a square, unless you give its file:
`uses: { "mermaid@12": "path/to/library.js" }`. A sheet with no document yet is
`mine.open("sheet.html", { sheet: { doc: null } })`, and a view opened beside a
document, `mine.open("view.html", { near: "2026-01-01-trip.md" })`: `near` comes
only if your plugin may read it, as in Tisty. Nobody has saved a secret there,
so `network.fetch` with one is refused as `unfit`, of cause `unset`: to test it
saved, answer that call yourself. So do with `tasks.create`, to test a page that
has a task already.

Run `npm run build` and then `npm test` while you write them. They have to run
80 % of your code: of the lines of `src/` that go in the package, those that ran
in any of the three. Libraries and this folder do not count, and code that runs
in a worker counts only when a unit test runs it.

`npm run check` stops a test that takes over five minutes, and it fails. Node 22
counts a whole file so, all its tests together; a later one, each test. Split a
file that comes close: a busy computer opens each browser slowly.

## Check it

`npm run check` installs without install scripts, builds, and holds the plugin
to its structure, its types, its size, the permissions it uses, its tests and
Tisty's isolation. It uses the Edge or Chrome you have; with neither, run `npx
playwright-core install chromium` once. If you change `build.mjs`, keep that it
leaves source maps when `TISTY_MAPS` is set.

The workflow in `.github/` runs the same on Windows and macOS, looks for known
vulnerabilities in your lockfile and tells you when this folder is behind.
Dependabot, in the same folder, proposes the newer versions of what you use once
a month.

**What it does not see:**

- What only Tisty's own program reads: among others, how the files are named,
  how long each text is, addresses, icons and what each permission is narrowed
  to. It says so at the end. Tisty reads it all when you install the folder.
- A method whose name is put together while it runs: `call("tasks.list")` counts
  and `call("tasks." + what)` does not.

It checks quality. What protects a person is Tisty itself, which refuses every
call whose permission they did not give.

## Libraries

None, unless there is no sense in making again what one already solves; then say
why in your README. Whatever is in `dependencies` travels in your package:
declare each one in `bundles`, those they bring too, with its exact version and
its license, and ask for `libraries.bundled`. The build puts their licenses in
`NOTICES.txt`. What you copy into your code, such as icons, brings its own in a
file beside the manifest, `icons-notice.txt`. The zipped package is at most 2 MB.
The licenses Tisty knows to fit the AGPL-3.0 are in `licenses`, in
`rules.json`; if yours fits and is not there, ask for it in [Tisty's
issues](https://github.com/rgment-dev/Tisty/issues).

## Keep up with Tisty

The API and Tisty share their major version. What you write for `1.0` runs in
every Tisty 1 from then on: nothing is taken out or made narrower before Tisty
2.

- `api`, in the manifest, is the version you wrote it for.
- `tisty` is the first Tisty it runs on: `>=1.61.0`, with no upper bound. No older
  one has the API 1.0, and `npm run check` refuses a plugin that asks for one.
- What the next major version lets go of keeps working until then. `npm run check`
  names what you use of it and what to use instead, and fails nothing for it.
- `npm run update` brings the last published version of this folder, whole or not
  at all, and never an older one. It works from the first version of the API that
  is published; until then it says so and changes nothing.
- What is yours goes in `src/`. `npm run check` refuses a file of this folder that
  you changed, added or took out, and so does Tisty. An older one is only told.
- The update stops at a file of Tisty's that you changed, since your changes would
  be lost, and `npm run update -- --anyway` goes over them. A file you added stays
  until you move it.
- Look at what it changed and run `npm run check` before you commit it.

## Offer it to others

1. Publish your repository on GitHub, with its license and this check in green.
2. Set `version` in `manifest.json` and `package.json`, say
   [what changes](#say-what-changes), commit it to `main`, and wait for *Check*
   to end well there. Your tests run only in your repository, and Tisty takes no
   commit with a check that is not green.
3. Push a tag on that commit, named after the version: `v1.0.0` for `1.0.0`.
   Tisty builds the plugin from the code of that commit, not from what you upload.
4. Open a pull request in
   [Tisty's repository](https://github.com/rgment-dev/Tisty). It needs no issue,
   and asks for images or a video of the plugin. What goes in it, and what happens
   then, is in
   [community-plugins](https://github.com/rgment-dev/Tisty/blob/main/community-plugins/README.md).
   It does not take plugins yet. Until it does, yours installs from its folder
   or its `.zip`, in a Tisty that already allows community plugins. If
   Settings › Plugins does not offer it, that version does not have it yet.

### Say what changes

From the second version on, `CHANGELOG.md` needs a section for the one you
publish, with a line for each change:

```md
## 1.1.0

- Shows the tasks of the week, and no longer only those of today.
- Asks for `network.fetch`, to read the weather from api.example.com.
```

Write there all that a person would want to know before they update:

- Each permission that is new, or that reaches further, and what for.
- Each site it talks to that it did not before.
- What it does in another way, or no longer does.

Tisty reads it from the commit of the tag, and all that the code does in another
way has to be told there. Nothing is asked of the first version. `npm run check`
warns when the section is missing.

If you are not sure that your plugin fits, ask first with a
[question](https://github.com/rgment-dev/Tisty/issues/new?template=question.yml).

## What is in this folder

These go in your package:

- `bridge.ts`, `line.ts` and `patience.ts`: how a page talks to Tisty.
- `look.ts` and `look.css`: how it looks like Tisty.
- `draw.ts`: how it draws again without losing the focus.
- `keys.ts`: which key was pressed, on a Mac and on any keyboard.

These only help you write it:

- `api.d.ts`: the types of what a plugin may call and what Tisty answers.
- `rules.json`: the permissions, the calls each one opens, the categories, the
  licenses and the limits.
- `simulated.mjs` and `seal.js`: the Tisty your tests open the plugin in.
- `notices.mjs`: the licenses of what your package carries, for `build.mjs`.
- `changes.mjs`: how `CHANGELOG.md` is read.
- `check.mjs` and the files beside it: what `npm run check` runs.
- `kit.json`: the print of each file, to tell one that was changed.

## License

This folder is MIT, as the rest of the template. The license of your plugin is yours
to choose, among those in `licenses`, in `rules.json`. Say the same one in
`manifest.json`, `package.json` and `LICENSE`. If you want whoever trains an AI
on your plugin to leave it as open as you did, the
[AI Reciprocity Terms](https://rgment.dev/art) add that to several of them.

That list can grow with no new version of the API. If yours came in later, say in
`tisty` the first Tisty that takes it: an older one tells the person that the
plugin needs a newer Tisty.
