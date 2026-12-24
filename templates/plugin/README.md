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

## How it acts

1. You run "Add a task to review the open ones". Tisty tells `src/index.ts`,
   which gives it to `src/handlers/add-review.ts`.
2. The handler counts your open tasks and creates one, both through
   `src/api/tasks.ts`.
3. Tisty tells every page that a task changed. `src/view.ts` reads them again,
   and `src/ui/task-list.ts` draws them, or says why it could not and lets you
   try again.

## Work on it

You need [Node](https://nodejs.org) 22.18 or later. You do not need Tisty's
code.

```sh
npm install
npm run build    # leaves the plugin in package/
npm run check    # everything a plugin has to pass
npm run update   # brings the last sdk/ Tisty published, for you to look at
```

To see it, open Settings › Plugins in Tisty, turn on "Allow community plugins",
choose "Install it from its folder" and pick `package/`.

How to make it yours, talk to Tisty, test it and offer it to others is in
[sdk/README.md](sdk/README.md).

## License

[MIT](LICENSE), `sdk/` included.
