# Hooks and skills

Connecting an agent gives it Tisty's tools, but not the habit of using them: when it starts it does not know where it left off, and when it finishes it forgets to note down. Two more pieces help with that. The **hooks** keep its progress up to date: when a session starts it gets what it left open, and when a turn ends it is reminded to note what it did. **Tisty's skills** teach it to work with Tisty: pick up where it left off, tidy up, and leave work ready for the next one.

Neither is required. Without them, your agent uses the same tools when you ask, and Tisty still asks it whether it left its task up to date. And if you would rather work without an agent, nothing on this page is needed.

How to connect an agent is in [[Agents and MCP|Agents-and-MCP]]; a session call by call, in [[How an agent works|How-an-Agent-Works]].

## In short

| | Hooks | Tisty's skills |
| :-- | :-- | :-- |
| **What they are** | Commands your agent runs by itself at a few moments of a session | Eight folders with a `SKILL.md` that your agent reads when what you ask fits them |
| **What they do** | Bring it its open tasks when it starts, hand a turn back once when it worked without writing in Tisty, and ask once before it keeps notes in a file of its own | Teach it to save ideas, to define a project and leave its plan, to turn it into a task with its parts, to log a bug, to write up what was audited or investigated, to tell you what you did today, to tidy a document, and to leave work ready for the next session |
| **Which agents** | Claude Code, Codex, Cursor, Antigravity CLI, Gemini CLI, GitHub Copilot, Qwen Code, Factory Droid, Devin Desktop and OpenCode | Claude Code, Cursor, Codex, GitHub Copilot, Gemini CLI, DeepSeek Harness, OpenCode, Kilo Code, Factory Droid, Amp, Qwen Code, Roo Code, Windsurf, Devin Desktop, Kiro, Cline and Antigravity |
| **How they come** | With the agent, when you connect it: one yes for the connection, the hooks and the skills | The same yes. They count for the whole computer |
| **Where you see them** | **Settings › Agents › Connected**, in the agent's row, which opens with one switch per part | The same, and their own card |
| **How they stop** | **Remind it when a turn starts and ends**, in **Door**, pauses them in every agent. The **Hooks** switch, in the agent's row, takes them out of that agent | **Turn off on this computer**, on their card. They stay in Tisty |
| **With the Tisty plugin** | Claude Code's plugin and Gemini CLI's extension bring their own, and Tisty writes none | Tisty writes them all the same: the plugin brings none since 1.7.0 |

Both count only on the computer where you turn them on: on another computer you decide there.

## When you first open Tisty

The welcome ends with one question: **Do you use AI agents?** It lists the agents it found on this computer, what each part does, in one line each, and every file its yes would write, before you answer.

- **Yes, turn them on** lets agents use Tisty and connects every agent found, with its hooks and Tisty's skills. Then **Ready** says what happened, one line per agent: «connected to Tisty», «connected; the Tisty plugin already brings its hooks», or, for Codex, «connected; approve its hooks in Codex with /hooks».
- **No, thanks** writes nothing.

With no agents found, the question still comes: a yes leaves Tisty ready, and you connect an agent with one click when you install it. Either way you change it later in **Settings › Agents**.

## The row of each agent

In **Settings › Agents › Connected**, above the list, what each part does is said once: **Listening**, the **hooks** and the **skills**. Each connected agent has a one-line row, with the parts it has on:

> **Claude Code** · Listening · Hooks · Skills

A row only has colour when it asks you for something: an amber dot next to the name and, below it, what to do. For example, «Approve it in Codex with /hooks.», hooks that run another Tisty, with **Fix**, or hooks that lack the newest one, with **Update**. Two Tisty servers, or hooks that run twice, are flagged in red. Everything else, such as an agent just connected that has not had a session yet, has no colour.

Pressing the row opens its three parts, each with its file:

| Part | What it shows | How to turn it off |
| :-- | :-- | :-- |
| **Listening** | Tisty as an MCP server, the file it is written in and what the agent has written in Tisty | Its switch disconnects the agent, after showing you the files. Its hooks go too; the skills stay in their folder |
| **Hooks** | Who wrote them and where, and when they last ran | Its switch removes them from that agent alone. Turning it on tells you which file it will write and adds them once you agree |
| **Skills** | The folder they are in, which other agents read it and whether they are on | **Change** opens their card. They are turned on or off for every agent on this computer, because a folder such as `~/.agents/skills` is read by many agents at once |

So, to have everything in Claude Code and only the skills in Codex, open Codex and turn **Hooks** off.

Under **Hooks**, a line says when they ran:

| The line says | What happens |
| :-- | :-- |
| **Last used** and a time | The last session it started on this computer ran Tisty's hooks |
| **No sessions yet** | Its hooks are there, but no session has run them yet. In Codex, they run once you approve them with `/hooks`, and until then the row asks you to |
| **Paused for every agent in Door** | **Remind it when a turn starts and ends** is off |

An agent inside WSL shows no last use: its hooks keep their record inside the distro. When the Tisty plugin or extension brings the hooks, **Hooks** has no switch and says so: «The Tisty extension brings them, so Tisty doesn't write its own.».

Hooks you turn off, or declined in [Hooks and skills for your agents](#when-you-connect-an-agent), are not offered again: you turn them on with their switch.

## The hooks

### What they do

- **When a session starts**, the agent gets the last three open tasks any of your agents wrote in, on this computer or another one that synced, newest first, with who wrote each one and where, how many steps each has ticked and the next one, what moved since and what is pressing. It also gets one line on how git stands in the session's folder (branch, files uncommitted, commits not pushed), and a word when the state of the task that folder was on is older than its last edits, so another agent or account picks up even after a turn was cut. Commits another computer has not pushed do not show. With **Relay between your computers** on in both, they do: in a project you sent, the agent is also told how git was left on the other computer and whether this one has its last commit. How to turn it on is in [[Agents and MCP|Agents-and-MCP]]. It is about 2,000 characters, and it arrives even if the agent never calls Tisty.
- **When a turn edited files and wrote nothing in Tisty**, it hands the turn back once: if that was work on a task, leave it in one `task_edit_steps` (`action: "tick"` or `"set_state"`). If the agent lets it pass, the hook stays quiet until it calls Tisty again.
- **When a turn left every step of its task ticked** without saying it done, it hands the turn back once, for a `task_resolve` (`outcome: "done"`) with the proof. Never on a task of yours.
- **After a `git push`, a `gh pr create` or a `gh pr merge`**, if the agent already used Tisty in that session, it asks whether it finished a step or the task. In Claude Code, Devin Desktop and OpenCode the question comes at once; in the other agents, when the turn ends.
- **Before it keeps notes in a file of its own**, if it is about to create a text file outside a repository, or to propose a task card of its own in the Claude app without having written in Tisty earlier in that session, it asks once whether that belongs in Tisty, as the next section tells.

Work that edits no file, like planning or research, the hook at the end does not see: there the question Tisty asks in its own answers remains, and it reaches any agent. What they look at and what stays is in [[Privacy]].

### Before it keeps notes in a file of its own

An agent with Tisty in front of it sometimes leaves the work for another one in a `.md`, where nobody will look for it. This hook asks it **first**, only once, and lets it through if it insists.

| What it is about to leave | What Tisty names |
| :-- | :-- |
| Something to do: work to hand over, a plan, what goes on another day | A task: `task_create`, or `task_note` and `task_edit_steps` with `state` on the one there is |
| Something to read again: an analysis, a contract, a decision | A document: `workspace_search` and then `doc_edit` or `doc_create` |
| A task card of its own, in the Claude app | A task: `task_create` in its list, or `task_note` |

**It looks at new text files**: `.md`, `.markdown`, `.txt`, `.rst`, `.adoc`, `.org`, and those named `HANDOFF`, `NOTES`, `TODO`, `PLAN`, `PROMPT` or `BRIEF`, with no extension. Editing one that is already there does not ask. Of a command it looks only at where it writes what it says itself (`echo … > note.md`, `cat > note.md`, `tee`, `Set-Content`).

**It does not ask** about code, nor about files inside a project folder (one with `.git`, `package.json`, `Cargo.toml` and the like), a notes vault (`.obsidian`, `.logseq`), a temporary or settings folder, `node_modules`, the notes sessions leave for each other (`side-session-notes`), nor a pull request body (`*.pr.md`), a `README`, a `LICENSE`, an `AGENTS.md` or a `requirements.txt`. Nor about reminders, the turn's list of steps or subagents.

It asks **once per session and folder**, three folders a session at most. Every agent with Tisty's hooks has it; GitHub Copilot does not see files written with `apply_patch`, and only Claude Code has task cards. In Cursor it comes from Cursor's own hooks, not from Claude Code's, which Cursor also runs. Claude Desktop has no hooks, and an agent in the cloud does not run the ones on your computer.

**Example.** Marisol asks Claude Code for a summary of what is left “so Codex can carry on”. The agent is about to create `handover.md` in her Documents; the hook stops it once and tells it that a note someone will read later belongs in Tisty. So it leaves it on a task, with its steps, and gives Marisol the title:

```json
task_create { "title": "Finish the payments migration", "for": "agent", "list": "Work",
  "steps": ["Test the retries", "Tell the provider"] }
```

Had Marisol asked for exactly that file, the agent makes the same call again and it is created.

### Where they are written

| Agent | File |
| :-- | :-- |
| **Claude Code** | `~/.claude/settings.json` |
| **Codex** | `~/.codex/hooks.json` |
| **Cursor** | `~/.cursor/hooks.json` |
| **Antigravity CLI** | `~/.gemini/config/hooks.json`, under the name `tisty` |
| **Gemini CLI** | `~/.gemini/settings.json` |
| **GitHub Copilot** (its command line and the Copilot sessions in VS Code) | a file of its own, `~/.copilot/hooks/tisty.json` |
| **Qwen Code** | `~/.qwen/settings.json` |
| **Factory Droid** | `~/.factory/hooks.json` |
| **Devin Desktop** | its `config.json`: `%APPDATA%\devin\config.json` on Windows, `~/.config/devin/config.json` on macOS and Linux |
| **OpenCode** | a plugin of its own, `~/.config/opencode/plugins/tisty.js` |

Tisty writes only its own entries and leaves the rest of the file as it is, with the same two backups as the connection: `.before-tisty`, the first version it ever saw, and `.before-tisty-last`, the one from just before. A file it cannot read, it does not touch. OpenCode's file is Tisty's alone; if one of that name is already there and Tisty did not write it, it is left as it is.

There is no need to restart the agent for the hooks: it picks them up in its next session.

### They stay up to date

When Tisty opens with the door open, it looks at the hooks it wrote in your agents; in Claude Code and Gemini CLI, only once you gave the skills' or Agents' yes. Those still exactly as an older Tisty left them are brought up to date in place, and a card in the sidebar says so: «Tisty brought its hooks in Claude Code up to date». «Any you changed by hand stay as they were.» For Codex it adds «Approve it in Codex with /hooks.», since Codex asks again after every change.

If you did change them, the row says «It lacks Tisty's newest hooks, which help it keep its progress up to date. Update them to have them.», in amber, and **Update** writes them all again as Tisty's: a time or a filter you changed goes back to Tisty's.

### When they run another Tisty

Hooks keep the path of the Tisty that put them there. If you move Tisty or switch installers, they keep calling the old one. The row says so:

| The row says | What happens |
| :-- | :-- |
| **They run a Tisty that is gone** | «Its hooks point at `C:\…\tisty.exe`, which is no longer there». **Fix** points them here |
| **They run another Tisty** | That other one is still on this computer. **Fix** points them here, if you want |
| **Set up your own way** | «It runs Tisty from hooks written your own way. Tisty leaves them as they are and adds none beside them.» |
| **Could not be read** | Tisty could not read their file, so it does not touch it |

**Fix** shows you the file and waits for your **Yes, fix**. It changes only the program they call: the matchers, the times and a wrapper of yours stay as they were.

### Pausing or removing them

- **Remind it when a turn starts and ends**, in **Settings › Agents › Door**, pauses them in every agent without touching any file. **Hooks**, when you open each agent's row, then says «Paused for every agent in Door».
- **Stop it**, on the same **Door**, closes the door: while it is closed, the hooks stay quiet too.
- The **Hooks** switch, when you open an agent's row, takes out only its hooks; the **Listening** switch takes out the connection and Tisty's hooks.
- A row that is not connected but still has Tisty's hooks says «Tisty isn't connected, but its hooks are still in …», with **Remove them**.

### When the plugin or the extension brings them

The Tisty plugin for Claude Code and the Tisty extension for Gemini CLI bring their own hooks, in their own files. When Tisty knows they do, it writes none, so no hook runs twice, and **Hooks**, when you open the row, says «The Tisty plugin brings them, so Tisty doesn't write its own.». For Gemini CLI, the extension counts while it is installed, enabled for your user folder in `extension-enablement.json`, and its hooks are not switched off in Gemini's settings.

If you had Tisty's before installing the plugin or the extension, the row warns you: «The Tisty plugin brings them too, so they run twice. Remove these to keep the plugin's.», with **Remove them**.

The Claude Code plugin also connects Claude Code to Tisty. While it is on, Tisty writes no entry of its own in `~/.claude.json`: the row shows it connected, and **Listening**, when you open it, says «The Tisty plugin brings it, so Tisty doesn't write its own.». If both are there, from before, the row warns that Claude Code has two Tisty servers, names the file and offers **Remove Tisty's entry**, which takes it out and leaves a copy beside it ending in `.before-tisty-last`. Inside a WSL distro, Tisty does not mark Claude Code as connected through the plugin: **Connect** says the plugin already connects it and writes nothing.

The plugin's and the extension's records are your agent's files, so Tisty reads them only with a yes from you: the one for [Tisty's skills](#tistys-skills), the one for the [[Agents|AGENTS-Folder]] folder, or your first press to connect, complete or fix that agent, whose question names them. From then on it reads them each time it looks at that agent. Turning its **Listening** off, or **Stop reading the plugin** when you open its row, takes that last yes back.

## Your own hooks

Besides Tisty's, you can write your own: a script your agent runs at a moment you choose, for example one that stops an `rm -rf` before it runs.

### Making one

1. In the sidebar, **Agents › Global › Hooks**, press **+**.
2. **New hook** asks for the name, the kind of script (`.ps1`, `.sh`, `.py` or `.js`), **When** (when a session starts, when you send a message, before or after a tool, when a turn ends), the tools (terminal, writing files, MCP or any), the seconds at most and the agents. **Only this computer** comes ticked: that way it is born in your computer's folder; unticked, in Global, for all.
3. **Create** opens its page. The script goes in the code block, and the trigger in its `hook-` lines: `hook-event`, `hook-tools`, `hook-timeout` and `hook-agents`. If one of those lines is missing, repeated or unreadable, the hook is not registered.

### Register

**Register**, under the hook, shows you the whole script and the files it will touch: «Register guard.ps1 on this computer». With **Yes, register**, Tisty keeps the script on this computer, in Tisty's data folder, and puts in each chosen agent a single line that calls it: `tisty run-hook --name guard.ps1 --agent codex`.

- **It is one yes per hook and per computer.** **Apply here** never registers a hook, and another computer asks again.
- **If its words change**, it stops running until you register it again, on every computer: the row says «Changed since you registered it: it does not run until you register it again».
- **If you delete or archive it**, Tisty takes it out of every agent.
- **Codex** runs it only once you approve it there: «Approve it in Codex with /hooks».

| Agent | Where | What it lacks |
| :-- | :-- | :-- |
| **Claude Code** | `~/.claude/settings.json` | |
| **Codex** | `~/.codex/hooks.json` | |
| **Cursor** | `~/.cursor/hooks.json` | |
| **GitHub Copilot** | `~/.copilot/hooks/tisty.json` | MCP tools |
| **Antigravity CLI** | `~/.gemini/config/hooks.json`, under `tisty-` and the name | When you send a message |
| **Gemini CLI** | `~/.gemini/settings.json` | |
| **Qwen Code** | `~/.qwen/settings.json` | |
| **Factory Droid** | `~/.factory/hooks.json` | |
| **Devin Desktop** | its `config.json` | |

OpenCode runs only Tisty's hooks: yours are not offered there. In Factory Droid, a hook of yours is held back for the same reasons as Tisty's, which [Cases worth knowing](#cases-worth-knowing) tells, and **Verify** says what to move.

### What it gets and what it gives back

The script gets on its input the same the agent sends, plus `TISTY_HOOK_EVENT` and `TISTY_HOOK_AGENT`.

- **It ends with 0:** it lets the call through.
- **It ends with 2 before a tool:** it stops it, and the agent reads what it wrote to stderr. Tisty turns that into what each agent understands.
- **It ends with 2 when a turn ends:** it hands the turn back to the agent once, with what it wrote to stderr so it carries on, for example «Your reply came out in English: write it in Spanish». When the next turn ends, the hook runs all the same but does not hand it back, so it never goes round in circles. If the agent says neither whether it is already carrying on for a hook nor which session it is, Tisty lets the turn end.
- **Its time runs out:** Tisty stops it and lets the call through, and says so: always in a line on stderr, and, once per session for each hook, in a short note where the agent can read one. Before a tool, Claude Code reads it; after a tool, Claude Code and Devin; at the start of a session, every agent.
- **Anything else**, an error or a missing interpreter: it lets the call through.

When a hook of yours does not run as written, because it is not registered, it changed, its interpreter is missing, it could not start or its time ran out, Tisty also notes it in this computer's log, once per session and reason: the hook's name, the agent, the distro if there is one and the reason, never the script or what it wrote. It also notes when it cannot take a hook you deleted out of its agents.

On Windows, `.ps1` runs with Windows PowerShell, `.sh` with Git's bash (never WSL's), `.py` with `py -3` and `.js` with Node. With the agents' door closed, none runs.

### In a WSL distro

Under the hook, each WSL distro on this computer has a row of its own, «Ubuntu · WSL», with its own **Register** and **Verify**. It is another yes, apart from this computer's, and the row shows while the hook can be registered here. With **Yes, register**, Tisty keeps the script for that distro, in LF and without a BOM, and writes in the distro's agents the same line, with the distro at the end: `tisty.exe run-hook --name guard.sh --agent claude-code --wsl <id>`.

- **It runs inside the distro**, with its Linux: `.sh` with `bash`, `.py` with `python3`, `.js` with `node` and `.ps1` with `pwsh`, in the folder the agent works in, so it sees `/home/...` paths and the distro's git. While it runs, a copy sits in `~/.cache/tisty/hooks`, and it goes when it ends.
- **The interpreter is looked up on the distro's basic PATH**, without your profile or the agent's variables: a `node` installed with nvm is not found. If it is missing, it lets the call through and says so.
- **It needs Windows programs turned on in the distro** (`[interop] enabled`), like Tisty's hooks, which also call `tisty.exe` through `/mnt/c`. Looking at the row does not start the distro; **Register** and **Verify** do.
- **If you change its words**, it stops running in the distro until you register it there again. **If you delete or archive it**, Tisty takes it out of the distro's agents.

### Verify

**Verify** says, agent by agent, what is in its file today: «Registered, runs this Tisty», «Not in its file», «Runs another Tisty», «Written your own way: left as it is» or «Has no such moment». **Try it once** runs the script for real, on this computer or, from a distro's row, inside it, with a sample of what the agent would send, and tells you how it ended: «It ended with 2: it stops the call» before a tool, or «It ended with 2: it hands the turn back once» when a turn ends, with what it wrote. Before you register it, it shows you the script and asks **Run it**. An agent may see another PATH than Tisty: what runs in the try may not run there.

No agent makes, changes or proposes a hook: through MCP it is always refused.

## Tisty's skills

A skill is a folder with a `SKILL.md`: your agent always reads its description, and the rest only when what you ask fits it. Tisty brings eight, inside the app:

| Skill | What it teaches your agent | Ask your agent |
| :-- | :-- | :-- |
| `tisty-idea` | Saving an idea when you ask, as one short name on Ideas that brings it back; the detail waits for its definition | “Save this idea” |
| `tisty-define` | Grilling you on what you want to define, one question at a time with its recommendation, the important branches first; at the close it leaves one readable definition document and the plan made from what you decided | “Grill me on this” |
| `tisty-task` | Turning a defined project into its design document and a task with its parts, each naming the other; on a definition that has its plan, it goes on from that plan | “Let's build it” |
| `tisty-bug` | Filing a bug you ask for as a well-formed task, with what fails and how to see it; when it blocks a task, that task's state says so. It never fixes it | “Log this bug” |
| `tisty-report` | Writing up what was audited or investigated as a document anyone can read, with each finding and its evidence | “Write up the audit findings” |
| `tisty-daily` | What you did today, in a few lines by list, or as you ask, from Tisty and your agent's own sessions of today. It only reads, unless you ask for the diary | “What did I do today?” |
| `tisty-handoff` | Leaving work ready for the next session, in a task and never in a loose file | “Leave this ready for the next agent” |
| `tisty-consolidate` | Putting one document back in order: a diagnosis first, and nothing deleted. Only when you name it | “/tisty-consolidate Budget 2027” |

Each one reads the whole conversation before it writes, and keeps what matters in your own words: what was decided and why, what was ruled out, what is still open, the exact error or the evidence as it appeared. What nobody said, it asks rather than fills in, and what it left in Tisty it names with a link that opens it. An agent that does not read skills gets the same text from Tisty when it asks.

The phrases need not be exact. You talk to your agent in your own words, except for `tisty-consolidate`, which you call by its name: in Claude Code it only runs when named, as `/tisty-consolidate`. `tisty-idea` acts only when you ask to save an idea, never on its own, and `tisty-bug` only when you ask to log a bug: when your agent comes across one, it offers it in a line and waits. `tisty-report` writes up something already investigated, never a status report. `tisty-define` asks before it makes a folder for the definition, and `tisty-daily` reads only your messages and its final answers from its sessions of today, filtered and capped. The chain is idea → definition → task: one tag per project, shared by the idea, the definition, its plan, the document and the tasks, and when a task is filed from an idea, the idea leaves the Ideas sheet.

“Where were we?” has no skill of its own: the hook that runs when a session starts already hands the agent its open tasks, and Tisty's own instructions tell it to start with `workspace_catch_up`. **Each agent picks up its own**: it goes to the last thing it left, not another's; to carry on with what another left, name it by its title.

`tisty`, `tisty-catch-up` and `tisty-plan`, which became `tisty-define`, are retired: Tisty removes the copies it left in your agents' folders by itself, unless you changed them.

**They are not the ready-made requests.** Tisty also hands your agent [eight requests](Agents-and-MCP#ready-made-requests-and--mentions) used as commands, like `/mcp__tisty__pick_up`. You type a request; your agent picks a skill when you talk to it in your own words. They do the same work, except `tisty-consolidate`: the `tidy` request (and its old name `consolidate`) tidies what Tisty keeps, while the skill compacts one document you name.

**They are not documents of yours.** They live inside the app, not in your store: they do not travel to your other computers, they do not show up in a search, in [[Brainsty|Brainsty-Network]], in the history or in an export, and no agent can name or change them through the MCP.

### Where they go

| Agent | Folder |
| :-- | :-- |
| **Claude Code** | `~/.claude/skills/tisty-idea/`, `~/.claude/skills/tisty-define/`, `~/.claude/skills/tisty-task/`, `~/.claude/skills/tisty-bug/`, `~/.claude/skills/tisty-report/`, `~/.claude/skills/tisty-daily/`, `~/.claude/skills/tisty-handoff/`, `~/.claude/skills/tisty-consolidate/` |
| **Codex**, **GitHub Copilot**, **Gemini CLI**, **DeepSeek Harness** and **Cursor** | `~/.agents/skills/…`, a single copy they all read |
| **OpenCode**, **Kilo Code**, **Factory Droid**, **Amp**, **Qwen Code**, **Roo Code**, **Windsurf** and **Devin Desktop** | the same `~/.agents/skills/…`, which they read too |
| **Kiro** | `~/.kiro/skills/…` |
| **Cline** | `~/.cline/skills/…` |
| **Antigravity** | `~/.gemini/config/skills/…`, or `~/.gemini/antigravity/skills/…` when only that folder of Antigravity's is there |

`~` is your user folder: `C:\Users\you` on Windows and `/Users/you` on macOS. The card shows only the folders of the agents you have on this computer, and the shared folder's row names every agent that reads it, such as «Codex · Copilot · OpenCode»: turning them on or off there does it for all of them.

These are Tisty's eight skills only. Your own skills in the [[Agents|AGENTS-Folder]] folder are written for Claude Code, Codex, GitHub Copilot, Gemini CLI, Cursor and DeepSeek Harness, as that page tells.

**Inside WSL.** Each distro listed in **Connected** has its own **Tisty's skills** row, with a yes of its own. Tisty writes only into that distro's default user's home, in LF, and never starts a stopped distro by itself.

### Turning them on

They come with the yes that connects an agent, or with the one in the welcome. You can also turn them on from their card: **Change**, on **Skills**, when you open an agent's row, opens it.

The card says what they are, **Where they go on this computer**, with one row per folder, and, folded, **How to use them**. Its yes says what Tisty writes and reads: one folder per skill, the files already in those folders so as never to write over one of yours, and in Claude Code its plugin's records, to know whether the plugin brings its hooks. **Turn on here** writes them; your agent sees them from its next session. At the foot, «From Tisty 1.50.0» says which version yours come from.

**They need no Agents folder.** If you never opened [[Agents|AGENTS-Folder]], or keep it unsynced, the skills still reach every agent on this computer: their yes is a different, smaller one.

### What each folder says

| The card says | What happens |
| :-- | :-- |
| **In sync** | That folder's copy is this Tisty version's |
| **About to be written** | Once on, it is written on the next round, as when you open a newer version |
| **A skill that is not Tisty's: left as it is** | That folder already holds a skill with the same name, or a file Tisty did not write. That whole skill stays out |
| **Changed outside Tisty: left as it is** | You edited or deleted a file of Tisty's copy. It stays as you left it, and no longer updates |
| **The folder is a link: left as it is** | The folder, one it sits in or a file of its own is a symbolic link or a junction. Tisty does not write through it |
| **Cannot be read: left as it is** | Tisty could not read or write a file in that folder |

When you open each agent's row, **Skills** sums it up: **On for every agent** or **Off for every agent**, which other agents read that folder and, when it is not all well, **To bring up to date**, **Not all up to date** or **Not here**, with a line saying why.

If you have a skill of your own with the same name in the **Agents** folder, like your own `tisty-handoff`, yours wins, in every agent, once this computer gave its yes to Agents: «You already have a skill named tisty-handoff in Agents, so Tisty's is left out.».

### They update by themselves

When you update Tisty, the next time you open it, it writes each skill's new version into the folders that are **In sync**. A copy you changed, or a folder that is not Tisty's, is left alone.

### Turning them off

**Turn off on this computer**, on their card, first tells you what it does: «Turning them off takes Tisty's untouched copies out of your agents' folders, with a backup, and the skills stay in Tisty, ready to turn on again. A copy you changed stays in this card.».

- **Turning off is not deleting.** The skills stay inside Tisty, and **Turn on here** puts them back.
- **Nothing deletes them.** There is no **Delete** on the card or in the Agents folder, and no agent can take them out through the MCP.

### In the Agents folder

If you use the [[Agents|AGENTS-Folder]] folder, **Agents › Global** shows a fixed row under **From Tisty**, **Skills and hooks**, with a dot: green when either is on, hollow grey when they are off, and amber only when an agent asks you for something, such as approving its hooks in Codex. Hooks in some agents and not in others are not a warning. A click opens **Tisty in your agents**, a summary of both parts, such as «Hooks: in 4 of 6 agents», with what each agent asks of you and **See in Agents**, which takes you to **Connected**.

- **It has no menu.** It is not a document.
- **Bring does not bring them.** If you turned the skills on before opening Agents, their copies show as **Tisty's own**, and never become documents of yours.
- **Pausing Agents does not reach them.** Pausing an agent, or stopping sync for the whole folder, holds your documents. Tisty's skills follow their own yes.

### With the Tisty plugin

- **Claude Code.** Since its 1.7.0 the Tisty plugin brings no skills: Tisty writes them to `~/.claude/skills` whether the plugin is installed or not, so each one is there once and is always the one your Tisty serves.
- **An older plugin.** A Tisty plugin older than 1.7.0, in Claude Code or Cursor, still brings skills of its own, and your agent lists those too, such as a second `tisty-handoff`. The card says so: «A Tisty plugin older than 1.7.0, in Claude Code or Cursor, brings skills of its own: update it so each one is listed once.». Updating the plugin takes them away.

## When you connect an agent

**Connect to Tisty**, in an agent's row, asks once and names the three parts:

> **Connect Claude Code to Tisty**
>
> Tisty gives Claude Code its listening: it can read and write in your Tisty.
> It adds Tisty's skills, which power it up to create tasks, documents, daily notes and ideas in Tisty.
> And its hooks, which help keep the progress up to date: at the start the agent gets what it left open and, at the end, it is reminded to note what it did. One of them can pause a call to ask whether some notes belong in Tisty.
>
> It writes in: `~/.claude.json` · `~/.claude/settings.json` · `~/.claude/skills`
>
> **Connect** · **Not now** · **Choose by parts**

- **Choose by parts** shows the hooks and the skills as ticks, with what each one does, for whoever wants only the listening.
- **Connect the 3 found** does the same for all of them at once. The ones inside WSL too.
- **If the hooks cannot be added**, because their file could not be read or the plugin or the extension already brings them, the agent is connected all the same and Tisty tells you, with no hooks twice. **If the skills cannot be turned on**, the same.
- An agent with no hooks, like DeepSeek Harness or Kiro, is offered only the skills.

Quit the agent completely and open it again for it to see Tisty.

If you already have connected agents and one of them lacks the hooks or the skills, **Settings › Agents** also offers them above the tabs, in **Hooks and skills for your agents**, with the same yes and the files written out first. **Not now**, or unticking a part, means it is not offered again.

## A case from end to end

Yisset uses Codex, which she connected to Tisty months ago, without hooks. Today she installs Claude Code on the same computer.

1. **She connects Claude Code.** In **Settings › Agents › Connected**, she presses **Connect to Tisty** on its row, reads the three parts and the files, and presses **Connect**. The row says «Listening · Hooks · Skills» and, when she opens it, **Hooks** says «No sessions yet». She quits Claude Code and opens it again.
2. **She gives it a job.** Yisset asks it to plan the export of the monthly report. The agent files it as a task with four steps, and that afternoon it reads the format, ticks the first step and leaves the state.
3. **“Where were we?”** The next day, when the session opens, the hook hands Claude Code the open tasks it wrote on this computer, and **Hooks**, in its row, now says «Last used: 09:12». Tisty's own instructions tell the agent to start with `workspace_catch_up` and open the task it was on; the state comes first, with what was decided the day before.
4. **It works and ticks.** Once the export is done, it ticks both steps and the state in a single `task_edit_steps`. Had it forgotten, the hook would have handed the turn back once, because it edited files without writing anything in Tisty.
5. **“Leave this ready for the next agent.”** The `tisty-handoff` skill asks it to leave it on the task, not in the conversation: the state up to date, and a note with what it ruled out, the next step and the branch.
6. **Codex carries on.** Codex's row says «Listening · Skills»: Yisset never gave it hooks, and keeps it that way; Codex reads Tisty's skills anyway, since they landed in the shared `~/.agents/skills`. She names the task by its title, and Codex reads Claude Code's state and note before carrying on.
7. **Weeks later, the plugin.** Yisset installs the Tisty plugin in Claude Code. Its row warns «The Tisty plugin brings them too, so they run twice. Remove these to keep the plugin's.»; she presses **Remove them**. The skills stay where Tisty wrote them, in `~/.claude/skills`: the plugin brings none.

What she sees in Tisty along the way, the task's row, its state and **To confirm**, is in [[How an agent works|How-an-Agent-Works]].

## Cases worth knowing

- **On another computer.** The hooks and the skills are decided on each computer: a yes at home does not count at work.
- **Before any yes**, the skills' or Agents', Tisty opens nothing inside your agents' folders beyond the files where it connects and writes its hooks: of the rest it only looks at which ones exist. It reads the plugin's or the extension's records only from your first press to connect, complete or fix that agent.
- **With the door closed.** The skills stay in your agents' folders, but every call to Tisty is refused and the hooks stay quiet.
- **Without a home folder.** When the agent runs Tisty with no home folder it can find, the hook does not run and says so on stderr: «Tisty: the hook could not find this account's home folder, so it did not run.»
- **Codex** runs the hooks only once you approve them there: «Approve it in Codex with /hooks.». Each time Tisty changes them, Codex asks again.
- **Claude Desktop** has neither hooks nor skills, and only the question in Tisty's answers reaches it. **DeepSeek Harness**, **Kilo Code**, **Amp**, **Roo Code**, **Windsurf**, **Kiro** and **Cline** have no hooks, but get the skills. **Devin Desktop** has the hooks and reads the skills from `~/.agents/skills`.
- **Factory Droid.** Tisty adds no hooks while they would leave hooks of yours without effect, and the row says which case it is: hooks of yours for one of those moments in `~/.factory/settings.json`, which you move to `~/.factory/hooks.json`; Droid still reading the old `~/.factory/hooks/hooks.json`; or a moment left as an empty list in `~/.factory/hooks.json`.
- **Devin Desktop** keeps its hooks in its `config.json`. When it runs the hooks in Claude Code's settings, Tisty answers them as Devin's, and hands a turn back only once.
- **OpenCode** runs Tisty's hooks through its plugin, `~/.config/opencode/plugins/tisty.js`.
- **Gemini CLI** runs the hooks only in folders you trusted. Its Tisty extension brings them too, and Tisty recognises it as it does the Claude Code plugin: while the extension is on, Tisty does not write its own hooks and the row says the extension brings them, so there is nothing to add by hand. Turned off for your home folder, it no longer counts, and Tisty writes its hooks.
- **Cursor** also runs Claude Code's hooks. Even when both fire, Tisty hands the turn back only once.
- **GitHub Copilot** may spend a premium request on the turn handed back.
- **A development build** of Tisty carries no skills: the card says so, and **Turn on here** stays off.
- **If Tisty lost its record**, say after reinstalling the system, turning the skills on claims back as Tisty's the copies that are identical, byte for byte, to this release's. Any other stays yours.

## What they read and what travels

- **The hooks** write only their entries in the file named. When Tisty opens and when Settings opens, with the door open, it reads those files and the connection's, to see whether they point at this Tisty and are up to date; it writes only its own untouched entries, and tells you. For Claude Code and Gemini CLI it also reads the plugin's or the extension's records, with the skills' or Agents' yes, or after your first press on that agent. Each hook's marks for a session, and the time of the last session start, stay in this computer's cache and do not sync. What they hand the agent when it starts, the titles of a few tasks, travels wherever that agent travels.
- **The skills** write only one folder per skill. They read the files in those folders, so as not to write over one of yours, and in Claude Code its plugin's record, to know whether it brings its hooks. Nothing else of your agents is opened.
- **The skills' yes** is kept in `data/agents/` inside Tisty's folder, on this computer. It does not travel with sync, backups or parcels. The hooks keep no separate yes: Tisty knows whether they are there by reading their file.

All of it, file by file, is in [[Privacy]].

## Where next

- [[Agents and MCP|Agents-and-MCP]]: connecting an agent, the door, the ready-made requests and what it costs.
- [[How an agent works|How-an-Agent-Works]]: a whole session, call by call.
- [[What an agent may do|MCP-Permissions]]: its word on your tasks and **To confirm**.
- [[Agents: your agents' rules, skills and memory|AGENTS-Folder]]: your own rules and skills, written once for all your agents.
- [[Tools reference|MCP-Tools]]: every tool the skills use.
