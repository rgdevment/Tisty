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
   "Install from a folder…".
2. Pick your `package/` folder. Tisty shows each permission with the `why` you
   wrote. Approve them.
3. Your view is in the sidebar, and your command in the palette.

After a change, build again, remove the plugin in Settings › Plugins and install
the folder again. Removing it deletes what it saved, not your tasks or documents.

From a folder Tisty takes only minimal and medium permissions. A plugin that asks
for a risky or a critical one as required installs once Tisty has reviewed it;
`npm run check` tells you which of yours are.

## What is where

- `manifest.json`: what the plugin is, what it adds and the permissions it
  asks for. A person reads each `why` before giving it.
- `src/index.ts`: the page that runs behind the window and hears commands.
- `src/view.ts`: the view. Each `src/*.html` is a page.
- `src/bridge.ts`: how a page talks to Tisty. You should not need to change it.
- `locales/`: the name and titles Tisty shows. English is what it falls back to.
- `tests/`: what `npm test` runs.
- `tisty/`: the types and the check, which come from Tisty. Do not edit it.
- `package/`: what the build leaves and Tisty installs. It is not committed.

A plugin that explains itself to assistants adds a `guide.md` and asks for
`mcp.guide`. One without the other is refused.

## Check it

```sh
npm run check
```

It installs without install scripts, builds, runs your tests, holds the manifest
to its type and the package to its size, compares the permissions you ask for
with the ones you use, and opens each page under Tisty's own isolation. It uses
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
3. Open a pull request in
   [Tisty's repository](https://github.com/rgdevment/Tisty) that adds two files
   under `community-plugins/<your-id>/`, and touches nothing else:
   - `manifest.json`, byte for byte the one of that commit.
   - `source.json`, with the commit and the number GitHub gives your repository,
     which `gh api repos/<owner>/<name> --jq .id` tells:

     ```json
     { "commit": "<its 40 characters>", "repositoryId": 123456789 }
     ```

That folder does not take plugins yet: until it does, yours installs from its
folder. A new version is the same, with a higher `version` and its own tag.

Tisty builds the plugin from your code, not from what you upload.

## License

The template is MIT so you can start from it; the license of your plugin is
yours to choose. It has to be MIT, ISC, BSD-2-Clause, BSD-3-Clause, Apache-2.0,
MPL-2.0, LGPL-3.0, GPL-3.0 or AGPL-3.0, and the same in `manifest.json`,
`package.json` and `LICENSE`. The `tisty/` folder is AGPL-3.0-only: it helps you
write the plugin, and nothing of it is in your package.
