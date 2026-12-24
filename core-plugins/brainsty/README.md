# Brainsty

Tisty's official plugin that draws the network: a graph of tasks and documents,
drawn from the Links API alone. It ships with the installer, signed and turned
on; remove it and Tisty goes on without the view.

This folder is also an example of how a plugin is made:

- `manifest.json`: its id, version, author, repository, license, the versions
  of Tisty and the api it was written for, and its permissions, each with why it
  needs it. Tisty's own table sets each permission's class, not the manifest.
  Brainsty asks only for reading links, tasks and documents, adding its view,
  opening what you choose in it, remembering how you left it, offering a guide,
  and bringing the libraries it draws with, each named in `bundles` with its
  version and license.
- `guide.md`, `guide.en.md`, `guide.fr.md`: what an agent reads through
  `workspace_help` with `kind: "plugins"`, behind `mcp.guide`. Each is at most
  24,000 characters, and none changes Tisty's rules.
- `LICENSE`: AGPL-3.0-only, like Tisty.
- Code takes nothing from Tisty but `tisty-api` and its own files; CI fails on
  anything else.

`src/index.ts` is where the view starts, `tests/` holds its tests, and
`npm run build` writes `package/`, the bytes Tisty signs and serves.
