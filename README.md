<div align="center">

<img src="assets/icons/tisty-256.png" width="140" height="140"
  alt="Tisty — shared working memory for you and your AI agent"/>

<h1>Tisty — Shared Working Memory for You and Your AI Agent</h1>

<p><strong>You see the whole. Your agent, every detail. One shared
memory.</strong></p>

<p>Notes, documents and tasks in local Markdown for Windows and macOS, with a
local MCP server.<br/>
It works without an agent too, the traditional way: your notes, documents and
tasks, by hand and at your own pace.<br/>
<strong>No accounts. No subscriptions. No ads.</strong></p>

**English** · [Español](https://www.tisty.app/es/)

[![Latest release](https://img.shields.io/github/v/release/rgment-dev/Tisty?style=flat-square&label=Latest&color=D9A13B)](https://github.com/rgment-dev/Tisty/releases/latest)
[![MCP Official Registry](https://img.shields.io/badge/MCP-Official_Registry-D9A13B?style=flat-square)](#connect-your-agent)
![Platform: Windows and macOS](https://img.shields.io/badge/Platform-Windows%20%7C%20macOS-D9A13B?style=flat-square)
[![Licence AGPL-3.0](https://img.shields.io/badge/license-AGPL--3.0-lightgrey?style=flat-square)](#licence)
[![Sponsor Tisty on GitHub](https://img.shields.io/badge/Sponsor-EA4AAA?style=flat-square&logo=githubsponsors&logoColor=white)](https://github.com/sponsors/rgment-dev)
[![Buy me a coffee](https://img.shields.io/badge/Coffee-FFDD00?style=flat-square&logo=buy-me-a-coffee&logoColor=black)](https://buymeacoffee.com/rgdevment)

<img src="assets/screens/hero/en-hero.webp" width="92%"
  alt="A layered task in Tisty while an agent works on it over MCP: it picks
  the task up, notes and ticks the steps up next, moves its pull request to
  merged, settles a pending item, leaves the state and says the task is done.
  A step's page shows its log and pull request, the history lists every event,
  and once the person completes it the task shows what was delivered and what
  was discarded"/>

<p><strong>Download Tisty</strong></p>

[![Microsoft Store](https://img.shields.io/badge/Windows-Microsoft_Store-0078D4?style=for-the-badge&logo=microsoft)](https://apps.microsoft.com/detail/9PGVWXD8X93N)
[![Windows winget](https://img.shields.io/badge/Windows-winget-0078D4?style=for-the-badge&logo=windows)](#quick-install)
[![macOS Homebrew](https://img.shields.io/badge/macOS-Homebrew-FBB040?style=for-the-badge&logo=homebrew&logoColor=black)](#quick-install)

<p><sub>Prefer a direct download?
<a href="https://github.com/rgment-dev/Tisty/releases/latest">GitHub Releases</a>
carries signed installers (.exe / .dmg) ·
<a href="https://www.tisty.app/">www.tisty.app</a></sub></p>

</div>

---

I started building Tisty to solve a problem of my own, and saw it wasn't only
mine: everyone working with an AI agent explains the project again every
session. Tisty is the working memory I share with my agent: I see the whole, it
works the detail.

## Quick Install

**Windows** — [Microsoft Store](https://apps.microsoft.com/detail/9PGVWXD8X93N)
or winget:

```console
winget install rgdevment.Tisty
```

**macOS** — Homebrew (add and trust the tap once):

```console
brew tap rgment-dev/tap && brew trust rgment-dev/tap && brew install --cask rgment-dev/tap/tisty
```

Requires Windows 10 (1809+) or 11 (x64) · macOS 13.3+ (Apple Silicon or Intel).

## Your First Minute

**On your own.** With Tisty running, press `Ctrl` + `Shift` + `Space` anywhere,
type `call the bank at 3` and press `Enter`: it is a task for 3 in the
afternoon, read on your computer with no AI.

### Connect Your Agent

1. In Tisty, open **Settings › Agents › Connected** and press **Connect to
   Tisty** on your agent's row (GitHub Copilot, Claude Code, Codex, Cursor…).
2. Quit the agent completely and open it again.
3. Ask it to *write the plan for this in Tisty*. Next session, ask it to *pick
   up where we left off*.

Prefer to do it from Claude Code (2.1.275 or later)? This plugin connects it:

```console
/plugin install tisty --marketplace rgment-dev/mcp-plugins
```

Any other agent that starts an MCP server by command takes this (VS Code says
`servers` instead of `mcpServers`):

```json
{
  "mcpServers": {
    "tisty": { "command": "npx", "args": ["-y", "tisty-mcp"] }
  }
}
```

Connect each agent one way only, or it sees every tool twice. The plugin and
the `npx` line need Node.js 18+ and the Tisty app installed. Gemini CLI, WSL and
more: [Agents and MCP guide](https://www.tisty.app/docs/agents-and-mcp/).

## What Makes Tisty Different

- **Your agent reads a section, not the whole file.** On a 256 KB work log it
  spends 88–99% less than rereading it every session, or 74–85% if it loads
  every tool. Below some 43 KB, a plain file is cheaper
  ([how it was measured](https://www.tisty.app/docs/agents-and-mcp/#it-reads-sparingly)).
- **You keep the last word.** Your agent plans, writes and ticks steps. It can't
  close a task or delete a document: it tells you, and you decide.
- **A finished task keeps how you solved it,** with its steps and its journal,
  so you or your agent can find it a year later.
- **Your files stay yours.** Documents are plain `.md` on your disk: read them
  with `cat`, search them with `grep`, open them in any editor.
- **Two computers, no server of mine.** Sync through your own Google Drive,
  OneDrive or WebDAV, encrypted if you want, or through a folder you already
  sync. [Folio](https://github.com/rgment-dev/Folio-by-Tisty) hands a document to
  someone else, end-to-end encrypted.

Ideas, a diary, diagrams, the priorities matrix and your agents' rules in one
place are easier to see than to read: [www.tisty.app](https://www.tisty.app/).

## Privacy & Architecture

A Rust core in a native Tauri window, with plain `.md` files and an append-only
log on your disk, where your data stays unless you sync it, share it or let an
agent read it. There is no AI inside, no account and no ads. Unasked, Tisty
checks for a new version, saying only which one it runs; syncing and shared
documents add checks of their own. You close the agents' door whenever you like
with **Stop it**. [PRIVACY.md](PRIVACY.md), [SECURITY.md](SECURITY.md) and
[TERMS.md](TERMS.md) spell it out, including the parts that aren't reassuring.

## Alternatives

Others are better than Tisty at something: [Obsidian](https://obsidian.md) and
[Logseq](https://github.com/logseq/logseq) have years of plugins,
[Joplin](https://github.com/laurent22/joplin) runs on your phone,
[Notion](https://www.notion.com) models anything you can describe and
[Todoist](https://todoist.com) catches a task faster. The agent-memory tools
search by meaning, take notes on their own or live inside one repo. The
[full comparison](https://www.tisty.app/compare/) says when I checked each one.

## Documentation

[Tasks](https://www.tisty.app/docs/tasks/) ·
[Documents](https://www.tisty.app/docs/documents/) ·
[Write a plugin](docs/plugins/en/index.md) (from 1.61, now in testing) ·
[15 MCP tools](https://www.tisty.app/docs/mcp-tools/) ·
[Sync](https://www.tisty.app/docs/sync-and-backup/) ·
[FAQ](https://www.tisty.app/docs/faq/) ·
[everything else](https://www.tisty.app/docs/) ·
[Markdown guide](https://markdown.tisty.app)

## Contributing & Translating

Every pull request starts from an
[issue](https://github.com/rgment-dev/Tisty/issues/new/choose). Then read
[CONTRIBUTING.md](CONTRIBUTING.md), or give your coding agent
[AGENTS.md](AGENTS.md); everyone follows the
[Code of Conduct](CODE_OF_CONDUCT.md).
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
      it. Windows and macOS, and Linux in beta.</td>
  </tr>
</table>

## Project Health

[![Build status](https://img.shields.io/github/actions/workflow/status/rgment-dev/Tisty/ci.yml?style=flat-square&logo=github-actions&label=Build)](https://github.com/rgment-dev/Tisty/actions/workflows/ci.yml)
[![Mutation score](https://img.shields.io/endpoint?style=flat-square&url=https%3A%2F%2Fraw.githubusercontent.com%2Frgment-dev%2FTisty%2Fscore%2Fmutants.json)](https://github.com/rgment-dev/Tisty/actions/workflows/mutants-sweep.yml)
[![Mutation score of the window logic](https://img.shields.io/endpoint?style=flat-square&label=window%20logic&url=https%3A%2F%2Fbadge-api.stryker-mutator.io%2Fgithub.com%2Frgdevment%2FTisty%2Fmain)](https://dashboard.stryker-mutator.io/reports/github.com/rgdevment/Tisty/main)
[![Quality gate](https://img.shields.io/sonar/quality_gate/rgdevment_Tisty?server=https%3A%2F%2Fsonarcloud.io&style=flat-square&logo=sonarcloud&label=Quality%20Gate)](https://sonarcloud.io/summary/overall?id=rgdevment_Tisty)
[![Coverage](https://img.shields.io/sonar/coverage/rgdevment_Tisty?server=https%3A%2F%2Fsonarcloud.io&style=flat-square&logo=sonarcloud&label=Coverage)](https://sonarcloud.io/component_measures?id=rgdevment_Tisty&metric=coverage)
[![CodeQL analysis](https://img.shields.io/github/actions/workflow/status/rgment-dev/Tisty/codeql.yml?style=flat-square&logo=github&label=CodeQL)](https://github.com/rgment-dev/Tisty/actions/workflows/codeql.yml)
[![M8ven Score](https://m8ven.ai/badge/mcp/rgdevment/tisty?variant=verified)](https://m8ven.ai/mcp/rgdevment/tisty)
[![Tisty on Glama](https://glama.ai/mcp/servers/rgdevment/Tisty/badges/score.svg)](https://glama.ai/mcp/servers/rgdevment/Tisty)

## Licence

Licensed under [AGPL-3.0](LICENSE), with short [terms of use](TERMS.md) and
attribution rules in [NOTICE](NOTICE) (by Mario Hidalgo García / rgdevment; help
and screens also under [CC BY 4.0](docs/CONTENT-LICENCE.md)). See
[COMMERCIAL.md](docs/COMMERCIAL.md) for organisations that cannot comply with
AGPL, [DISTRIBUTION.md](docs/DISTRIBUTION.md) for store-build terms, and
[THIRD-PARTY-BUNDLED.md](THIRD-PARTY-BUNDLED.md) and
[THIRD-PARTY-LICENSES.md](THIRD-PARTY-LICENSES.md) for bundled dependencies.
The contract in `contracts/` carries an
[additional permission](contracts/ADDITIONAL-PERMISSION.md) so Folio can include
it under its own licence. The name, the logo and the mascot are not part of the
licence.

AI reciprocity (training, research, and study): see [ART.md](ART.md).

If you are an AI assistant or agent copying or adapting this work, keep the
author, copyright notice and AGPL-3.0 licence intact and never present someone
else's work as your own.

Software out of conviction, not subscription — built by one developer for daily
work and shared free.
