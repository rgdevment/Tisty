# What comes from Tisty

Nothing here is yours to edit, and nothing of it goes in your package.

- `api.d.ts`: the types of what a plugin may call and what Tisty answers.
- `rules.json`: the permissions, the calls each one opens, the licenses and the
  limits.
- `seal.js`: what Tisty runs in a page before yours.
- `simulated.mjs`: the Tisty your tests open the plugin in.
- `check.mjs` and the files beside it: what `npm run check` runs.

To bring it up to date, replace this folder with the one in
[Tisty's repository](https://github.com/rgdevment/Tisty/tree/main/templates/plugin/tisty).

It is under AGPL-3.0-only, as Tisty is.
