# Open tasks

A plugin for [Tisty](https://www.tisty.app/): a view of the open tasks that wait
for you and for your agents, the soonest first and the overdue ones marked. Press
one to open it. A command adds a task to review them.

It reads your tasks and adds one when you ask it to. It changes no other, sends
nothing out and brings no libraries.

## What is where

Read `manifest.json` first: what the plugin is, what it adds to Tisty and each
permission it asks for, with its reason.

```text
manifest.json     what it is, what it adds and what it asks for
CHANGELOG.md      what changes in each version, for whoever uses it
locales/          what Tisty says of it without opening it, by language
src/
  index.ts        behind the window: gives each command to its handler
  handlers/       behind the window: one file for each thing Tisty asks
  view.ts         on screen: joins what is read with what is drawn
  ui/             on screen: draws what it is given, and never calls Tisty
  api/            the calls to Tisty, by name
  core/           its own rules, with no screen and no Tisty
  words/          what its pages say, by language
tests/            unit, integration and e2e
sdk/              how it talks to Tisty and looks like it: build on it, do not edit it
```

A folder is there only when it holds something. What each one may take from is
checked by `npm run check`.

## How a press reaches Tisty and comes back

1. You press a task. `src/ui/task-list.ts` drew it, and only tells `src/view.ts`
   which one it was.
2. `view.ts` asks to open it through `src/api/tasks.ts`, the only folder that
   calls Tisty.
3. `sdk/bridge.ts` sends the call as a message, the one way out a page has.
4. Tisty looks at whether you gave the plugin `ui.open`, opens the task and
   answers. If you did not, it tells you and offers it.
5. The answer comes back to `view.ts`: it was done, or it was not. What Tisty did
   not tell you by itself, `view.ts` says above the list, and you can try again.

A command goes the other way: Tisty tells `src/index.ts`, which gives it to its
file in `src/handlers/`. That one adds the task, Tisty tells every page that
something changed, and `view.ts` reads and draws again.

## What a plugin does not do

- It has no server and no code outside its pages. What needs one is Tisty's.
- It reaches no file, no network and no other plugin, save what a permission of
  its manifest opens and the person gives.
- It is not told which document you move to. It learns the one you have open when
  you run a command on it or open its view beside it, and only if it may read it.
- It does not keep anything by itself: what has to last goes to Tisty.
- It does not choose how Tisty looks: it wears the look of now, through
  `sdk/look.css`, and speaks the language of Tisty, from `src/words/`.

## Work on it

You need [Node](https://nodejs.org) 22.18 or later. You do not need Tisty's
code.

```sh
npm install
npm run build    # leaves the plugin in package/
npm run check    # everything a plugin has to pass
npm run update   # brings the last sdk/ Tisty published, for you to look at
```

To see it, you need a Tisty that already allows community plugins. Open
Settings › Plugins, turn on "Allow community plugins", choose "Install it from
its folder" and pick `package/`. If Settings › Plugins does not offer it, that
version does not have it yet.

What else a plugin can add and where you would see it, how to make this one
yours, test it and offer it to others is in [sdk/README.md](sdk/README.md). Start
there with [What it can add](sdk/README.md#what-it-can-add).

## License

[MIT](LICENSE), `sdk/` included.
