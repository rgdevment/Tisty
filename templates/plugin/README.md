# Open tasks

A starting point for a Tisty plugin: a view that lists your open tasks, and a
command that adds a task to review them. It brings no libraries.

You need [Node](https://nodejs.org) 22.18 or later, on Windows or macOS. You do
not need Tisty's code or Rust.

## Start yours

1. Copy this folder, `templates/plugin`, to one of your own. GitHub gives it with
   the rest of [Tisty's repository](https://github.com/rgdevment/Tisty) as a ZIP,
   in Code › Download ZIP; the rest you can delete.
2. In your folder, run `git init` and `npm install`.
3. Make it yours: the `id`, name, author and repository in `manifest.json`, the
   name in `package.json`, the titles in `locales/` and the name in `LICENSE`.
4. Run `npm run build`. It leaves your plugin in `package/`.

## See it in Tisty

1. Open Settings › Plugins, turn on "Allow community plugins" and choose
   "Install it from its folder".
2. Pick your `package/` folder. Tisty shows each permission with the `why` you
   wrote. Approve them.
3. Your view is in the sidebar, and your command in the palette.

After a change, build again, remove the plugin in Settings › Plugins and install
the folder again. Removing it deletes what it saved, not your tasks or documents.

From a folder or a `.zip` Tisty takes only minimal and medium permissions. A
plugin that asks for a risky or a critical one as required installs once Tisty
has reviewed it; `npm run check` tells you which of yours are.

## What is where

- `manifest.json`: what the plugin is, what it adds and the permissions it
  asks for. A person reads each `why` before giving it, in their language when
  `locales/` says it.
- `src/index.ts`: the page that runs behind the window, never shown, and hears the
  commands.
  With `"sleeps": true` in the manifest, Tisty closes it a minute after its last
  call, to free its memory, and opens it again when it is needed. What it holds
  only in memory is lost then, a timer or a draft included: save what must last
  with `store.set`, and read what you need each time it opens.
- `src/view.ts`: the view. Each `src/*.html` is a page.
- `src/bridge.ts`: how a page talks to Tisty. You should not need to change it.
- `locales/`: the name, the titles and the reasons of your permissions, as Tisty
  shows them. English is what it falls back to, and then the manifest.
- `tests/`: the three kinds of test every plugin has.
- `tisty/`: the types, the check and the simulated Tisty your tests open the plugin
  in. They come from Tisty: do not edit them.
- `package/`: what the build leaves and Tisty installs. It is not committed.

A plugin that explains itself to assistants adds a `guide.md` and asks for
`mcp.guide`. One without the other is refused.

## Talk to Tisty

- `call("tasks.list", {})` asks Tisty for something. Any call may be refused, with
  the reason in `why`: the person may not have given its permission.
- A refusal brings Tisty's own words in `data.said`, in the person's language. Show
  them as they are, and decide on `why`: the words change.
- An answer may bring more in a later version of the same major number: another
  field, or another value where the types list some words. Read what you know and
  leave the rest, with a `default` in each `switch`.
- A message of more than 1,000,000 characters is refused as `too-big`. Quotes and
  line breaks count twice, since each travels escaped.
- `Methods`, in `src/bridge.ts`, holds every call Tisty answers, with what it takes
  and what it gives. Each one says the permission it needs.
- Tisty gives a list some at a time: `next` says where to go on, as
  `src/tasks.ts` does.
- Tisty says hello once, as the page loads, and gives the only port it ever gives.
  Import `src/bridge.ts` first, so it is listening by then.
- What you write to one place, your store, documents or tasks, is written in the
  order you sent it: each call waits for the one before it. That holds within one
  window; when two windows of your plugin write the same thing at once, the last
  to arrive stays.
- A call waits 35 seconds, more than Tisty takes to refuse one that is late: up
  to 20 for its turn and 10 to be done. So you get its reason and not a bare
  timeout. Keep it longer if you change it.
- What you write to your store, documents or tasks has no such limit: Tisty writes
  it however long it takes, so wait for its answer. Sent again, it is written twice.
  With 32 of your writes still in line, the next one is refused as `busy`.
- What asks the person, such as `linked.ask` or `ui.save`, has no such limit: the
  answer comes once they decide, however long they take. `src/bridge.ts` lists them.
- `hello` tells which page this is and the permissions the person gave, so you can
  hide what cannot work before you show it.
- `onAsked("share.create", …)` answers what Tisty asks of you: the methods are in
  `PluginMethods`, in `tisty/api.d.ts`. To say no, call `refuse` with `busy`,
  `full`, `too-big`, `unfit` or `absent`, and its data. Whatever is thrown there
  is told as `failed`, and never why.
- Wait for `ready` before you draw: Tisty is there by then, and the page wears its
  colours and its language.
- Put what a person wrote in the page as text, never as HTML: a task may be called
  anything.
- Tisty serves your page its own files and nothing from other sites. A script
  inside the HTML does not run: keep it in a file of its own.
- A `<form>` does nothing: Tisty's isolation stops it before its `submit` event.
  Use a `type="button"`, its click and the Enter key. The check warns of a form.
- A block is drawn inside the document's own page. That page is your `parent`, and
  Tisty is `window.top`: `src/bridge.ts` hears only Tisty.
- A block's page may appear under a mouse at rest, and then nothing in it matches
  `:hover` until the mouse moves. Tisty sets `data-pointed` on `<html>` meanwhile:
  write `:root[data-pointed]` beside the `:hover` that shows your buttons.

What your pages say is in `src/words.ts`; what Tisty says of your plugin, in
`locales/`: one file for each language Tisty speaks, `en`, `es` and `fr`. Each
permission has its reason under `permissions`, by its id:

```json
"permissions": { "tasks.read": "Mostrar tus tareas abiertas." }
```

If you ask for one permission twice, add what narrows it, as the manifest writes
it: `"events.hear event:tasks"`. `npm run check` tells you which reasons a
language lacks.

## Test it

Every plugin has the three kinds, written for Node's own test runner:

- `tests/unit/`: your functions alone, with no page.
- `tests/integration/`: each call to Tisty, once answered and once denied, because
  a person may take any permission away.
- `tests/e2e/`: what a person does from beginning to end, on a Tisty that
  remembers.

The last two open the package your build left, in a real browser, under Tisty's
isolation and with your permissions; a block opens inside a document. That Tisty
is `tisty/simulated.mjs`. It is not the app: what only Tisty can show, look at in
Tisty.

```ts
const mine = await tisty(t, { without: ["tasks.write"], answers: { "tasks.list": { items: TASKS, next: null } } });
const view = await mine.open("view.html"); // a frame of Playwright's
await mine.command("add-review"); // whether the plugin did it
await mine.ask(view, "events.changed", { kind: "docs", items: [], more: true }); // any other call Tisty makes to a page, and what it refused
mine.calls; // what it asked Tisty, and what was refused
```

`answers` gives a value, or a function of the arguments; `refuses("busy")` refuses
a call with that reason. A call you give no answer to gets the one of a Tisty with
nothing written yet.

Run `npm run build` and then `npm test` while you write them.

They have to run 80 % of your code: of the lines of `src/` that go in the package,
those that ran in any of the three. Libraries do not count, and code that runs in
a worker counts only when a unit test runs it. The check runs the tests itself,
says which lines never ran, and builds with `TISTY_MAPS` set to have the source
maps it measures with. If you change `build.mjs`, keep that.

## Check it

```sh
npm run check
```

It installs without install scripts, builds, holds the manifest to its type and
the package to its size, compares the permissions you ask for with the ones you
use, runs and measures your tests, and opens each page under Tisty's own
isolation. It uses
the Edge or Chrome you have; with neither, run
`npx playwright-core install chromium` once.

The workflow in `.github/` runs the same on Windows and macOS, and looks for
known vulnerabilities in your lockfile with OSV-Scanner.

**What it does not see:**

- What only Tisty's own program reads: among others, how the files are
  named, how long each text is, addresses, versions, icons, colours, what each
  permission is narrowed to, locales, guides and document types. It says so at the
  end, and never tells it as passed. Tisty reads it all when you install the
  folder.
- A method whose name is put together while it runs: `call("tasks.list")` counts
  and `call("tasks." + what)` does not.

It checks quality. What protects a person is Tisty itself, which refuses every
call whose permission they did not give.

## Libraries

Whatever is in `dependencies` travels in your package. Declare each one in
`bundles`, those they bring too, with its exact version and its license, and ask
for `libraries.bundled`. The zipped package is at most 2 MB.

## Offer it to others

1. Publish your repository on GitHub, with its license and this check in green.
2. Set `version` in `manifest.json` and `package.json`, commit, and push a tag
   named after it: `v1.0.0` for `1.0.0`. Tisty takes the commit of that tag.
3. Open an issue in [Tisty's repository](https://github.com/rgdevment/Tisty) that
   says which plugin it is and what it does. One serves for all its versions.
4. Open a pull request there, with `Refs #` and the number of that issue in its
   description. It adds two files under `community-plugins/<your-id>/`, and
   touches nothing else:
   - `manifest.json`, byte for byte the one of that commit.
   - `source.json`, with the commit and the number GitHub gives your repository,
     which `gh api repos/<owner>/<name> --jq .id` tells:

     ```json
     { "commit": "<its 40 characters>", "repositoryId": 123456789 }
     ```

What happens then is in
[that folder](https://github.com/rgdevment/Tisty/blob/main/community-plugins/README.md).
It does not take plugins yet: until it does, yours installs from its folder or
its `.zip`. A new version is the same, with a higher `version` and its own tag.

Tisty builds the plugin from your code, not from what you upload.

## License

The template is MIT so you can start from it; the license of your plugin is
yours to choose, among those that fit the AGPL-3.0, as the ones of the libraries
you bring. The ones Tisty knows are in `licenses`, in `tisty/rules.json`; if
yours fits and is not there, ask for it in
[Tisty's issues](https://github.com/rgdevment/Tisty/issues). It has to be the
same in `manifest.json`, `package.json` and `LICENSE`.

The `tisty/` folder is AGPL-3.0-only: it helps you write the plugin, and nothing
of it is in your package.
