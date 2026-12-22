# Agents

Tisty's official plugin for assistants: their rules, skills, hooks and memory,
kept in the AGENTS folder and written to each assistant's files only after the
person approves them. It is not in the installer yet: what it does still lives
in the app, and moves here on top of the bridge and the extension points.

This folder is also an example of how a plugin is made:

- `manifest.json`: its id, version, author, repository, license, the versions
  of Tisty and the api it was written for, and its permissions, each with why it
  needs it. Tisty's own table sets each permission's class, not the manifest.
  A required permission above what the plugin's provenance allows stops it from
  installing. One of Tisty's own has no such ceiling: each build takes only the
  very copies it was made with, by a print compiled in. The critical permission
  Agents asks for, `platform.wsl`, is optional.
- `guide.md`, `guide.en.md`, `guide.fr.md`: what an agent reads through
  `workspace_help` with `kind: "plugins"`, behind `mcp.guide`. Each is at most
  24,000 characters, and none changes Tisty's rules.
- `LICENSE`: AGPL-3.0-only, like Tisty.
- Code takes nothing from Tisty but `tisty-api` and its own files; CI fails on
  anything else.
