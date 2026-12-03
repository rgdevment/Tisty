---
lang: en
---
# What is Tisty?

I started building Tisty to solve a problem of my own, and little by little I saw it was not only mine: everyone ran into it, and each solved it their own way.

This is a basic guide. In it you will find what you can do with Tisty, how it can help you through your day, and how I try to complement the work you do with your agents.

Tisty is a working memory you share with your AI agent, so neither of you starts from zero. You see the whole: where each project stands, what is left and what was decided. Your agent sees every detail: the task it was on, what it tried and what it ruled out. One memory, for both of you.

Your agent asks what moved since last time, opens the task it was on and reads only the section it needs. It works, notes what it did and tells you when something is done; you review it and close it. Nothing closes without you.

What you both keep comes in two kinds: what has to be done is a **task**, and what is worth reading again is a **document**. And finishing erases nothing: a finished task is archived with everything written in it, and months later a search tells how it was solved. And if you would rather work in a more personal way, with no agent, Tisty is just as complete for you: your tasks, your documents, your ideas and your diary, in sight and joined in Brainsty. The agent is one way to use it, not a condition, and you connect one whenever you like.

Everything stays on this computer, as text any program opens. It asks for no account, charges no subscription and sends nothing about how you use it. It is open source: anyone can audit it. There is no company behind it: I make it because I needed it, and I share it.

Read this guide at your own pace: each section stands on its own, and whatever you do not need today can wait. It is a document like any other, so you can touch all of it: click, write, try things. If you ever get lost, the `?` at the foot of the sidebar opens the full help, offline too. The gear, on that same foot, opens Settings on an **Overview** that tells you what needs something from you, and **Search a setting** finds any setting by its name. You come back to this guide from **Settings › Help and about**, with **Open the guide**. There, too, **Install updates automatically** lets the next versions download quietly and install when you quit or open Tisty, never while you work.

## You and your agent

Working with an agent means splitting the work: you decide where it goes and it takes care of the details. Tisty is made so those two halves understand each other.

### You read it, it reads it

A document in Tisty is a pleasure to read: headings, colours, callouts that bring out what matters, diagrams, tables and checkboxes, instead of a wall of text. Your agent reads the same document its own way: the outline first, then only the section it needs. And when it writes, it writes for you: Tisty asks it to keep things visual, ordered and easy to read, in the same language you use.

### Everything in its place

Tasks go in lists, documents in folders, and what is too much for one go is split into parts. So when you come back to a project after weeks, you see where it stood and your agent knows where to carry on.

How far it reaches: each person has their own Tisty and their own agents. It does not hand out work between people or run a team; when someone needs what you know, you share the document with them.

### Everything joined: Brainsty

Brainsty is Tisty's brain: everything you keep, with what joins it, drawn as one network. You see it from afar, as a map of all your projects, and up close, each document with its tasks. Your agent reads it as an index that tells it where to look without reading everything. You make the ties as you write: `[[` links a document to another, and `/` cites a task or creates a new one right there, in the document. What nobody tied and is about the same thing, Tisty marks apart as alike, with rules and word lists, with no AI.

![Brainsty: everything joined, the page of this guide that tells it and lets you try it](tisty:brainsty)

## How does it work?

It all starts with one question, and your agent asks it too: will you do it, or read it again? If you will do it, it is a task: it ends, sometimes the same day, and stays in the Archive as knowledge with a date. If you will read it again, it is a document: a manual, a recipe, a year of minutes, which you correct and add to for years. And if you do not know yet, it is an idea: it waits in Ideas until you sort it out. What simply happened, and you want to remember, goes in the Diary. This drawing tells the rest:

```mermaid
flowchart TD
  A[Something comes up] --> B{Will you do it,<br/>or read it again?}
  B -->|Do it| T[A task]
  B -->|Read it again| D[A document]
  B -->|Not sure yet| I[An idea in<br/>Ideas]
  I -->|Turn into a task| T
  I -->|File in a document| D
  T --> P[Its page: notes, steps,<br/>files, recordings]
  P --> S{Too much for one go?}
  S -->|Yes| K[Split it into parts]
  K --> C
  S -->|No| C[Complete it]
  C --> R[The archive:<br/>search tells you how you solved it]
  D --> G[Read, correct and add to it<br/>for years]
```

**Try it:** click the drawing and it opens large. Double-click it and you are in the diagram window: move a box, change a label, and **Save to «What is Tisty?»** puts it back here, in your guide. That is also how you start one of your own.

:::details An example: planning a trip

1. You create the task "Plan the trip south". On its page you note what you found out and what you ruled out, and you attach the booking PDF, the photo of the map or the audio from whoever recommended the place.
2. When the plan is clear, you split it into **parts**: "Buy the tickets", "Book the lodging", "Rent the car". Each one is a task with its own steps.
3. You complete the parts one by one, and then the trip. It goes to the Archive.
4. A year later, "where did we stay in the south?" finds it: its page, its parts and every step, as they were left.

:::

And if a task teaches you something you will need again, like the fix for a fault that comes back, keep it in a document as well.

---

## Your AI agent

Connecting an agent is optional: everything above works without one, and you connect it whenever you like. Your AI agent, whether GitHub Copilot, Claude Code, Codex or another, comes into Tisty through MCP, with a program that runs on this computer, with no account and nothing going over the network. What it writes is signed with its name: "by Claude Code", "by Codex".

From then on Tisty is its memory between sessions. Of a document it reads the outline first and then only the section it needs; on the task it is on, it ticks the steps and notes in its journal what it tried and ruled out. The next session starts there, and costs a fraction of rereading your Markdown files.

- **It can** propose tasks, write documents, add to or correct the ones it may write in, jot and sort ideas with you, and mark what has had its day, saying why.
- **It can say** that a task or a step is done. A task it does for you sits under **The agent does it**, apart from **Yours to do**, with the first lines of its proof, and waits in **To confirm** until you confirm it (several at once with **Confirm the N done**) or send it back with **Still to do**; what only you can do, it hands to a task of yours. The steps wait for you with **Tick them** or **Not yet**.
- **It cannot** close or delete a task, delete a document or an idea, tick a step of yours or move a day you set. On a task you wrote it may change the description, the page and the open steps, as in a document.
- **It does not see your diary** until you open it yourself. Open, it reads it and only adds to the end of today.

If you wrote in a document while it was reading it, it does not write over you: it is asked to read it again. And when something writes in the document you have open, the window tells you and offers to go back to what it said before; what your agent replaced is also kept as a version in its history, which **Going back to what it said before** tells, further down.

When you connect it, Tisty gives you two helps. They come ticked, and one card, **Tisty in your agents**, turns them on together:

- **The hooks**: when it starts, they bring your agent the tasks it left open, and when a turn ends they remind it to write things down.
- **Tisty's skills**: they teach it to save an idea, define a project, turn it into a task, tell you what you did today and leave work ready for the next agent. Asking in your own words is enough, like “Grill me on this”.

Both are optional: you turn them on or take them out whenever you like.

How to connect it, how to let it in or keep it out, and how to ask it for things, step by step, is on this page:

![Step by step with your AI agent: the page of this guide that tells it](tisty:agent)

### Your agents' rules, in one place

Each agent reads its rules from its own file: Claude Code from `CLAUDE.md`, Codex from `AGENTS.md`, Gemini from `GEMINI.md`. The **Agents** folder, at the top of the Library, gathers them in Tisty as documents. **Bring** copies them, to read and arrange them, writing nothing into them; **Sync** also makes what you write in each document reach that agent's file, word for word, with a backup before touching it; a skill written once in **Global** reaches all of them. A change you make outside is never written over, each computer has its own folder and writes only its own, and your agent does not write your rules: it proposes the change, and only you approve it. It sits in your sidebar from the start, in grey, and reads nothing of your agents' until you say so: you start by clicking it. In the [Brainsty](tisty:brainsty) network its files come hidden, so they do not cover what is yours, until you turn **Show AGENTS** on.

![Agents: your agents' rules, the page of this guide that tells it with examples](tisty:agents)

---

## Tasks

### Write the way you speak

There is no form to fill in. Type the sentence the way you would say it to someone, in the bar at the top, and Tisty picks out the day, the list and the priority as you type.

![Today's capture bar, "Add for today", with the hints of what it understands below: tag, list, priority, dates as you say them and every Tuesday](capture.png)

Each part it understands is coloured:

| You write | Colour | It understands |
| --- | --- | --- |
| ==tomorrow 10am=={blue} | blue | a day and a time, the way you would say them |
| ==on Friday=={blue} | blue | the next one coming |
| ==before Friday=={blue} | blue | a deadline: the latest it can be done |
| ==every Tuesday=={pink} | pink | something that comes back on its own |
| ==#home=={pink} | pink | a tag: what it is about |
| ==@work=={green} | green | a list: where it happens |
| ==!schedule== | no colour | the priority: do, schedule, delegate or minor |

Whatever is not coloured stays in the title, as written.

**Try it:** type one of these in the bar at the top and watch it take colour. Rina, from the examples, is a dog, and Roger is her brother: their vaccines, their walks and their vet keep you company through the whole guide.

- `Rina's booster on 3 October !do #health`
- `Walk Rina and Roger every day`
- `Hand in the report before Friday @work`

If you only wanted a look, clear it before pressing `Enter`. All the words it understands, in English and in Spanish, are in [natural language](https://www.tisty.app/docs/natural-language/).

### Capture without opening the window

Something comes to mind in the middle of something else: press `Ctrl` + `Shift` + `Space` wherever you are and a small window opens to write it. `Enter` saves it, `Esc` closes it, and you carry on with what you were doing.

**Try it:** without leaving this guide, press `Ctrl` + `Shift` + `Space`, write the first thing you have pending and press `Enter`. That is your first task: with a day in the sentence it waits in **Today** or **Upcoming**; with none, in **All**.

If another program already uses that shortcut, Tisty takes another one and tells you which in **Settings › Tasks and reminders**. And if what came to mind is not a task yet, `Tab` in that same small window makes it an idea, and another `Tab`, a line in today's diary: both are further down, in **Ideas** and **The diary**.

### Today, Upcoming, Repeating and All

Your task list can be seen four ways:

- **Today** — what the day asks for, most urgent first:
  - **overdue**: its deadline passed;
  - **due soon**: the deadline is close;
  - **late**: the day you planned passed, with no deadline;
  - **for today** and **underway**: what is on now.
- **Upcoming** — what is coming.
- **Repeating** — what comes back on its own.
- **All** — everything open, unfiltered.

A fifth, **◆ To confirm**, shows only while something waits: what an agent said is done or should not be done, with both answers on each row. And once a list holds an agent's task, it splits into **Yours to do** and **The agent does it**.

The day's four counts, at the top of the sidebar, open what they count: **Overdue** and **Late** each open a view of their own, shown beside Today while you are on it, and **for today** and **ahead** open Today and Upcoming.

What is overdue sits at the top, in red; what is late, in amber. A task is overdue only once its deadline passes: if you gave it a day and nothing more, it runs late, but it is never overdue. And nobody chases you: Tisty keeps no streaks or points for emptying the list. What you did not get to today is still there tomorrow.

### The Spread and reminders

**Spread**, the calendar icon under the day's counts in the sidebar, is your work calendar: it is where you calmly decide what you do each day. What you wrote with no day waits in the **With no day** tray; drag it to the day it belongs to. If that day already carries two, Tisty tells you and offers the next free one. **Month** shows the same as a grid.

A reminder is a time you choose on the task: it rings as a system notification on each computer that holds your Tisty, even with it closed, with a short sound you can turn off. To have your phone tell you too, **Save to my calendar**, on a task with a date, takes it to Google Calendar, to Outlook or, on a Mac, to Apple Calendar. More in [the Spread and reminders](https://www.tisty.app/docs/spread-and-reminders/).

### Priorities are a map, not a ladder

Two questions, four boxes: whether it is pressing and whether it matters.

![The four quadrants, Do, Schedule, Delegate and Minor, each with its count, and beside the title how many tasks are left to sort](priorities.png)

- **Do** — urgent and important. Today.
- **Schedule** — important, no rush. Give it a date before it turns urgent.
- **Delegate** — pressing, but not yours. Leave it to whoever should carry it.
- **Minor** — neither pressing nor important. Its **I won't do any of them** drops them all at once.

Drag a task into the quadrant it belongs in. What you do not sort waits in the tray beside it, without scolding you.

### Lists and tags

Two ways of sorting that do not compete:

- A **list** says where it happens: ==@home=={green}, ==@work=={green}. A task belongs to one.
- A **tag** says what it is about: ==#health=={pink}, ==#shopping=={pink}. A task carries as many as you like.

A tag also works in a document: write `#health` in the middle of a sentence and the document is filed under that same tag. **Tags**, the tag icon under the day's counts in the sidebar, gathers everything that carries one: what you have to do and what you wrote about it.

### What stays written

A task keeps more than its title. It opens on a page of its own, with sections to fill in (what it is about, how you will know it is done, its steps, what you found out along the way) and in each one a grey hint saying what goes there. Every box you write on that page, `- [ ]`, is one of its steps. Completing it erases none of that: it is archived with its date.

That is why it matters: the list tells you what is left; the Archive, how you solved it last time. Type a word you remember in the search at the top of the sidebar (`Ctrl`/`⌘` + `K`) and the task comes up, even if you closed it two years ago.

:::details Parts: when a step needs more than a line

A step is a line, a hundred characters at most. If it needs more, make it a task of its own, a **part** of this one: hover over the box and click **↗**. The line becomes its card, with its steps and its date, and a click opens it.

A task with parts shows a counter like **▣ 3/7** where its steps would count, and its parts fold beneath it. Beside the page, **Parts** adds a new one, **Part of another…** hangs it under another task and **Let it go** sets it loose again. If you close a task that still has open parts, Tisty asks you to let them go in that same move; if you undo the close, they hang under it again.

:::

Routines, the tasks that repeat, have one page for all their rounds. What you write under **This time** belongs to the round under way: completing it moves it to **Rounds**, under the page, and the section is blank again for the next one. The rest, step by step, is in [tasks](https://www.tisty.app/docs/tasks/).

### Completing, dropping and erasing

- **Complete** marks it done and sends it to the Archive. Its page is kept with it: it can be read but no longer written. Reopen it and it is yours to write again.
- **Close with a summary** asks you for two lines on how it went before completing it.
- **Not doing it** drops it: it is put aside without being done, and it also ends up in the Archive.

What the Archive keeps, and how to find it again, is further down, in **The Archive**.

> **Before erasing for good.** Erasing is only allowed for what is already closed **and** was left as a trace. It disappears from this computer and, at the next sync, from the others; it cannot be undone.

And if you want to know what is missing in everything you keep, **Settings › Health** checks it, and what is spare, **Settings › Storage**, under **Free up space**, both without changing anything.

---

## Ideas

Between what you will do and what you will keep there is something looser. An idea is a thought caught on the fly, before you know whether it is something to do or something to keep: a few words, 140 characters at most, dated, on the **Ideas** sheet. It waits for you to sort it out: it becomes a task, goes into the document on its subject, or is set aside.

### Jot it down the moment it comes

In the quick capture, `Tab` switches from **Task** to **Idea**: type it and `Enter` drops it in **Ideas**, the document pinned at the top of the **Library**, dated and without choosing a folder. In the sidebar it is always called **Ideas** and wears a light bulb, whatever its title says, so you never mistake it for **Brainsty**, just above. **Try it:** open the quick capture, press `Tab` and write the first thing that comes to mind.

### Sort them out when their moment comes

The ideas wait there as sticky notes in colours, the newest first. Drag one onto another to put it in that place, and when its moment comes, **Turn into a task** files it as a task and **File in a document** adds it at the end of the one you pick, with **Today's diary** as the first choice. The Library counts the ones still waiting.

![The Ideas sheet with ideas of the moment as sticky notes in colours, dated and written by hand](brainstorm.png)

Your AI agent can also brainstorm with you and help you sort them out: [your agent's page](tisty:agent) tells you how.

---

## The diary

Some things are neither to do nor to look up later: they simply happened. The visit to the vet, what a meeting decided, how the day went. That goes in the **Diary**, a row of its own at the top of the **Library**.

### Today first

**Diary** always opens on today. On top is the box **What happened today?**: write there and `Ctrl`/`⌘` + `Enter` keeps it at the end of the day. Below it the month runs as a line of days, the newest on top, and under what you wrote each day the tasks you completed that day are folded. A day you wrote nothing on never shows: nobody keeps count.

**Try it:** open **Diary** and say in one line how your day is going. Or without leaving this guide: open the quick capture, press `Tab` twice and write it there.

- **Stick a note**, the button beside the box, turns it into a short sticky note, 140 characters at most: `Enter` keeps it, with the minute it came.
- A click on what you wrote corrects that day, and the × of an entry an agent signed deletes it.
- Inside it is not 365 loose notes: it is a book per year, with a page per month and a section per day, in Markdown like everything else.

### Only yours

The diary is never shared: it has no **Share…**. And your AI agent does not see it until you click **Only you**, on top, and it reads **Open to agents**. Open, the agent reads it and, only when you ask, adds to the end of today under its name; it never changes what you wrote. More in [documents](https://www.tisty.app/docs/documents/).

---

## Documents

### Yours, in Markdown

A document is yours and is kept as Markdown: plain text with a few marks, like `**bold**`, that any program opens. You do not need to learn them: the bar that comes up over selected words and the `/` key offer them to you. And what matters is the file: if you delete Tisty tomorrow, your documents still open in any text editor.

**Try it:** click this very paragraph and type. You write on the same page you read, with no marks in sight.

**To make one**, press **+ New** in the header of the **Library**, in the sidebar; inside an open folder it makes it there. The arrow beside it has **New folder** and the rest. Folders start folded; open them on the arrow.

The first line of the document is its title: there is no name to fill in anywhere else. Its properties show in the panel beside it: the paper it prints on, next to **Sheets**; its tags and the rest, under **Details**.

To write:

- Click wherever you like and type: the page you read is the page you write.
- Select a few words and a small bar offers bold, italic, underline, strikethrough, code, a link or the highlighter; right-click offers the speller's words, cut, copy, paste and paste as plain text, and on a block its own actions. What you copy reaches other apps with its formatting, and Tisty as its own Markdown.
- The `/` key at the start of a line, or the **+** in the margin, inserts anything a document can hold. It comes in four groups, **Text**, **Lists**, **Insert** and **Link**, some rows opening a submenu. Delete and Backspace take a table, diagram, widget, formula, fold, sticky note or card whole. The handle that shows to the left of a block drags it elsewhere, and its menu moves it up or down, duplicates it or deletes it; `Alt` + ↑ ↓ (`Ctrl` + `Alt` on a Mac) moves it too.
- The **⋯** at the top of the document turns it to **Markdown**, the text with all its marks in view; so does `Ctrl`/`⌘` + `E`, and **Rich text** takes you back to the page.
- Drag a file in to attach it: Rina's vaccination card, the insurance PDF.
- Insert **another document**: in a paragraph of its own it shows as a card; inside a sentence, as a link with its title. A click opens the card; the link, while you write, opens with `Ctrl` (`⌘` on a Mac) + click.
- Type `[[` and a few words of a title to link another document, or one of its sections with `#`. Beside each document, **Linked from** tells you who links to it.

**Export**, in the document's panel, shows you its PDF, saves it as a PDF, a web page or a Word file, and copies it as standard Markdown for any other editor. Try it with this guide: it comes out with its diagrams, its tables and its sheets.

And when a matter is over, archive its folder with a right-click: it drops to the **Archived** shelf at the foot of the tree, with everything inside it. There it can be read and exported, but not written; unarchive it and it comes back as it was. Several rows can be selected at once (`Ctrl`/`⌘` + click, `Shift` + click or `Shift` + ↑ ↓) and deleted together, and a delete can be undone for a few seconds. Deleting a folder asks where what it holds goes: up to the folder above it, to Unfiled, to another folder, or with it. More in [documents](https://www.tisty.app/docs/documents/).

### In several languages

A manual for the people you work with, in Spanish and English; a contract in two languages. Each language is a document of its own, with its own file, and Tisty shows them as one: one row in the tree, opened in the app's language.

![This guide with its Español / English selector, the paper of its sheets and its outline in the side panel](languages.png)

**To translate one**, open the document's menu and choose **Translate into…**: Tisty makes a copy of its text and its pages, ready for you to translate section by section. If you already have both written, **Join with its other language…** brings them together, and **Take out of its languages** separates them again. Ideas and the Diary are one each: they are not translated or joined with another language.

The switch sits in the title panel and takes you to the same section in the other language. **Try it:** pick Español in this guide and you land right here, in Spanish; come back with English. Moving, archiving or deleting acts on every language at once.

### With pages

A year of minutes, a book in chapters, Rina's life told year by year: that does not fit on one sheet, nor in a folder of loose sheets.

A page is a document like any other, with its own file, that also says which document it belongs to. There is one level and no more: a page has no pages.

**To add one**, type `/` where you want that chapter to start and choose **A new page**, or, under **Page or document**, **A page that already exists** if you already wrote it. It is inserted right there, as a card with its title and its first words. **Try it:** this guide has several pages, and this card is one of them. Open it with a click and see at the top which document it belongs to:

![Rina: this guide's example page](tisty:page)

In the tree, dropping a document onto another also makes it a page of it.

> [!IMPORTANT]
> The order in which you insert them in the text is the order of the pages: in the tree, when exporting and when printing. To move a chapter, open **Pages**, under the sheet, and use the arrows on its row, or `Alt` and an arrow key on the row.

Under the document's sheet, the **Pages** row opens with a click and shows the index, with its pages numbered. Inside a page you see at the top which document it belongs to, arrows to the neighbouring pages and, at the bottom, the step to the next one.

A page can be archived on its own, with a right-click, and stays dimmed in its document; archiving the document archives them all. How a book prints, with its index, is in [pages and PDF](https://www.tisty.app/docs/pages-and-pdf/).

### Sheets, page breaks and PDF

If a document will end up printed or as a PDF, you decide where each sheet starts. A line with only `---` cuts it: what follows goes on the next sheet, and `Ctrl`/`⌘` + `Enter` writes it for you.

Turn on **Sheets** in the document's panel to see it on real sheets (A4, Letter or Folio, portrait or landscape), where a sheet that fills up turns to the next on its own. Exporting to PDF gives those same sheets. On screen the page follows the window's width up to the document's own, chosen under **Text width** in its menu (**Narrow**, **Normal**, **Wide** or **Full**); the paper look is only for Sheets and print. **Try it:** there is one of those rules just below; turn on **Sheets** and see where the next paragraph lands.

---

This paragraph starts on a new sheet, because of the rule above.

### Document designs

A recipe you cook from and the minutes of a meeting do not have to look alike. The colored lines in the panel on the right, under the paper, change how this document looks without touching a word of it; rest the pointer on one, or reach it with `Tab`, to read its name. Each has its light version and its dark one, and notes, code and diagrams keep their own colors.

**Try it:** press a name and watch this very guide change, and the panel on the right with it.

| Design | How it looks |
| --- | --- |
| [Forest](tisty:design/bosque) | Greens, with a line under the title |
| [Coral](tisty:design/coral) | Warm, with a bar under the title |
| [Fjord](tisty:design/fiordo) | Blues and grays |
| [Violet](tisty:design/violeta) | Violets, with a bar under the title |
| [Your own](tisty:design/own/arena/vino/cafe/lora) | You make it: background, headings, text and font |
| [Default](tisty:design/tisty) | The one it always had: press it to go back |

With **Your own**, the last line, the panel shows its colors and its fonts, and the sheet changes with each one you press. Each color brings its light one and its dark one, and all those offered read well together. Sizes do not change.

In print and in the PDF it comes out in the light colors, over white paper.

### Diagrams by hand

A diagram tells at a glance what a paragraph takes a while to explain, like the one in "How does it work?" at the start. You write it as text, in a code block with the language `mermaid`, and Tisty draws it. A click enlarges it; a double-click opens it in the diagram window, where you can also draw mind maps, schemas, freeform diagrams or class diagrams by hand.

![The diagram window with this guide's diagram: the shapes on the left, the drawing in the middle and its text on the right](diagrams.png)

Here are three more. First, a sketch of what to keep up to date for Rina and Roger:

```mermaid
graph TD
  R[Rina and Roger] --> V[Vaccines]
  R --> P[Walks]
  R --> C[Vet]
```

Charts fit too. Rina and Roger's walks this week, by time of day:

```mermaid
pie title Walks this week
  "Morning" : 7
  "Afternoon" : 5
  "Night" : 2
```

And a sequence diagram, which shows who talks to whom and in what order; here, what happens when you save a task:

```mermaid
sequenceDiagram
  You->>Tisty: I write a task
  Tisty->>Disk: I note it in the log
  Disk-->>Tisty: saved
```

### What fits inside a document

This section is a showcase: every form a document can take, with a live example you can touch. If you only want to write, skip it; everything is inserted with `/` when you need it. It is ordinary Markdown, so GitHub reads it the same as Tisty, and `F1` opens the [Tisty Markdown guide](https://markdown.tisty.app) on the form you are writing.

Or see it all together, one of each, on its own page, where Roger shows up too:

![One of each: this guide's sample page](tisty:sample)

#### The usual

**Bold**, *italic*, ~~struck through~~, ++underlined++, `loose code` and a [link to a website](https://github.com/rgdevment/Tisty). Bulleted lists, numbered ones, and quotes:

> What is not written down did not happen.

1. This first
2. Then the other thing
3. And that one at the end

#### Footnotes

A word can carry a note without breaking the sentence: Rina had her booster in March[^march], and the vet wants her back in a year. A click on the call takes you to the note.

[^march]: The annual vaccine and the rabies shot on the same visit, with the blood test. A note like this one is called with `[^label]` and written once, on a line of its own.

#### Callouts

Five kinds (note, tip, important, warning and caution), each with its own colour. Underneath it is a quote that starts with its name in brackets, the way GitHub writes them.

> [!NOTE]
> For what is worth knowing, with no urgency at all.

And nearly anything fits inside a callout, not only text:

> [!TIP]
> Rina's food:
>
> - Weigh the portion
> - Write it in her table
>
> ```text
> 250 g in the morning, 200 g in the evening
> ```
>
> ---
>
> All of this reaches the PDF just the same.

#### Tables

A table is written right on the page: click a cell and type. The `⋯` menu of a row or a column moves, duplicates or removes it, and gives a column a type: a date with its calendar, money, options with their colours, stars or a switch, with its total at the foot. Sort and filter from a column's title without touching the file: **try it** with "Vaccine", just below.

| Vaccine | Given | Due again |
| :--- | :---: | ---: |
| Annual | March | 12 months |
| Rabies | March | 12 months |
| Worming | August | 3 months |

Drag the edge of a heading to make its column wider: other Markdown readers see a plain table, and Tisty keeps the width you gave it.

#### Formulas

A block whose language is `math` sets the formula.

```math
dose = \frac{weight \times 0.5}{2}
```

```math
\sum_{i=1}^{n} i = \frac{n(n+1)}{2}
```

A formula also fits inside a sentence, between dollar signs: Rina weighs 12 kilos, so her dose is $\frac{12 \times 0.5}{2} = 3$ millilitres. A dollar followed by a digit is a price, so `$5` stays five dollars. To change a formula, click the one inside a sentence, or use **Show code** on the one in a block of its own. All of it is drawn offline.

#### Widgets

A block whose language is `widget` is drawn as a fixed view, made only of HTML and CSS: it runs nothing, so it looks the same wherever the document is read. It takes Tisty's colours and comes with ready classes such as `grid`, `stat`, `card` or `badge`. The code does not show on the page: **Show code**, on the widget's bar, opens it in a window of its own, with the code on one side and what it draws on the other.

```widget title="Rina and Roger this month"
<div class="grid">
  <div class="stat"><small>Walks</small><b>42</b><em class="up">+6 vs August</em></div>
  <div class="stat"><small>Kilometres</small><b>61</b></div>
  <div class="stat"><small>Next vaccine</small><b>12 Nov</b><span class="badge warn">due</span></div>
</div>
```

#### Files, sound and video

An attached file is drawn as what it is: a picture as itself, which a click opens large; a sound or a video with its player; and anything else as a card with its type and size. Every card has a **⋯** to save a copy, turn it into a plain link or take it off the page. A video still in your cloud downloads only when you press play, and an attached `.html` page is never run.

#### A link in a paragraph of its own

A link that takes a whole paragraph is drawn as a card; the same link inside a sentence stays a link. If you want the site's title and picture, ask for them with **Bring the preview**.

[Tisty on GitHub](https://github.com/rgdevment/Tisty)

#### Code, with a name and a colour

A code block is coloured by its language, which you choose on the label in its corner. You can give it a name too: in the Markdown view, write `title="whatever"` after the language. The name shows in the block's header, and the colour reaches the PDF too.

```python title="dose.py"
weight = 12
print(weight * 0.5 / 2)
```

```json title="rina.json"
{ "name": "Rina", "weight": 12 }
```

There is more to say about code, and it fits on a page of its own:

![When what you write down is code: this guide's code page](tisty:code)

### Going back to what it said before

Each document keeps, on this computer, what it said before, for the day a change takes away something you still need. Say you ask your agent to tidy «Rina's walks» and it leaves out the times:

1. In the panel beside the document, the **History** row has **See the history**.
2. Its versions sit on the left, newest first, with the time, who wrote each (**you**, **an agent** or its program's name, like **Claude Code**) and its size. Click the one from before your agent's change and read it on the right. **What changed**, above it, shows in red what your agent took out and in green what it put in; **Compare**, on another row, compares two versions with each other.
3. **Go back to this version** brings it back. What it said is kept, and **Put back what it said before**, on the document's bar, undoes the go-back.

Tisty does not keep a version at every key. What was there is kept as a version when someone writes after 30 minutes without changes, or when the one writing changes: you after an agent, an agent after you, or two different agents. That way, what your agent left and what you wrote never mix in a single version.

- **A task's page** has the same under **Versions of this page**, and the words come back without removing any step.
- **Each page of a book and your Ideas sheet** carry a history of their own.
- **An Agents document** opens it with **History**, at the foot of its card. The same list holds the file's copies, which are something else: what your agent's file held before Tisty wrote in it. **Empty the history** does not remove them. [Agents: your agents' rules](tisty:agents) tells it.
- **An archived document** shows its history but does not offer to go back: unarchive it first.
- **A greyed row** is a version another of your computers keeps, «Not on this computer; … keeps it». It is read there.
- **Your agent** can also list the versions, read one and go back to it, and never empty the history or see your diary's. [Your agent's page](tisty:agent) tells it.

The history belongs to this computer: it is not synced and does not leave when you share or export, and a new computer starts without it, unless you restore a full backup there, which does carry it. It is kept 30 days, or 1, 5 or 15 if you choose so in Settings › Documents and signature › **Keep earlier versions for**, and the last version always stays. So that a text you deleted on purpose is not kept, **Empty the history**, at the foot of the list, deletes it from this computer, with no way back; your other computers and the backups you already made keep theirs, so empty it there too. Deleting a document deletes its history. More in [earlier versions](https://www.tisty.app/docs/documents/#earlier-versions), in the help.

### Its link

Every document has a link to reach it from outside: a chat, your browser, a task or your agent. **Copy link** is under **Export**, in the panel beside the document; in its menu in the tree; and under **More**, in the window of its own. The one for «Rina's walks» looks like this: `tisty://doc/personal/rinas-walks?id=k7tq2mzw-0012`.

- Followed, it opens the document read only in a window of its own, even with Tisty closed or the document archived.
- It still gets there after you rename it or move it to another folder: what counts is the `id` at the end.
- Inside a task or another document, write it as a link, `[Walks](the link)`, and open it with `Ctrl` (`⌘` on a Mac) + click.
- Paste it to your agent and it reads or changes that very document without searching for it.
- In [Brainsty](tisty:brainsty), the card of each document, page or task brings its **Link** with **Copy link**.

It opens only on your computers, where your store is; to give it to someone else, share it. More in [a document's link](https://www.tisty.app/docs/documents/#a-documents-link), in the help.

### What comes from elsewhere

Already have notes somewhere else? No need to copy them by hand. What arrives from elsewhere comes in converted into Tisty Markdown, and the file it came from is not touched:

- **Import a document**, in the tree, takes Markdown, text, a web page or a Word file.
- Pasting keeps the headings, lists, tables, links and colours of what you copied from a web page, an email, Word, a code editor or a terminal; and what you copy from Tisty reaches those apps with its formatting.
- An Obsidian note comes in with its callouts converted and its `[[links]]` pointing at the documents here with those titles.
- **Export for Tisty…** carries whole folders, with their pages, to another Tisty in a `.tistyx` file, and opening it brings them in as they were.
- An `.ics` calendar comes in too: drag it onto the window and choose which events become tasks.

A Markdown file can also be read without bringing it in: choose Tisty under **Open with** and it opens in a lightweight viewer that does not touch the file.

What you write in Tisty is kept exactly as you wrote it: properties, footnotes, links and comments stay in the file, word for word. What changes on each crossing is in [convert to and from Markdown](https://www.tisty.app/docs/convert-to-and-from-markdown/).

---

## Your data

What you write is yours, and this is how to look after it: take it to another computer, encrypt it and share it only with whoever you choose.

### Your copies in the cloud and syncing

Tisty always works on this computer. To have the same on another one, tell it where to leave the copies, in **Settings › Sync**:

- **Straight to a cloud**: your Google Drive, your OneDrive or your own WebDAV server (Nextcloud, ownCloud, Synology and others), with nothing else installed.
- **A folder**: Google Drive, OneDrive, iCloud or Dropbox if they are installed, or any folder both computers can see. There, whoever uploads and downloads is your provider's program, not Tisty.

The other computer needs one of these:

- macOS 13.3 (Ventura) or newer, on Apple Silicon or Intel;
- Windows 10 version 1809 or newer, or Windows 11, on x64.

There is no Linux version. The rest is in [installation](https://www.tisty.app/docs/installation/).

> There is no server in between. Syncing gives you another copy, not time travel: if you delete a task, the deletion travels too.

When two computers wrote the same part of a document, Tisty does not choose: it shows you both versions and you keep **This one**, **The other** or **Both**.

A shared folder is not a backup. In **Settings › Copies**, **Create backup…** saves a full backup whenever you want. Uninstalling Tisty leaves your tasks and documents where they are; where they live and how to delete them for good is in [sync and backup](https://www.tisty.app/docs/sync-and-backup/).

### Encryption and computers that sign

A copy straight to a cloud can be encrypted in **Settings › Security** with a 24-word phrase, and then not even your provider can read it. Keep it on paper or on the PDF sheet Tisty offers you. A copy in a folder is not encrypted.

So that nobody slips a stranger's computer into your sync, every computer signs what it writes, and a new one waits until you confirm it is yours:

1. A notice appears in the sidebar with that computer's name.
2. **Confirm…** shows you its twenty-digit code.
3. On the new computer, in **Settings › Security**, under **Your computers**, **Show large** shows its own.
4. If the two codes match, **Yes, it is the same** lets it through; if not, **It doesn't match** keeps it out.

### Sharing a document

The panel beside a document has a **Shared** row with **Share…**. Sharing goes through Folio, a service separate from Tisty: it creates an end-to-end encrypted link, to read or to edit, and you choose how long it lasts. Whoever opens it needs no account. If Folio is not available yet, Tisty tells you and nothing of your document leaves this computer.

The first time, Share asks you to create your identity: the key you sign what you share with, backed by a 24-word phrase; if you already encrypted your copy, it is the same one. Nobody from Tisty or Folio will ever ask you for it. More in [documents](https://www.tisty.app/docs/documents/) and in [privacy](https://www.tisty.app/docs/privacy/).

---

## The Archive

A finished task does not end: it is archived. It stops being something to do and becomes the record of how you solved something, with its page, its steps, its files and its parts, as they were left. It can be read but no longer written, and it comes back if you reopen it.

![The Archive: its search box, the closed tasks month by month, its figures with the closed ones, the stories, the routines' turns and the longest run, the layers Stories, Routines, Trace and Hidden, and the stories grouped by month](archive.png)

The box icon, beside the views in the sidebar, opens it, and it reads in three layers:

- **Stories** — the tasks that left something written, with their whole path.
- **Routines** — the ones that repeat, with their rounds, their run and the hour you usually do them at.
- **Trace** — what closed leaving next to nothing, apart and compact, because it happened all the same.

You decide which layer each one reads in: in the detail of a closed task, **Move to the trace** or **Move to the stories**.

**Search is the way in.** Type a word you remember in the search box at the top of the sidebar (`Ctrl`/`⌘` + `K`) and it comes up, even if you closed it two years ago; if the word is on a task's page, the task comes up. **Try it** once you close your first tasks: look for something you wrote in one of them.

Your AI agent searches here too before starting on something you already solved. Each layer, and how to erase for good, is in [the archive](https://www.tisty.app/docs/archive/).

---

## When you want more

None of this is needed to get started. It is here for when you need it.

### Shortcuts

| Shortcut | What it does |
| --- | --- |
| `Ctrl` + `Shift` + `Space` | Capture a task without opening the window |
| `Tab` (in the quick capture) | Switch between a task, an idea for Ideas and today's diary |
| `Ctrl`/`⌘` + `Enter` | Complete the task you are on; in a document, a page break |
| `/` | Insert something inside a document; `Ctrl`/`⌘` + `/` opens that menu anywhere |
| `Shift` + `Enter` | Break the line without starting a paragraph |
| `Alt` + ↑ ↓ (`Ctrl` + `Alt` on a Mac) | Move the block or the item the caret is in |
| `Esc` · `Shift` + ↑ ↓ (writing a document) | Choose the whole block · add the ones beside it, to move, copy or delete them together |
| `Ctrl`/`⌘` + `Z` | Undo what you typed in a row, only in the document in front of you |
| `Ctrl`/`⌘` + `E` | Switch the document between Rich text and Markdown |
| `F1` | Open the Tisty Markdown guide on what you are writing |
| `Ctrl`/`⌘` + `K` | Go to the search at the top of the sidebar; while writing a document, put a link |
| `[[` | Link another document by its title; with `#`, one of its sections |
| `Tab` · `Shift` + `Tab` | Walk the cells of a table; in a list, put an item in or take it out |
| `Ctrl`/`⌘` + `X` · `V` | Move a document between folders |
| `Esc` | Close whatever is open |

The rest is in [keyboard shortcuts](https://www.tisty.app/docs/keyboard-shortcuts/).

## If it was any use

Everything Tisty does is explained in [the Tisty docs](https://www.tisty.app/docs/), with [frequently asked questions](https://www.tisty.app/docs/faq/), and every form a document can hold, in [the Markdown guide](https://markdown.tisty.app).

Questions, ideas and bugs go to [Issues](https://github.com/rgdevment/Tisty/issues/new/choose).

This guide is written and signed by rgdevment, who makes Tisty. [rgdevment's GitHub profile](https://github.com/rgdevment) holds two more tools, with the same idea: free, open, no ads, no telemetry, all on your computer.

- [**CoPanda**](https://copanda.app) — a clipboard manager for Windows and macOS.
- [**TaBear**](https://www.tabear.app/) — a browser picker for Windows and macOS: it asks which one should open a link instead of assuming. If it is installed, the links you open from Tisty go through it.
