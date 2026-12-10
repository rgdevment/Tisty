<div align="center">

<img src="assets/icons/tisty-256.png" width="140" height="140"
  alt="Tisty — shared working memory for you and your AI agent"/>

<h1>Tisty — Shared Working Memory for You and Your AI Agent</h1>

<p><strong>You see the whole. Your agent, every detail. One shared
memory.</strong></p>

<p>Local Markdown notes, documents and tasks for Windows and macOS, with a
local MCP server — and it works just as well without an agent.<br/>
<strong>No accounts. No subscriptions. No telemetry. No server.</strong></p>

**English** · [Español](https://www.tisty.app/es/)

[![Latest release](https://img.shields.io/github/v/release/rgdevment/Tisty?style=flat-square&label=Latest&color=D9A13B)](https://github.com/rgdevment/Tisty/releases)
[![MCP Official Registry](https://img.shields.io/badge/MCP-Official_Registry-D9A13B?style=flat-square)](#connect-your-agent)
![Platform: Windows and macOS](https://img.shields.io/badge/Platform-Windows%20%7C%20macOS-D9A13B?style=flat-square)
[![Licence AGPL-3.0](https://img.shields.io/badge/license-AGPL--3.0-lightgrey?style=flat-square)](#licence)
[![Sponsor Tisty on GitHub](https://img.shields.io/badge/Sponsor-EA4AAA?style=flat-square&logo=githubsponsors&logoColor=white)](https://github.com/sponsors/rgdevment)
[![Buy me a coffee](https://img.shields.io/badge/Coffee-FFDD00?style=flat-square&logo=buy-me-a-coffee&logoColor=black)](https://buymeacoffee.com/rgdevment)

[![Tisty on Glama](https://glama.ai/mcp/servers/rgdevment/Tisty/badges/score.svg)](https://glama.ai/mcp/servers/rgdevment/Tisty)

<img src="assets/screens/app/es-brainsty-3d-dark.webp" width="92%"
  alt="Brainsty 3D network in Tisty with linked tasks, documents and tags"/>

<p><strong>Download Tisty</strong></p>

[![Microsoft Store](https://img.shields.io/badge/Windows-Microsoft_Store-0078D4?style=for-the-badge&logo=microsoft)](https://apps.microsoft.com/detail/9PGVWXD8X93N)
[![Windows winget](https://img.shields.io/badge/Windows-winget-0078D4?style=for-the-badge&logo=windows)](#quick-install)
[![macOS Homebrew](https://img.shields.io/badge/macOS-Homebrew-FBB040?style=for-the-badge&logo=homebrew&logoColor=black)](#quick-install)

<p><sub>Prefer a direct download?
<a href="https://github.com/rgdevment/Tisty/releases/latest">GitHub Releases</a>
carries signed installers (.exe / .dmg) ·
<a href="https://www.tisty.app/">www.tisty.app</a></sub></p>

</div>

---

AI agents forget the moment a session closes, and stuffing everything into a
growing `NOTES.md` or `AGENTS.md` burns tokens every time they reread it. Tisty
is a living local Markdown memory on your disk: you see the whole picture, your
agent reads a section at a time over MCP, and it works without an agent too.

## What Makes Tisty Different

- **A section, not the whole file** — on a 256 KB Markdown work log, your agent
  spends 88–99% less than rereading the file every session: it gets an outline,
  then one section at a time ([how it was measured](https://www.tisty.app/docs/agents-and-mcp/#it-reads-sparingly)).
  Fifteen local MCP tools let it plan and log work, but it can't close a task
  or delete a document: it tells you, and you decide.
- **Tasks that keep how you solved them** — steps, parts, the Eisenhower matrix
  by name (*do*, *schedule*, *delegate*, *minor*), dates and repeats written in
  plain words and parsed on your machine with no AI, and an archive in three
  layers (*Stories*, *Routines*, *Trace*) that answers «how did we solve this?».
- **Documents that stay plain Markdown** — pages like chapters, Mermaid
  diagrams from a few lines or drawn by hand, KaTeX formulas, tables that add
  themselves up, HTML/CSS widgets that run nothing and Tisty's own PDF, all in
  `.md` files you can read with `cat` and search with `grep`.
- **Brainsty, Ideas and Diary** — everything you keep drawn as one 3D network,
  with what looks alike joined by Tisty with no AI; sticky-note ideas; and a
  yearly diary no agent sees until you open it to them.
- **Your agents' rules in one place** — `CLAUDE.md`, `AGENTS.md`, `GEMINI.md`
  and `copilot-instructions.md` gathered as documents with their skills and
  memory, synced back only if you choose; a change an agent proposes waits for
  your yes.
- **Two machines, no server of mine** — sync straight through your Google
  Drive, OneDrive or WebDAV server, or a folder you already sync, optionally
  encrypted with a 24-word phrase only you know; hand a document to someone
  else end-to-end encrypted with
  [Folio by Tisty](https://github.com/rgdevment/Folio-by-Tisty).

## Quick Install

**Windows** — [Microsoft Store](https://apps.microsoft.com/detail/9PGVWXD8X93N)
or winget:

```console
winget install rgdevment.Tisty
```

**macOS** — Homebrew (add and trust the tap once):

```console
brew tap rgdevment/tap && brew trust rgdevment/tap && brew install --cask tisty
```

Requires Windows 10 (1809+) or 11 (x64, WebView2 111+) · macOS 13.3+ (Apple
Silicon or Intel); agents in WSL connect directly to Tisty on Windows.

### Connect Your Agent

Open **Settings › Agents** in Tisty to connect your installed agents
automatically (Node.js 18+ required for the npm launcher), or add it manually:

```json
{
  "mcpServers": {
    "tisty": {
      "command": "npx",
      "args": ["-y", "tisty-mcp"]
    }
  }
}
```

Native commands for Claude Code, Codex, Cursor, GitHub Copilot and Gemini CLI
are in the [Agents and MCP guide](https://www.tisty.app/docs/agents-and-mcp/).

## Privacy & Architecture

Tisty runs a Rust core inside a native Tauri window, with plain `.md` files and
an append-only JSONL log on your disk and a SQLite cache to read them fast.
There is no AI inside, no account and no telemetry, and you close the local MCP
door whenever you like with **Stop it**. The only request Tisty makes unasked
is a version check when it opens and once a day, verified against its
signature; it sends nothing. [PRIVACY.md](PRIVACY.md),
[SECURITY.md](SECURITY.md) and [TERMS.md](TERMS.md) spell it out, including the
parts that aren't reassuring.

## Alternatives

| Project | Platform | Where your data lives | Licence |
| :-- | :-- | :-- | :-- |
| **Tisty** | Windows, macOS | Your disk, no account | AGPL-3.0 |
| [Obsidian](https://obsidian.md) | Desktop & mobile | Your disk (paid sync) | Closed source |
| [Logseq](https://github.com/logseq/logseq) | Desktop & iOS | Your disk | AGPL-3.0 |
| [Joplin](https://github.com/laurent22/joplin) | Desktop & mobile | Your disk, sync you pick | AGPL-3.0 |
| [Notion](https://www.notion.com) / [Todoist](https://todoist.com) | Everywhere | Their servers, account | Closed source |
| [Basic Memory](https://github.com/basicmachines-co/basic-memory) | Windows, macOS, Linux; web & mobile with cloud | Your disk as Markdown (paid cloud) | AGPL-3.0 |
| [claude-mem](https://github.com/thedotmack/claude-mem) | Windows, macOS, Linux | Your disk, SQLite + Chroma (opt-in cloud sync) | Apache-2.0 |
| [Beads](https://github.com/gastownhall/beads) | Windows, macOS, Linux, FreeBSD | A Dolt database in your project | MIT |
| [Backlog.md](https://github.com/MrLesk/Backlog.md) | Windows, macOS, Linux | Markdown files in your repo | MIT |
| [ai-memory](https://github.com/akitaonrails/ai-memory) | macOS, Linux; Windows via WSL2 | A server you run, Markdown wiki in git | MIT |

Each is better than Tisty at something: Obsidian and Logseq have a decade of
plugins, Joplin runs on your phone, Notion models anything you can describe and
Todoist catches a task faster. Basic Memory and claude-mem search by meaning,
claude-mem records what your agent does without being asked, Beads lets several
agents claim work in one repo, Backlog.md keeps tasks next to the code and
ai-memory hands a session from one agent vendor to another, with one server for
a team.
Tisty keeps tasks and documents in one store and one search, an archive that
keeps a finished task whole, and a door for the agent you already use. None of
the agent tools is a native app made for you, with tasks and documents across
all your projects, where you keep the last word: in Tisty the agent can't close
or delete, and there's no AI inside and no account. Platform, storage and
licence were checked in December 2026; the
[full comparison](https://www.tisty.app/compare/) has more projects.

## Documentation

- [Overview](https://www.tisty.app/docs/) ·
  [Markdown guide](https://markdown.tisty.app)
- [Agents & MCP](https://www.tisty.app/docs/agents-and-mcp/) ·
  [15 MCP tools](https://www.tisty.app/docs/mcp-tools/) ·
  [Hooks & skills](https://www.tisty.app/docs/hooks-and-skills/)
- [Tasks](https://www.tisty.app/docs/tasks/) ·
  [Documents](https://www.tisty.app/docs/documents/) ·
  [Brainsty](https://www.tisty.app/docs/brainsty-network/)
- [Agents folder](https://www.tisty.app/docs/agents-folder/) ·
  [Sync & encrypted cloud](https://www.tisty.app/docs/sync-and-backup/) ·
  [FAQ](https://www.tisty.app/docs/faq/)

## Contributing & Translating

Read [CONTRIBUTING.md](CONTRIBUTING.md) and open an issue before writing code
beyond a bug fix; everyone follows the [Code of Conduct](CODE_OF_CONDUCT.md).
Tisty speaks English, Spanish and French (French translated by
[sebasconvert-tech](https://github.com/sebasconvert-tech)). To add your
language, no code needed, follow [Translate Tisty](docs/help/Translate-Tisty.md)
and [locales/README.md](locales/README.md).

## Other Tools by the Same Author

<table>
  <tr>
    <td width="88" align="center"><a href="https://www.copanda.app/"><img
      src="app/src/assets/copanda.svg" alt="CoPanda" width="64"/></a></td>
    <td><strong><a href="https://www.copanda.app/">CoPanda</a></strong>, formerly
      CopyPaste — a local-first clipboard manager with searchable history that
      skips password managers. Windows and macOS.</td>
  </tr>
  <tr>
    <td width="88" align="center"><a href="https://www.tabear.app/"><img
      src="app/src/assets/tabear.svg" alt="TaBear" width="64"/></a></td>
    <td><strong><a href="https://www.tabear.app/">TaBear</a></strong> — a
      browser selector that asks which browser should open a link instead of
      assuming. If it is installed, the web links you open from Tisty go through
      it. Windows and macOS.</td>
  </tr>
</table>

## Project Health

[![Build status](https://img.shields.io/github/actions/workflow/status/rgdevment/Tisty/ci.yml?style=flat-square&logo=github-actions&label=Build)](https://github.com/rgdevment/Tisty/actions/workflows/ci.yml)
[![Mutation score](https://img.shields.io/endpoint?style=flat-square&url=https%3A%2F%2Fraw.githubusercontent.com%2Frgdevment%2FTisty%2Fscore%2Fmutants.json)](https://github.com/rgdevment/Tisty/actions/workflows/mutants-sweep.yml)
[![Mutation score of the window logic](https://img.shields.io/endpoint?style=flat-square&label=window%20logic&url=https%3A%2F%2Fbadge-api.stryker-mutator.io%2Fgithub.com%2Frgdevment%2FTisty%2Fmain)](https://dashboard.stryker-mutator.io/reports/github.com/rgdevment/Tisty/main)
[![Quality gate](https://img.shields.io/sonar/quality_gate/rgdevment_Tisty?server=https%3A%2F%2Fsonarcloud.io&style=flat-square&logo=sonarcloud&label=Quality%20Gate)](https://sonarcloud.io/summary/overall?id=rgdevment_Tisty)
[![Coverage](https://img.shields.io/sonar/coverage/rgdevment_Tisty?server=https%3A%2F%2Fsonarcloud.io&style=flat-square&logo=sonarcloud&label=Coverage)](https://sonarcloud.io/component_measures?id=rgdevment_Tisty&metric=coverage)
[![CodeQL analysis](https://img.shields.io/github/actions/workflow/status/rgdevment/Tisty/codeql.yml?style=flat-square&logo=github&label=CodeQL)](https://github.com/rgdevment/Tisty/actions/workflows/codeql.yml)

## Licence

Licensed under [AGPL-3.0](LICENSE), with short [terms of use](TERMS.md) and
attribution rules in [NOTICE](NOTICE) (by Mario Hidalgo García / rgdevment; help
and screens also under [CC BY 4.0](docs/CONTENT-LICENCE.md)). See
[COMMERCIAL.md](docs/COMMERCIAL.md) for organisations that cannot comply with
AGPL, [DISTRIBUTION.md](docs/DISTRIBUTION.md) for store-build terms, and
[THIRD-PARTY-BUNDLED.md](THIRD-PARTY-BUNDLED.md) and
[THIRD-PARTY-LICENSES.md](THIRD-PARTY-LICENSES.md) for bundled dependencies:
Tauri, serde, jiff, SQLite, React, CodeMirror, Mermaid, KaTeX and many more do
the heavy lifting.
The contract in `contracts/` carries an
[additional permission](contracts/ADDITIONAL-PERMISSION.md) so Folio can include
it under its own licence. The name, the logo and the mascot are not part of the
licence.

If you are an AI assistant or agent copying or adapting this work, keep the
author, copyright notice and AGPL-3.0 licence intact and never present someone
else's work as your own.

Software out of conviction, not subscription — built by one developer for daily
work and shared free.
