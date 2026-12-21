# Open tasks

A starting point for a Tisty plugin: a view that lists your open tasks, and a
command that adds a task to review them. It brings no libraries.

## Start yours

The types a plugin takes from Tisty, `tisty-api`, are not on npm yet, so for now
it is written inside a clone of Tisty:

1. Clone Tisty and run `npm ci` at its root.
2. Copy `templates/plugin` to `templates/<your-id>`, and run `git init` in it.
   It is your repository: Tisty's never takes it.
3. Change the `id`, names, author and repository in `manifest.json`, the name in
   `package.json`, the titles in `locales/` and the name in `LICENSE`.
4. Run `npm install`, and then `npm run build`.
5. In Tisty, open Settings › Plugins and install the `package/` folder.

## What is where

- `manifest.json`: what the plugin is, what it adds and the permissions it
  asks for. A person reads each `why` before giving it.
- `src/index.ts`: the page that runs behind the window and hears commands.
- `src/view.ts`: the view. Each `src/*.html` is a page.
- `src/bridge.ts`: how a page talks to Tisty. You should not need to change it.
- `locales/`: the name and titles Tisty shows. English is what it falls back to.
- `tests/`: what `npm test` runs.
- `package/`: what the build leaves and Tisty installs. It is not committed.

A plugin that explains itself to assistants adds a `guide.md` and asks for
`mcp.guide`. One without the other is refused.

## Check it

From the root of Tisty, with a Rust toolchain:

```sh
npx playwright install chromium
node scripts/check-plugin.mjs templates/<your-id>
```

It installs without install scripts, builds, runs your tests, holds the package
to the rules Tisty installs it by, compares the permissions you ask for with the
ones you use, and opens each page under Tisty's own isolation. The workflow in
`.github/` runs the same on each push, and looks for known vulnerabilities in
your lockfile with OSV-Scanner.

**What it does not see:** it finds what you call by its name in the built code,
so `call("tasks.list")` counts and `call("tasks." + what)` does not. It checks
quality. What protects a person is Tisty itself, which refuses every call whose
permission they did not give.

## Libraries

Whatever is in `dependencies` travels in your package. Declare each one in
`bundles`, those they bring too, with its exact version and its license, and ask
for `libraries.bundled`. The zipped package is at most 2 MB.

## License

The template is MIT so you can start from it; the license of your plugin is
yours to choose. It has to be MIT, ISC, BSD-2-Clause, BSD-3-Clause, Apache-2.0,
MPL-2.0, LGPL-3.0, GPL-3.0 or AGPL-3.0, and the same in `manifest.json`,
`package.json` and `LICENSE`. `tisty-api` is AGPL-3.0-only, and only its types
are used: nothing of it is in your package.
