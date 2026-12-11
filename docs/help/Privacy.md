# Privacy

Tisty collects nothing. It keeps nothing of yours on a server either.

There is one exception, and it is yours to make: a document you share by link goes, sealed, to [Folio](https://github.com/rgdevment/Folio-by-Tisty), a separate service.

- No account.
- No telemetry.
- No analytics.
- No crash reports.

That is not a promise you have to take on trust — it is a property of the code, which is [public](https://github.com/rgdevment/Tisty). Run a network monitor against it if you like.

This page is a summary. The full policy, including the parts that are not reassuring, is [PRIVACY.md](https://github.com/rgdevment/Tisty/blob/main/PRIVACY.md). The security reasoning is in [SECURITY.md](https://github.com/rgdevment/Tisty/blob/main/SECURITY.md).

![Software out of conviction, not subscription: no account, no subscription, no telemetry, and your files stay on your computer](https://raw.githubusercontent.com/rgdevment/Tisty/main/assets/screens/web/en-10-close.png)

## What is stored

Almost everything lives in one folder on your disk. Nothing is obfuscated, and nothing is in a format only Tisty can read.

Here is what it holds, one thing at a time.

**Tasks and events**

They are kept as plain-text JSONL: an append-only log. Readable with `cat`, searchable with `grep`, parseable with `jq`.

**Documents**

Plain Markdown files.

**Agents, if you use it**

Your agents' rules, skills and memory, kept as documents.

If you sync it, Tisty also writes the files each agent reads. Those sit outside this folder ([what it reads and when](#your-agents-in-the-agents-folder)).

**Earlier versions of your documents**

- They are Markdown like the documents, in the `history` folder.
- Each is kept 30 days from when it was replaced, or what you choose in **Settings › Documents and signature › Keep earlier versions for**.
- The latest of each document never runs out. Neither does what **Put back what it said before** would bring back.
- They stay on this computer: never synced or put in a parcel.
- They are carried by your backups.

[How they work](Documents#earlier-versions).

**Words a save refused**

Sometimes a save cannot happen:

- a document got locked or too long while you were writing;
- or a table's change came after you left its page, or while that same place was changing.

Tisty keeps what it could not save in the window's own storage on this computer. It stays there until you put it back, discard it or delete the document in this window.

It is never synced, backed up, put in a parcel or shared by link.

**A change cut short**

If the computer or Tisty stops while a change is being written, the last line of the log can be left half written.

- Before reading, Tisty moves that half line out to `active.torn`, beside the log, so everything else reads as before.
- It can hold words of that change, such as a task's title.
- It stays on this computer: never synced, put in a parcel or put in a backup. Restoring an older backup that holds one leaves it out.
- The window, or the agent that calls next, tells you once.
- Tisty deletes it 30 days after the last half line was set aside.

**Your diary**

- It is Markdown like any document: a book a year.
- No agent sees it until you open it from the Diary itself, on Tisty 1.48 or later.
- It is never shared by link.
- It travels with your sync and your backups like the rest, and inside a `.tistyx` parcel when you export everything.

**Attachments**

The files themselves, unmodified.

**Brainsty's base**

It is how your things are tied, the weighty words of each document and task and which things are alike. It lives in this computer's cache.

- It rebuilds itself from what you keep. So it is not synced and does not go in a parcel, to Folio or to an export.
- It does not go in your backups either.
- Hidden and dropped tasks, your diary and the documents in Agents leave no words there.
- Of the rest only the prose counts: not code, not paths, not a task's progress notes.

[How it works](Brainsty-Network#alike).

**Your repositories and their commits**

So a pull request kept on a task can show its commits, Tisty reads them from the git on this computer.

- It reads the commits of its branch: author, date, message and the files they change. And the repository's `origin`, as your git settings rewrite it.
- It never asks GitHub, GitLab or any other host, never asks git to fetch, and keeps nothing of what it reads.
- It runs git by its absolute path, the first one in an absolute folder of your PATH, so a git inside a repository never runs in its place.
- It never changes your git settings. For a repository another user owns, it shows you the command that allows that folder alone, and you decide.
- With a git older than 2.44, a partial clone that left trees out may still fetch them when those files are listed. Tisty asks git not to, and newer versions obey.
- On a Mac without the developer tools, Tisty never starts Apple's own `git`, so Apple's installer never comes up.
- If this computer has no git, Tisty says so.
- To say whether a branch can be merged, git works the merge out in a temporary folder of Tisty's own, deleted when it is done. Your repository is never written.
- On a Mac, if you did not let Tisty read that folder, it says so, and **Open System Settings** takes you to Privacy & Security › Files and Folders. macOS asks for that permission in Spanish and French too.
- Each computer keeps its own index of which folder holds each repository, `repos.json`, in its cache. It holds the repository's normalized address and the folders you chose for it.
- It is written only when you choose a folder, and only if that folder's `origin` is that repository.
- It is never synced, backed up, put in a parcel or shared by link.
- The window does that reading only when you open the page of a pull request on a task kept in layers.

**An agent's note on a document**

It is the one an agent leaves with `doc_annotate` (`action: "summarize"`) for the next reader.

- It is one more event in the log. So it travels to your other computers with sync, to your cloud and to your backups.
- It never leaves through Folio or in a `.tistyx`.
- The window does not show it.

[What each tool does](MCP-Tools#documents).

**Local settings**

They include this machine's identifier and signing key. The private half of the key never leaves the machine.

**Your phrase, if you make one**

It is the 24 words that encrypt your cloud.

- They are kept on the computer where you made them: in the system keychain on macOS, or a file sealed for your user on Windows.
- Never synced, backed up or put in a parcel.
- Nobody from Tisty or Folio will ever ask you for it. Anyone who does is trying to trick you.

**What you share by link**

- Each link's key and the tokens that manage or edit it live in the log. That way your other computers can manage it.
- They travel with your sync. So whoever can read an unencrypted copy can open those links.
- Once you stop sharing a document, the names of whoever edited it stay in the log too. That way, sharing it again can remind you who they were.
- How long Folio asked this computer to wait, and which documents it shared for the first time today, stay on this computer.

**Reminders booked with the system**

For each reminder of the coming month, the hour, the task's title and its identifier are handed to Windows or macOS. That way they ring with Tisty closed. They stay on this computer.

**Tisty's own log**

`tisty.log`, in the `private/` folder, tells what Tisty did and what went wrong, so a fault can be understood.

- It keeps times, counts, sizes, how long things took, the kind of each error, the names of the MCP tools an agent called and of that agent, and a print of each of your hooks in place of its name.
- It never keeps the text of your tasks or documents, the names of your lists or tags, what an agent sent or got back, or what a hook read or wrote. Your account name is masked, and so is the name of a document or attachment that turns up in an error.
- A crash keeps where in Tisty's code it happened and the addresses of the calls that led there. Its message only when that was written into the code.
- Of the libraries Tisty uses, it hears only a fixed list: the window and its plugins, those that reach the network, and the clock. Never those that read your text, hold account names, or show a notification's or the clipboard's contents. At most 200 lines each time Tisty runs.
- It takes about three files of 1 MB. Like the rest of `private/`, it never leaves this computer on its own: its lines go out only in a report you choose to share.
- Each time the window opens, lines an older version wrote with more than this are rewritten to keep only this.
- The [report for a bug](Settings#health) is made from it.

**A `private/` folder**

Anything placed there never leaves the machine, by any route.

**Nothing on your computer is encrypted at rest.**

- Your operating system's permissions are the protection.
- That is a decision, not an oversight: encryption would break the block-by-block merge of documents that syncing depends on.
- What Tisty keeps in a cloud it reaches directly is another matter: since 1.36 you can encrypt it with your phrase ([how it works](Sync-and-Backup#encrypting-your-cloud)).
- A folder kept in step by another program is never encrypted.

> [!WARNING]
> **An append-only log does not forget.** If a password ends up in a task, deleting the task removes it from what you see, not from the history underneath. And if it already reached the shared folder, it is on every machine that pulled it, plus your provider's version history. Keep secrets out, or in `private/`.
>
> A document does not forget at once either. A text you delete on purpose stays in its [earlier versions](Documents#earlier-versions), on each computer that held it when it was replaced. It leaves them once the version that holds it is past its limit and neither the latest nor what **Put back what it said before** would bring back. It also leaves when you empty its history or delete the document. Backups made in the meantime keep it: yours, and the last few Tisty writes on its own inside its private folder before a change, such as changing how you sync.

## Who can reach your data

It depends on where you keep your things:

| You choose | Who else can reach it |
| :-- | :-- |
| **Local only** (the default) | Nobody |
| **A folder your cloud client syncs** | That provider, under their terms |
| **Google Drive, connected from Tisty** | Google, under its terms. Tisty sees only its own hidden space there ([how it works](Sync-and-Backup#syncing-through-google-drive-directly)) |
| **OneDrive, connected from Tisty** | Microsoft, under its terms ([how it works](Sync-and-Backup#syncing-through-onedrive-directly)) |
| **Your own WebDAV server, connected from Tisty** | Whoever runs that server ([how it works](Sync-and-Backup#syncing-through-your-own-webdav-server)) |
| **Any of those three, encrypted with your phrase** | Nobody can read your files without your phrase or one of your computers. The provider still sees their names, sizes and how many computers you have, and may keep earlier unencrypted versions for a while |
| **A folder on your own hardware** (NAS, external drive) | Whoever can reach that hardware |
| **A document you share by link, through Folio** | Whoever has the link. Folio holds it sealed and cannot read it, but sees what [the full policy](https://github.com/rgdevment/Tisty/blob/main/PRIVACY.md#sharing-by-link) lists |
| **A backup zip** | Wherever you put it |
| **A report for a bug, saved or copied** | Whoever you paste it to. It is one text file you read first: counts, versions and the log's own lines, with no text of tasks or documents, no names of lists or tags, nothing an assistant sent, and no real paths — your folder comes out as `~` and your account name as `<user>` |
| **A `.tistyx` parcel you hand to someone** | Them, and whoever they hand it to |
| **A `.tistyx` locked with six digits** | Whoever has both the file and the number |
| **An agent you let in** | Whatever service that agent talks to |
| **What you keep in Agents** | The same as your other documents and, if you sync it, also each agent that reads those files and whatever service it talks to, even if you never let it in |
| **A task you save to your calendar** | Google or Microsoft, under their terms; with Apple Calendar, the Calendar app on your Mac and whatever it syncs with |

## The network requests Tisty makes

**On its own:**

Without you asking, Tisty does this:

- When it opens, and once a day after that, it downloads a small file to see whether a newer version exists. It sends nothing — no identifier, no task, no name.
- A Microsoft Store copy asks Windows what the Store has, and reads the Store's public catalog to see which version that is. It does so when it opens, every six hours, and when you ask. It downloads that same file only if the catalog does not answer.
- While you sync with Google Drive, OneDrive or a WebDAV server, it also reads, at most once an hour, a small signed file on GitHub. That file can pause syncing or lower its limits. It carries nothing of yours.
- When you open a document you shared that holds a language you kept from someone else, it asks Folio whether that language changed. It does so at most every quarter of an hour.
- If you turn on **Install updates automatically**, it also downloads the release file and the installer by itself when one exists. It checks them against the key in your copy, keeps them in its cache and installs them when you quit or open Tisty.

**Only when you ask:**

- **Update** in **Settings › Help and about** downloads the release file and the installer. Tisty refuses anything not signed with the key built into your copy.
- **Bring the preview** on a [link card](https://markdown.tisty.app/links) asks that page, once, for its title and picture.
- **The help** inside Tisty (the `?` at the foot of the sidebar) comes with your version and asks nothing.
  - Its **Tisty's Markdown** guide (also `F1` while you write) reads it from [markdown.tisty.app](https://markdown.tisty.app), so it is always the latest. Offline, it shows the copy that came with your version.
  - Its pictures are downloaded from GitHub only when you press **Download** above the help.
- **Show them**, on the line above a Markdown file opened from outside, asks each address the file names for its picture: one request per picture.
  - Nothing is fetched until you press it.
  - It asks again each time you open the file.
  - It refuses an address on this computer or your own network.
  - This is the viewer's alone: a document in your store draws no picture from the internet.
- **Opening a link**, with `Ctrl`/`⌘` + click while you write or a click while you read, opens your browser.
- **Save to my calendar**, on a task, opens Google Calendar's or Outlook's page in your browser with the title, the day and the hour, and the task's link in the address.
  - The event lands in your calendar only if you press **Save** there.
  - Tisty does not make that request: your browser does, and the address stays in its history.
  - With Apple Calendar, Tisty leaves a `.ics` file in its cache and the Calendar app opens it.
  - The task's description and notes never go.
- **Share**, on a document, reads a small signed file on GitHub to learn whether [Folio](https://github.com/rgdevment/Folio-by-Tisty) is open.
  - What you then confirm goes to Folio, encrypted on this computer. So do Sync, Pause, Stop sharing and opening a shared link.
  - Nothing is asked until you press.
- **Google Drive**, **OneDrive** or **your WebDAV server**, once you connect it from the window, is where Tisty sends and fetches your copies. Agents never touch the network.
- **Checking a WebDAV server** — it happens only when you connect it. Tisty signs in with what you typed and looks at its own folder there, and nothing else.
  - Only `https://` is accepted, except to this very computer.
  - The password never travels to any other address.
- **Checking the way to OneDrive** works the same as the check for Google Drive below, with one request to `graph.microsoft.com` that carries nothing of yours.
- **Checking the way to Google Drive** — it happens only while you connect Google Drive or move to it.
  - Tisty sends one request to Google's API host, `www.googleapis.com`, with no account, no token and nothing of yours in it.
  - It waits at most 10 seconds and goes through your system's proxy, never around it.
  - It only lets Tisty tell you whether a proxy, a filter at work or an antivirus is in the way, or Google itself is having trouble.
  - It never runs while syncing.
  - When a round of syncing cannot reach Google, Tisty reads the failure the same way, sending nothing more. It keeps on this computer only a word for what stood in the way, how many rounds in a row failed and since when, to warn you once it lasts.
  - A connection cut halfway through a transfer leaves no word at all.

**Widgets and `.html` files**

A [widget](Widgets) runs nothing and names nothing outside itself. An attached `.html` file is only a file: Tisty never runs it.

## Your identity when you share

**What it is.**

A pair of keys Tisty makes on this computer.

- One is secret and never leaves your computers.
- The other is public and only serves to check your signature.

**What it is for.**

Tisty signs each document you share with it.

Whoever opens it sees a fingerprint, a row of numbers that is always the same for you. That is how they know two documents come from the same person and that nobody altered them.

You can sign with an alias; it does not have to be your name.

**What Folio sees.**

- Your document is encrypted on this computer before it leaves.
- The key that opens it travels inside the link, after the #. That part never reaches Folio.
- So Folio cannot read the title or what you wrote.
- It sees your public key, to tell that two documents come from the same person.
- It never sees your name or your email.

**Your 24-word phrase.**

It is your identity's backup: with it, your other computers sign as you.

- Keep it outside Tisty, on paper or in a PDF apart.
- If you lose the phrase and all your computers, the identity cannot be recovered.
- Nobody from Tisty or Folio will ever ask you for it.

**If you lose a computer.**

1. Open **Settings › Security**.
2. Under **Your computers**, remove it with **Remove**.

Its key stops counting, and Folio tells whoever reads what it signed after that.

## Your agents in the Agents folder

In the **Agents** folder you keep your agents' rules, skills and memory as documents (Claude Code, Codex, GitHub Copilot, Gemini CLI and Cursor).

- With **Bring** you only copy them into Tisty.
- With **Sync**, Tisty also writes underneath the files each one reads.

How to use it, file by file and agent by agent, is in [[Agents|AGENTS-Folder]].

**What it reads, and when**

- **Agents in grey in the sidebar, and its card in Settings › Agents › Agents folder** before anything is brought, only check whether each agent's folder exists, such as `~/.claude` or `~/.codex`, to tell you which ones it found. They look at nothing inside.
- **When you click Agents and the first-time notice opens**, Tisty only looks at which files are in your agents' folders, with their names and sizes, to show you the list.
  - It opens none of them.
  - Those starting with a dot it does not even list.
  - Closing the notice with the X or `Esc` reads nothing more.
- **When you go into Agents, also on a computer that has not given permission yet**, for example one where Agents came in brought from another computer, Tisty makes that same list, to know whether there is anything to ask you: names and sizes only, opening no file.
  - **Look again** on that computer makes the same list to show you the first-time notice.
  - It opens nothing before your **Bring** or your **Bring and sync** either.
- **With Bring or Bring and sync**, it opens only the files you ticked in that list and brings them in as documents. That permission is this computer's: each of your computers asks for its own.
- **With Bring, Tisty does not write to your agents' files**, nor note any as written by it: they stay as they are until you choose Sync.
  - To show you what there is to bring, as in **Bring another file** or **Look again**, it looks again at which files are there, with their names and sizes.
  - Making in Agents the subfolder of each agent it finds touches no file either.
- **After that**, it opens only the files that belong to a document in Agents, to see whether they changed outside and, if it syncs, to write them. While it syncs, it also opens those it wrote for one that is gone, also the ones you chose to leave, to see whether they changed.
  - A **Global** skill is written to every agent Tisty finds on this computer, even one whose files you did not tick.
  - A rule whose level is `global` (`agent: global/rule/…`) is written to none, because it has no file in any agent.
  - An agent's rule placed in Global is written on each computer when you press **Apply here** on it.
  - Each computer reads and writes only its own folder. A document in another of your computers' folders is only read here. One at the root, which is for all, is not written until you press **Apply here** on this one.
  - A document is one file, word for word. Only words you wrote or approved reach a file.
  - A change made outside is never written over: it stays marked until you decide.
  - In `GEMINI.md` it only adds one line, `@tisty-rules.md`; the rest of that file is Gemini's.
- **The memory an agent writes itself** is brought in and shown, but Tisty never writes over it.
- **Inside a WSL distro**, with a yes of its own given there in Settings › Agents › Connected, Tisty writes into that distro what Agents writes on this computer (never hooks or your agents' memory). With another yes, it also writes its own skills.
  - It writes only into the distro's default user's home, never root's nor one on a Windows drive. It writes in LF, and nothing comes back from it.
  - It reads there only the files it wrote, to see whether they changed.
  - **Look in** starts a stopped distro to read it; writing never does on its own.
  - What it wrote and your yes are kept in `data/agents/`, one record per distro, with the rest of this computer's own record.

**What Agents never brings in**

- `settings.json` and your agents' other settings files (`config.toml`, `hooks.json`, `mcp.json`…), except one a skill carries in its own folder, and no credentials file (`.credentials.json`, `auth.json`, `.env`, `.pem`, `.key` or `id_rsa` keys…). It skips them by name and never brings them in.
  - For Agents and the skills, only Claude Code's `settings.json` is opened, with your yes to Agents or to Tisty's skills, to see whether the Tisty plugin is turned off. Nothing of it is kept.
  - Connecting an agent and adding its hooks is something else, with a reading of its own, and [The agents you connect](#the-agents-you-connect) tells it.
  - A document in Agents is only written where each agent keeps its rules, skills and memory, never to its settings or credentials files.
- A file that looks like it holds a token, a password or a private key is checked on this computer and left out, with a notice. The check looks for known shapes and may not recognise them all: keep secrets out of your agents' rules.
- Nor does it follow symbolic links or bring in files over 512 kB.

**What travels and what stays**

- **Your documents in Agents travel like the rest**: with your sync, your cloud (encrypted, if you encrypted it), your backups and a `.tistyx` parcel that carries everything.
  - An agent you let in through MCP reads them like any document. But it does not change them, move them or make one, nor put an `agent:` line on any document of yours.
  - It can only propose a change, which waits apart until you approve it on the card ([how](AGENTS-Folder#a-proposal-from-your-agent)).
  - The proposal travels with your documents, and nothing of it reaches your agents before your approval.
  - If the document is in another of your computers' folder, the agent reads it as data and not as a rule of its own for this computer, and cannot propose on it.
  - The `agent:` line of a computer's document also carries that computer's code, which travels with it.
- **While syncing, what you write in Agents reaches your agents**: each one reads its file and sends it to the service it works with, even if you never connect it to Tisty. Whether it syncs belongs to each computer, and does not travel.
- **Stays on this computer**, in `data/agents/` inside Tisty's folder:
  - this computer's yes to Agents and its yes to Tisty's skills;
  - whether it syncs;
  - which agents you paused;
  - which documents you applied or left out on this computer;
  - which of two documents rules here when they go to the same file;
  - what moved by itself into this computer's folder on updating;
  - a fingerprint of each file it wrote;
  - which of those files you left with your agents when you deleted what wrote them;
  - and the backups.

  None of that travels with sync, backups or parcels.
- **Before writing over** one of your agents' files, Tisty keeps the version that was there. Of each file it holds the original, backup #1, which is never deleted, and on top of it the last 20. It leaves no copies in your agents' folders.

**Stopping sync without losing anything**

With **Bring and sync** or **Sync**, sync stays on for this computer.

**If you want to pause or stop syncing**

- You can pause it for one agent or stop syncing the whole folder, with **Stop syncing** on its right-click or in Settings › Agents › Agents folder.
- No agent file is touched and no document is deleted.
- Not synced or hidden from the sidebar, Agents writes none of your agents' files.
- Paused, Tisty neither opens nor writes those files on its own: they stay as the last write left them, and your documents stay in Tisty.
- A pause belongs to this computer.

**If you delete a rule or skill**

Deleting a rule or skill from Agents asks once, right then, whether to take it away from the agents Tisty wrote it for:

- **Take away too** deletes each file after a backup.
- **Only from Tisty** leaves them and notes them on this computer, listed with **Review** in Settings › Agents › Agents folder.

A copy changed outside, or one a paused agent reads, stays and is asked about apart.

When a rule leaves Agents any other way, or is deleted on another computer, Tisty asks here before deleting its file.

Short of those answers Tisty never empties or deletes an agent's file, apart from its own skills' copies, below.

**Your agents' hooks**

- Agents never touches your agents' settings files. Hooks do, and only when you ask.
  - In **Settings › Agents › Connected**, turning **Tisty's hooks** on tells you which file it will write.
  - With your yes, it puts Tisty's hooks there, leaving the rest of that file as it is.
  - **Fix** changes which Tisty they call, and turning them off takes them out.
  - When they are read is in [The agents you connect](#the-agents-you-connect).
- **Your own hooks.** A hook you write in Agents reaches an agent only this way:
  1. You press **Register** on this computer.
  2. You say **Yes, register**, after seeing the whole script.

  Tisty keeps a copy of the script in its data folder on this computer, which is not synced or put in a backup or a parcel. In the agent's file it puts only the line that calls it.

  The script runs when the agent reaches that moment, or when you press **Try it once**. Whatever it does, it does with your permissions. Tisty keeps neither what goes in nor what comes out.

  To measure each hook, Tisty keeps one line per call in `cache/hook-runs` on this computer, for 30 days: the hook, the agent, when, the name of the tool the agent called, how it ended, the script's exit code, how long it took in all and how long the script alone took (`script_ms`), whether it stopped the call or handed the turn back (`acted`), whether it then wrote any reason to stderr (`spoke`, only that yes or no, never the text) and the first characters of the print of the yes it ran under. Once a day is over, the window also keeps beside its lines a compact copy in columns (a `.cols` file), with the same facts less the script's own time, so it measures a month without reading every line again. It is rebuilt from the lines whenever they change and goes with them after the 30 days. A call that went through without the hook's check also leaves a line in Tisty's log. To tell the agent so, before a terminal command it looks only at whether it is a `git push`, `gh pr create` or `gh pr merge`, and keeps only that yes or no, in the line of a call the hook did not answer in time. None of it is synced or put in a backup or a parcel. The window reads those lines to show how each hook has run and its rating, on its page and atop **Settings › Agents**. Those lines are kept even with measuring off, because the slow and unchecked warnings come from them. **Not now** on a hook's warning keeps, in the window's own storage on this computer, the hook's name, the reason and when its latest unchecked call happened or, on a low rating, the rating and the first characters of its version's print, so as not to repeat it.

  **For the rating, Tisty reads the script** you registered on this computer, each time the window looks at how your hooks run: it looks for whether it reads like it holds a credential, downloads something and runs it, talks to the network, reads where credentials are kept, answers the agent with what it prints or looks for files beside it. The card of a change an agent proposes to that hook reads the proposed script the same way, to show you what it adds. It reads them on this computer, sends them nowhere and keeps nothing it finds.

  **Bring one from your agents** reads the hook entries in your agents' files, and the script each one calls, only while that list is open. A hook you bring becomes an Agents document marked for this computer, with its script: like any Agents document it syncs to your other computers, keeps its versions and can be read by an agent you connected, though it runs only where you register it. One that reads like a credential is not copied, and the agent's file stays as it was unless, once the hook is registered, you say yes to taking that agent's own entry out; Tisty keeps that entry's text on this computer to put it back.
- **Tisty's hooks.** Tisty comes with hooks you can turn on and off whenever you like, in the agent you choose. Each one helps your agents in its own way, like reminding them to finish tasks, update documents or leave in Tisty what someone else will read.
  - To do that, they read on this computer the step the agent takes: the tool it calls and the file or command it uses.
  - Before a terminal command, they look at where it writes a text file and at which file it hands `git` or `gh` as a message or body (`-F`, `--body-file`, `$(cat …)`).
  - After a terminal command, they look at whether it was a `git push`, `gh pr create` or `gh pr merge`. When it was, they read that repository's `origin`, its branch and its last commit from the git on this computer, and the pull request's link from the command or what it printed, so the agent can record it on its task. They also look at which file it handed `git` or `gh`, to take it off the list of loose files.
  - Of that they keep only marks: one that it was said, so it is not said twice, the notice the agent has not received yet, until it gets it, and which loose file was handed over.
  - When a session starts, they look at no git state: that came with **Pick up** and **Relay between your computers**, which are off in this version, as said below.
  - They do not read the conversation or keep what the agent does. The one exception is measuring skills, below: in Codex and Copilot CLI they look at each message you send only to find a skill's name.
  - They leave only marks. Once seven days have passed, those are deleted when a session starts. The skill use lines are apart, below.
  - What they hand the agent, such as the titles of your open tasks, goes where that agent goes.
  - With **Relay between your computers** on, they also keep what **Relay between your computers**, below, says.
- **Which session wrote a task's state.** Each time `tisty mcp` starts, it makes up a random number for that connection, which says nothing of the agent, the conversation or your files, and keeps a file named after it in Tisty's cache on this computer while it runs, so other connections can tell it is still open.
  - When an agent writes a task's state, Tisty keeps there that number, the number the system gives the agent's program while it runs, and the time. Once seven days have passed, they are deleted when a connection next starts.
  - It is used only to stop another open session on this computer once, before it writes over that state, ticks the task's steps or says it done: that session is told to leave a note, or to read the task first if it took it over.
  - It never leaves this computer, is not synced, backed up, put in a parcel or shared by link, and is never shown.
- **Pick up and Relay, off for now.** In this version both are turned off when Tisty is built, not only hidden: no view and no setting, no record of agent sessions, no git read and nothing sent to your other computers. A file a computer had sent before stays where it was and is not read. The two items below say what they do, should they come back.
- **Pick up.** This view shows the open tasks your agents left half done. It reads them on this computer and keeps nothing new.
  - **Remove from Pick up** keeps one mark in your workspace: which task you took out, and the agent write it had then. **Show again** clears it. It syncs like the rest, so your other computers leave it out too.
  - **Copy for another agent** puts on your clipboard the task's title, list, steps left, state and latest note; which agent wrote in it last, on which computer and when; and its address in Tisty. Secrets and tasks out of an agent's sight are masked. The rest are your words as written.
  - Tisty sends that copy nowhere: it goes where you paste it.
  - **Get it ready for another computer** syncs at once. It also shows the git commands that leave nothing behind on this computer, with each repository's folder and branch. Tisty never runs them.
  - With **Relay between your computers** on, each row also shows its branch, what is not committed or pushed, and whether the last turn was cut. The copied block carries that git line too.
  - While Tisty runs, even closed to the tray, what an agent writes in Tisty syncs within seconds.
- **Relay between your computers.** It comes off on each computer. You turn it on in **Settings › Agents › Door**.
  - **What it keeps on this computer:** for 14 days, for each agent session, the folder, the branch, the last commit, how many files were left uncommitted, how many commits are not pushed, the task it last wrote and the times of its turns. It reads no conversation and no file's content.
  - **What leaves this computer:** nothing, until you send a project. Each new project waits for your **Send to my other computers** or **Don't send**, and you can leave out every project of an owner.
  - **What travels:** one small file per computer, with your sync. It holds branch names, short commits, those figures, times, the agent's name and the task's number. It never holds a path, nor a project's name or address.
  - **How a project is named:** by a code made from its address and your store. It hides the name at a glance, but someone with your sync folder could guess it by trying names.
  - **Encryption:** in a sealed cloud it is encrypted, like the rest of your history. In a folder another program keeps, it is not.
  - **Where it never goes:** into a backup, a parcel or Folio.
  - **How it is deleted:** turning it off deletes it here and empties the travelling file. **Delete on all my computers** asks every computer to delete its own when it syncs; one that is off does it when it is used again.
  - **When you restore a backup or join another place:** first this computer empties its file and syncs. If it cannot sync, the old file stays in the place it leaves.
  - **What Tisty cannot delete:** earlier versions your cloud keeps, and backups made by Tisty releases before 1.52.

**How much your skills are used**

So you can see which skills help you, which ones your agent never picks and which cost context in every session without being used, and clean them up or improve them, Tisty counts each use of your skills. That count stays on this computer: Tisty does not send it anywhere or sync it, and nobody else sees it. Only you do, on each skill's card.

Each use is noted in `cache/skill-runs`: when, the skill's name, the agent and who chose it, the agent or you. Never the message, nor what the skill did. When two hooks note the same use, such as the plugin's and Tisty's own, it counts once.

- **Where it sees it.** With Tisty's hooks on in an agent, Tisty writes in its hooks file a few entries for this alone:
  - Claude Code, in `~/.claude/settings.json`: `PostToolUse` for its `Skill` tool and `UserPromptExpansion`, which runs when you type a `/name`;
  - Gemini CLI, in `~/.gemini/settings.json`: `AfterTool` for `activate_skill`;
  - GitHub Copilot, in `~/.copilot/hooks/tisty.json`: `postToolUse` for its `skill` tool and `userPromptSubmitted`, which runs with each message you send;
  - Qwen Code, in `~/.qwen/settings.json`: `PostToolUse` for its `skill` tool and `UserPromptExpansion`;
  - Codex, in `~/.codex/hooks.json`: `UserPromptSubmit`, which runs with each message you send;
  - OpenCode, in the plugin `~/.config/opencode/plugins/tisty.js`, which asks about its `skill` tool.

  Besides, Tisty's hook that already runs after a terminal command notes a read of a `…/skills/<name>/SKILL.md`, and asking Tisty through MCP for the guide of one of its own skills leaves a line with its name.
- **What is read from a message.** In Codex and Copilot CLI, Tisty looks at the message you send only to find a `$name` or an already expanded `/name`, and notes it only if a skill with that name is installed on this computer. The message is never kept.
- **Your own commands.** In Claude Code and Qwen Code, `UserPromptExpansion` also runs with slash commands you wrote yourself, such as `/my-command`, so their name can be noted the same as a skill's. The window only shows the skills in your Agents folder.
- **How long it lasts.** Each day goes in its own file, and files are deleted once they are over 30 days old.
- **It does not travel.** It is not synced or put in a backup, a parcel or a link.
- **Where it cannot see it.** Tisty sees the use only in the six agents above. In any other, such as Cursor or Antigravity, a read with the agent's own file tool leaves nothing, and the skill's card says Tisty cannot see its use there. Tisty does not read your agents' conversations to find out.
- **To turn it off.** It comes on; **Measure the use of hooks and skills**, in **Settings › Agents › Agents folder**, or `skill_use = false` in Tisty's `config.toml`, turns it off:
  - Tisty takes those entries out of your agents, stops noting, and the window stops showing the use and your hooks' rating.
  - Tisty's plugin for Claude Code brings its entries fixed: they still call Tisty, which leaves without noting anything.
  - What was already noted stays in `cache/skill-runs` until its 30 days pass, or until you delete that folder.
  - Your hooks' lines per call, above, are still kept.
  - If Tisty's `config.toml` cannot be read, no use is noted.

**Tisty's own skills**

Tisty ships eight skills: `tisty-idea`, `tisty-define`, `tisty-task`, `tisty-bug`, `tisty-report`, `tisty-daily`, `tisty-handoff` and `tisty-consolidate`. They live inside the app, not in your store. How they are used is in [[Hooks and skills|Hooks-and-Skills]].

- **They stay in the app.** They never sync, and never go into a backup, a parcel or your cloud. No agent can name them or change them through the MCP. Only the text built into the installed release is written.
- **`tisty-daily` asks your agent to read its own session records of today only when you ask for them**, on this computer, to tell you what you worked on.
  - Those records stay where your agent keeps them, and Tisty never reads them.
  - What your agent reads of them enters its conversation, like anything it reads. So it takes only your messages and its final answers, filtered and capped, never a whole record.
  - Where it cannot read them, it goes on without them.
- **They have their own yes, on this computer.** **Turn on here**, on their card in **Settings › Agents › Connected**, is that yes. So are these buttons, which say the same before you press them:
  - **Connect**, when you connect an agent with their tick on;
  - **Turn on skills**, or **Add hooks and turn on skills**, in the **Hooks and skills for your agents** box.

  It needs no Agents folder, and a record copied from another computer does not count.
- **Before that yes, and with no yes to Agents either, their card opens nothing** inside your agents' folders: it looks only at which agents' folders exist and whether the copies Tisty wrote before are still there. With the yes to Agents alone, it reads the plugin's records, named below, and any copy Tisty wrote before, to tell whether it changed.
- **With it, Tisty reads and writes only this:**
  - one folder per skill in each agent's skills folder on this computer, such as `~/.claude/skills/tisty`, the shared `~/.agents/skills/tisty` (which Cursor, OpenCode and others read too) and `~/.kiro/skills/tisty`;
  - a copy an earlier Tisty left in `~/.cursor/skills/tisty`, only to take it away with a backup;
  - the other files already in those folders, to leave alone any skill that is not Tisty's;
  - for Claude Code, `plugins/installed_plugins.json` and `settings.json`, only to tell whether the Tisty plugin already brings them.

  Nothing else in those files is kept, copied or shown, and no rule, memory or other file of your agents is opened.
- **Pausing Agents does not reach them.** A pause, for one agent or for the whole folder, holds only your own documents; the skills follow their own switch.
- **They never write over your files.** A skill folder holding a file Tisty did not write, or a copy you changed, is left as it is.
  - The one exception: a folder holding exactly the files of this release, byte for byte and nothing else, counts as Tisty's copy. So it updates and goes when you turn them off.
  - They update by themselves when you open a newer Tisty.
- **Turning them off** takes out of your agents' folders only the copies still as Tisty wrote them, after a backup kept in `data/agents/`.
  - The skills stay in Tisty, ready to turn on again, and are never deleted.
  - A copy you changed is left for you to take away from the same card.
  - No file is ever taken away on its own or through the MCP.
- **Inside a WSL distro**, the skills are written only with a yes of their own given for that distro in **Settings › Agents › Connected**, only into its default user's home, in LF, and nothing comes back from it.

## The agents you connect

**Settings › Agents › Connected** writes Tisty into your agents' settings, and its hooks if you ask for them.

For that Tisty reads settings files of your agents, on this computer and sending nothing. Which ones, when and what for:

- **When Tisty's window opens and when Settings opens, with the door open**, it reads, of each agent it finds on this computer:
  - the file where it connects, such as `~/.claude.json`, `~/.codex/config.toml`, `~/.copilot/mcp-config.json` or `~/.cursor/mcp.json`;
  - in the agents that have hooks, the file that holds them: `~/.claude/settings.json`, `~/.codex/hooks.json`, `~/.cursor/hooks.json`, `~/.gemini/config/hooks.json`, `~/.gemini/settings.json`, `~/.copilot/hooks/tisty.json`, `~/.qwen/settings.json`, `~/.factory/hooks.json`, Devin Desktop's `config.json` and `~/.config/opencode/plugins/tisty.js`;
  - for Factory Droid, also `~/.factory/settings.json` and the old `~/.factory/hooks/hooks.json`, to tell whether its hooks would leave yours without effect.
  - to find other Copilot folders, such as `~/.copilot-work`, the list of names in your user folder, and the same two files inside each one.

  It looks only for its own entry and its own hooks, and at whether the program they name is there and is this Tisty. **It writes nothing in them until you click.**

  It never reads a WSL distro's this way: those, only when you press **Look in…** or, once you looked in it, the **Connected** tab.
- **With the door closed**, that reading does not happen. The ones that were already there do:
  - **Settings › Agents** reads the same files each time you open it, to show you how each one stands.
  - Until you answer the offer to connect your agents, Tisty looks at them when it opens and when you come back to its window, with the door open or closed, to know whether to offer it.
- **With your yes to Agents or to Tisty's skills**, it also reads Claude Code's plugin records, the ones below, when the app opens and when it shows your agents, to tell whether the plugin already brings its hooks. For hooks, it uses them only in **Settings › Agents** or when you press the button. It keeps nothing of them.
- **When you connect Claude Code, or add or fix its hooks**, Tisty first checks whether the Tisty plugin already brings them, even if you gave neither of those two yeses.
  - This happens when you press **Connect** with its hooks, the **Hooks** switch, **Add them**, **Update**, **Add hooks**, **Fix**, **Fix all** or **Yes, fix** and that writes them, or removes them because the Tisty plugin already brings them.
  - It reads `plugins/installed_plugins.json` in Claude Code's folder (`~/.claude`, or the one `CLAUDE_CONFIG_DIR` says; in WSL, that distro's). Only if the Tisty plugin is there, it looks at `settings.json` to know whether it is turned off.
  - That way it does not write hooks the plugin already brings, nor remove the ones it no longer does. If the plugin brings them, it writes none. If those files cannot be read, it neither writes nor removes. Either way, it tells you.
  - Nothing of those two files is kept this way. That the plugin brings them is remembered in memory until the window closes, or until it sees that it no longer does.
  - That first press is a yes of its own, kept with the others in `data/agents/` on this computer. From then on it reads those records each time it looks at that agent, until you disconnect it or press **Stop reading the plugin**.
  - For Gemini CLI it does the same with the Tisty extension: it reads Gemini's `extensions` folder, `extensions/extension-enablement.json` and `settings.json`.
- **When you press Connect, Add, Fix or Remove**, it reads the file again and changes only its own entry or its own hooks. It does not write if the file changed since it was shown to you for fixing, could not be read, or Tisty would not know how to change it without spoiling it.
- **What stays.**
  - Beside each file it changes, two copies: the one from before its first write, ending in `.before-tisty`, and the one from just before, ending in `.before-tisty-last`. It deletes them once nothing of Tisty is left in the file. If it made the file's folder, a third file, ending in `.before-tisty-folders`, says how many folders it made, and those folders go with the file if nothing else is left in them.
  - In the window's own storage, on this computer: which agents were already offered to you and, if you press **Not now** on a notice, which agent it was and the path it pointed at, so as not to repeat it, until it finds Tisty again.
  - None of that is synced or goes in a backup, a parcel or a link.

## No AI

Tisty does not use AI or machine learning on your data, and sends nothing to any model. The natural language is deterministic rules on your machine.

The same holds for what [Brainsty](Brainsty-Network#alike) thinks is alike. When it ties «Pagar la cuenta del agua» to «Pay the water bill», it understands and translates nothing:

1. It looks each word up in a fixed list of Spanish–English pairs: *pagar ≈ pay*, *agua ≈ water*.
2. It counts the ones that match.

**About that list**

- It comes from the [Open Multilingual Wordnet 2.0](https://github.com/omwn/omw-data), made by linguists.
- It comes inside the installer, and never leaves your computer or is looked up online.
- It learns nothing from what you write: it is the same for everyone and changes only with a new version of Tisty.
- Its authors and its licence are under **Settings › Help and about › Third-party notices**.

**If you connect an agent**

If you connect an agent of your own through [[MCP|Agents-and-MCP]], whatever it reads goes wherever that agent goes. That door comes open on a new install. **Stop it**, in Settings › Agents › Door, closes it.
