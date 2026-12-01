# Installation

Tisty runs on **Windows** and **macOS**. There is no Linux build today and no mobile app.

## System requirements

- **macOS** 13.3 (Ventura) or newer, on a Mac with Apple Silicon or Intel.
- **Windows** 10, version 1809 or newer, or Windows 11, on a 64-bit Intel or AMD processor (x64).
- **WebView2** 111 or newer, the part of Windows that draws Tisty's window. It comes with Windows and keeps itself up to date; if a computer lacks it, the `.exe` installer adds it.

An agent that runs on Linux inside Windows, under WSL, uses the Tisty installed on Windows: [[Agents and MCP|Agents-and-MCP]] tells how it connects.

## Windows

**Microsoft Store** — [Tisty in the Microsoft Store](https://apps.microsoft.com/detail/9PGVWXD8X93N). The Store keeps it updated; **Settings › Help and about** can ask the Store for an update on the spot.

**winget** — the Windows Package Manager takes the signed installer from GitHub Releases and then stands aside, because Tisty keeps itself up to date:

```console
> winget install rgdevment.Tisty
```

`winget upgrade rgdevment.Tisty` works too, and `winget uninstall rgdevment.Tisty` takes it away like any other uninstall.

## macOS

**Homebrew** — the tap is added and trusted once; Homebrew loads a tap that is not its own only once you trust it. After that Tisty keeps itself up to date:

```console
$ brew tap rgdevment/tap
$ brew trust rgdevment/tap
$ brew install --cask tisty
```

The `tisty-cli` formula, which installed only the command line, is no longer published since 1.31: see [[Command line|Command-Line]].

## Direct download

[GitHub Releases](https://github.com/rgdevment/Tisty/releases/latest) carries the signed installers:

- Windows: `.exe`
- macOS: `.dmg`, one per chip — `aarch64` for Apple Silicon, `x86_64` for Intel. Apple menu › *About This Mac* says which yours is. Homebrew picks on its own.

## Are the downloads signed?

Yes. The macOS disk images are signed and notarised by Apple, and the Windows installer is signed too. Tisty also refuses to install an update that is not signed with a key compiled into the copy you are running. Which licence applies to which build is explained in [DISTRIBUTION.md](https://github.com/rgdevment/Tisty/blob/main/docs/DISTRIBUTION.md).

## The first time it opens

Tisty asks up to three things:

1. **Which language** — English or Spanish. The window, the guide and the natural language all follow it, and **Settings › Look and window** changes it whenever you like.
2. **Where your copies should go** — a folder for [[syncing|Sync-and-Backup]], or nowhere if you only use one machine.
3. **What should Tisty call you?** — an optional alias to sign what you share; **Not now** skips it, and it is not asked when the Tisty you join already has one.

Then it **writes you a guide and opens it**, unless the place you chose already holds your Tisty: then it brings that instead. The guide is an ordinary document in your own store, in a folder of its own — yours to read, edit or throw away — and it shows from the inside what a document can hold. You can come back to it from **Settings › Help and about**, with **Open the guide**.

Everything else has an obvious default you can change later: Tisty starts with the computer and waits out of the way.

## Settings

The gear at the foot of the sidebar opens Settings on **Overview**, which tells you how everything stands and what needs something from you. **Search a setting** finds any setting by its name, and the eleven pages come in four groups:

- **This computer** — **Look and window** (language, look, start-up, what closing the window does and the hidden folders), **Tasks and reminders** (the capture shortcuts, the notices and your calendar) and **Documents and signature** (your alias, your name on PDFs and how much each document's history keeps).
- **Your data** — **Sync** (where your copies go), **Security** (your 24-word phrase, your computers and [encrypting your cloud](Sync-and-Backup#encrypting-your-cloud)), **Copies** (backups, documents from another Tisty, restoring and leaving) and **Storage** (where your files live, how much room they take, large attachments and freeing up space).
- **Connections** — **Agents**: the [[MCP door|Agents-and-MCP]], the agents connected here, the Agents folder and Tisty's skills.
- **Tisty** — **Health** (the store review, the quick index and reporting a problem) and **Help and about**: the version, updates, automatic updates and release candidates. At its foot, **Third-party notices** names each piece Tisty carries inside, with its version and its licence; the data of Brainsty's Spanish–English dictionary is there too, with its authors and WordNet's licence in full. **Licence texts** brings the full text of each licence in the core.

All of it, page by page and with examples, in [[Settings]].

## Updates

Tisty checks once when it opens, and once a day after that, whether a newer version exists — it sends nothing to ask. A Microsoft Store copy asks the Store when it opens and every six hours. If one exists, a line appears in **Settings › Help and about**, and **Overview** puts it under **To attend to**:

- a Microsoft Store copy is updated by the Store, and the line has an **Update** button once the Store offers it to this computer;
- a copy that owns its own folder gets a button.

Tisty downloads nothing unless you press it, or turn on **Install updates automatically** in **Help and about**: then the next versions download quietly and install when you quit or open Tisty, never while you work. It is off until you turn it on, Tisty offers it right after it updates, and it is not there on the Store's copy. If an update fails, **Download from the website** opens the releases page. Release candidates are turned on with **Take release candidates**, in **Help and about**; on the Microsoft Store copy that row says **Doesn't apply here**, because the Store keeps that copy up to date and offers no release candidates. If checking for or installing a version fails, the error shows on that same row. Details in [[Privacy]].

On Windows, when the Store or an installer closes Tisty to replace it, Windows opens it again by itself: a window in view comes back in view, and one hidden in the tray comes back hidden. What you had just typed on a document or a task's page is kept, and the same goes when Windows shuts down. A crash, a hang or a restart does not reopen it, and neither does a copy that ran for less than a minute.

## Where your data lives

- **Windows:** `.tisty` in your user folder — hidden, and closed to the other accounts on the computer. Turn on **Hidden items** in File Explorer's **View** menu to see it.
- **macOS:** `Library/Application Support/tisty` and `Library/Caches/tisty` in your home folder.

**Settings › Storage** prints the path, and **Show folder** opens it.

## Uninstalling

Uninstalling takes the program away and **leaves your tasks and documents where they are**, so reinstalling finds them as they were. To leave for good, delete that folder yourself.

If you use Agents, the hooks or Tisty's skills, what Tisty wrote in your agents' folders stays there. If you do not want it, take it out before uninstalling, from **Settings › Agents**: the skills with **Turn off on this computer**, the hooks with their switch under each agent, and the Agents files by deleting their documents with **Take away too**, or with **Review** on the Agents card for the ones you left. A copy you changed stays until you take it away. [Hooks and skills](Hooks-and-Skills) and [the Agents folder](AGENTS-Folder#deleting-a-rule-or-skill) tell it.
