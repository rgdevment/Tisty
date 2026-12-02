# Tasks

A task in Tisty is not a line you cross out. It is a small tree: its page, the steps, the parts, the files and the documents that grew around it while you worked. Finishing it does not prune it — it goes to the [[archive|Archive]] whole.

## A task or a document?

Tisty keeps two kinds of things, and telling them apart is most of using it well.

- **A task is something to do.** It ends, often soon: you complete it and it goes to the archive. But it does not go away. What you wrote on its page, its steps and its notes stay, and months later a search finds it and tells you how you solved it. A task is knowledge with a date.
- **A document is something to keep.** A manual, a recipe, the notes on a client or a machine, a year of minutes: it is read again and again, corrected and added to, and it grows for years. It rarely ends.

That is why a task has a page of its own: a task is also a document, one with an end. Take a **spike** — finding out how something can be done before doing it:

1. It starts as a task, «Find out how to sync with OneDrive». On its page you write what you read, what you tried and what you ruled out, section by section, and you go back and correct it as you learn. You attach what a single description could never hold: the recording of the meeting, a video of the fault, the code analysis, the PDF from the vendor.
2. When the way is clear, the work is split into **parts**: «Sign in», «Upload large files», «Resume a cut upload». Each one is a task with its own steps and notes.
3. The parts are completed one by one, and then the spike itself. It goes to the archive.
4. Nothing is lost. A year later, «how did we solve the OneDrive uploads?» finds it: its page, its parts and every step, as they were left.

```mermaid
flowchart TD
  A[Something comes up] --> B{Will you do it,<br/>or come back to read it?}
  B -->|Do it| T[A task]
  B -->|Read it again| D[A document]
  B -->|Not sure yet| I[An idea in<br/>Ideas]
  I -->|Turn into a task| T
  I -->|File in a document| D
  T --> P[Its page: notes, steps,<br/>files, recordings]
  P --> S{Too big for one go?}
  S -->|Yes| K[Split it into parts]
  K --> C
  S -->|No| C[Complete it]
  C --> R[The archive:<br/>search finds how you solved it]
  P -.->|You learned something<br/>you will need again| D
  D --> G[Read, correct and add to it<br/>for years]
```

Something you will do is a task. Something you will come back to is a document — a recipe is not a task with steps, and a to-do is not a document. When doing a task teaches you something you will need again beyond it — the fix for a fault that returns, how a supplier wants an order — put it in a document as well.

**Before either, there is often an idea.** An idea is a thought caught on the fly, before you know whether it is something to do or something to keep: a few words, 140 at most, dated, on the Ideas sheet. It waits for you to sort it out: it becomes a task, goes into the document on its subject, or is set aside. A note is something else: the dated line in a task's journal.

What a closed task keeps, and how search finds it, is in [[The archive|Archive]].

## Capture: write it the way you would say it

There is no form to fill in. Type the whole sentence in the bar at the top, and Tisty pulls the day, the list and the priority out of it as you go — and shows you what it understood **before** anything is saved, as chips you can correct with one click.

![Tasks for today, in the dark theme: the Add a task bar with its hints, tag, list, priority, dates as you say them, every tuesday and / to pick; Overdue, Due soon and Late, each task with its date, priority, list and tags; and Installer: test the update from the previous version open beside the list](https://raw.githubusercontent.com/rgdevment/Tisty/main/assets/screens/app/en-tasks-today-dark.webp)

| You write | It understands |
| :-- | :-- |
| `tomorrow 10am` | a day and a time |
| `on friday` | the next one coming |
| `every tuesday` | something that comes back |
| `#home` | a tag: what it is about |
| `@work` | a list: where it happens |
| `!schedule` | a quadrant: do, schedule, delegate or minor |

If a part stays plain, it belongs to the title. What Tisty cannot read it leaves alone rather than guess. The full reference is in [[Natural language|Natural-Language]].

Try:

- `Rina's booster 3 october !do #health`
- `Walk Rina every morning`
- `Go through the report on friday @work`

**A file can be noted down too.** Paste or drop a file on the bar, like the photo of a receipt or a quote's PDF.

- It waits under the bar, and `Enter` makes the task with it attached.
- If you typed something, that is the task's title. If not, the title is the file's name, without its extension.
- A calendar file you drop there still brings its events in, as [From a calendar](#from-a-calendar) tells.

## Quick capture from anywhere

Press `Ctrl` + `Shift` + `Space` wherever you are, and a small window opens for one task. `Enter` files it, `Esc` closes it, and you carry on with what you were doing. `Tab` turns it to an **Idea** for [Ideas](Documents#ideas) or to **Diary**, which writes in today's [Diary](Documents#diary). If another program already holds that shortcut, Tisty takes another one and tells you which in **Settings › Tasks and reminders**.

## The views

- **Today** — what the day asks for, most urgent first: **Overdue** (its deadline passed, in red), **Due soon** (three days or less before its deadline), **Late** (the day you planned passed, in amber), **For today**, and **Underway** (started and still before its deadline), folded so a long project does not fill the list every day. Each row says when it runs out — «due in 3 days», «due tomorrow» — or, when it is late, since when.
- **Upcoming** — what is coming.
- **Repeating** — what comes back on its own.
- **All** — everything open, unfiltered. The first icon in the sidebar's row of views, **All tasks**, opens it over every list.
- **Overdue** and **Late** — only what is overdue, or only what is late, each opened from its count among the day's four at the top of the sidebar; while you are on one, it shows beside Today. The other two counts, **for today** and **ahead**, open Today and Upcoming. A count always opens over every list, even when you had narrowed the view to a few. Past 99, a count says **+99**, and the whole number waits on hover.
- **◆ To confirm** — only the tasks an agent said are done or should not be done, waiting on your word. It shows after **All**, with how many, only while one waits, and it counts only the lists you narrowed the view to. Each row says what the agent said, signed as you chose in **Settings › Agents** for rows, and offers both answers right there: **Complete** (or **Not doing it**, when it said it should not be done) closes it, and **Still to do** takes the mark off. Steps an agent says are done are not here: they wait on the task's page.

In each list, tasks an agent filed for itself sit under **The agent does it**, apart from **Yours to do**: there a row has no checkbox, shows the first lines of its proof with the branch or pull request, and you confirm it or keep it open; with two or more ready, **Confirm the N done** confirms them at once.

There is no prize for emptying the list.

The window has three columns at most: what you are looking at, the list, and the task you opened. The list stands where it stands: it does not drift to the middle of whatever room is left, so opening a task moves nothing. Where the window is wide enough, a column tells you the rest of the day — what is coming this week, the four quadrants with their counts, the lists in use — counting your whole store, and every figure is a way in. Narrow the window and that column steps aside: a task always wins the room over it. The day's four counts stay at the top of the sidebar.

## Priorities: the Eisenhower matrix

Two questions, four boxes: whether it is pressing, and whether it matters. It is the method President Dwight D. Eisenhower is credited with, popularised by Stephen Covey in *The 7 Habits of Highly Effective People*: sort what you have by urgent against important, and each quadrant tells you what to do with it.

![Priorities: Do, Schedule, Delegate and Minor, with Urgent and Not urgent across the top and Important and Not important down the side, each box with its count and its tasks, and What is left to classify · 61 beside the title](https://raw.githubusercontent.com/rgdevment/Tisty/main/assets/screens/app/en-priorities-light.webp)

| Quadrant | Meaning | Type |
| :-- | :-- | :-- |
| **Do** | urgent and important — today | `!do` |
| **Schedule** | important, no rush — give it a date before it turns urgent | `!schedule` (or `!decide`, its old name) |
| **Delegate** | pressing, but not yours to carry | `!delegate` |
| **Minor** | neither — its «I won't do any of them» button drops them all when you are sure | `!minor` |

Drag a task into its quadrant, or type it. Each quadrant has a **+** that opens the quick capture with that quadrant already set. Whatever nobody has placed waits in a tray beside them, without nagging, and the tray opens the way you left it.

The quadrants are not a scale, so `!1` means nothing and stays in the title. `!urgent` alone is not a quadrant either — it fits both *do* and *delegate*.

## Lists and tags

Two ways of sorting that do not compete:

- A **list** says where it happens: `@home`, `@work`. A task belongs to one.
- A **tag** says what it is about: `#health`, `#shopping`. A task carries as many as you like.

Right-click a list in the sidebar to change its name, icon or colour, archive it once it is empty, or delete it.

Tags are shared with [[documents|Documents]]: the Tags screen shows the tasks under a tag and the documents beneath them.

## What a task keeps

A task opens beside the list, not on top of it: its dates, list, tags and priority at the top, and below them **its page**, a Markdown document like any other. The page starts with sections to fill in, each with a grey hint that goes away as you write: **Description**, **Done when**, **Steps**, **Notes** and **When it closes**. It is written like any document ([[The Markdown editor|Markdown-Editor]]), and a file you paste or drag onto it is attached. To add, rename or take off sections, press **Sections**: the titles can be written, **Add a section** adds one at the end and the button beside each title takes it off without erasing what is written in it; **Done** goes back to the page. Outside that, titles are not written: the `/` menu offers no headings and a typed `#` stays as text. **Show Markdown**, in the task's column, shows the text with its marks, and **Show rich text** goes back. The trail tells each change. The row at the top also sets a reminder — **⏰ reminder**, choose when, then **Remind me then** — and, on a task with a date or a deadline, has **Save to my calendar**: see [The spread and reminders](Spread-and-Reminders#reminders).

![The page of Installer: test the update from the previous version: its list, date, deadline, priority and tags on top; Description, Done when and Steps with three of seven ticked; and on the right Parts, What it carries and The trail, from Born to each step done](https://raw.githubusercontent.com/rgdevment/Tisty/main/assets/screens/app/en-task-page-light.webp)

Under the page, **History** folds away: what the task had written from before, and what an agent notes on it, its journal. The page does not copy it: above the page, on the right, **↓ Journal · 3 notes** takes you down to it and opens it if you folded it; with no notes, it does not show. An agent gets it the same with `workspace_read`, with how many notes it holds. Opened to the whole page, the task gains a column with its own trail — how long it has been open, how much is done, and every change it has been through.

A **deadline** is different from a plan: `before`, `due`, `by` and `until` open one. See [Natural language](Natural-Language#date-versus-deadline).

## Steps and parts

Every box you write on the page, `- [ ]`, is one of its steps: you tick it right there, and the trail keeps when it was added and when it was ticked. A step is a line; the log keeps its first hundred characters. **Add a step**, under the list, adds another, and a step left empty goes away by itself.

When a step needs more, hover over its open box and press **↗**: it becomes a task of its own, a **part** of this one, and its card stays in its place with the steps it has done and its date. A click on the card opens it, and its circle marks it done. The same card cites a task in any document: see [Citing a task](Documents#citing-a-task). On the page, **A new task**, under **Task** in the `/` menu, makes a part written as in the quick capture, and its card stays where you wrote it.

- A task with parts shows **▣ 3/7** where its steps would count, and its parts fold beneath it. It unfolds them in any view; the ones that view leaves out wait folded under «3 more outside this view» until you ask.
- A task with a date, a deadline and parts shows a thin bar: how much of its time has gone, against how many of its parts are closed. It reads **On track**, **Running slow** or **Won't make it**, and the folded **Underway** band counts the ones falling behind.
- Elsewhere, each part names its whole with **⌂**.
- Beside the page, **Parts** takes a new one on its own line, and **Part of another…** finds the task it belongs to by name. **Let it go** detaches a part.
- The trail of both tells when a part joined and when it was let go.
- Closing a task with parts still open asks you to let them go in the same breath, and undo brings them back.
- Beside the page, **Linked from** tells which documents and which other tasks cite or mention this one. See [[Tasks in documents|Tasks-in-Documents]].
- A task made from a document, or from an idea in Ideas, shows **Born in** beside its page: a click opens that document.

## From a calendar

A calendar file (`.ics` or `.ical`) brings its events and to-dos in as tasks. Drag it onto the window, away from a document — while you drag it, the window tells you where to drop it — or open it with Tisty. **From the calendar** shows each one with when, where, how it repeats and its reminder, and makes the ones you pick into tasks, in the list you pick.

- It keeps each event's time zone, Outlook's included, and simple repeats; a series that began long ago comes in at its next turn.
- If the event brings its own alarm, that is the reminder; otherwise half an hour before a timed event, or the evening before at 18:00 for a whole day.
- What was cancelled, is already done or was brought in before is shown, but never made again.
- For an `.ics` to open in Tisty with a double click, choose it yourself: on Windows, right-click → Open with → Choose another app → Tisty, with «Always use»; on a Mac, Get Info → Open with → Tisty → Change All.

## Routines

A routine has one page for all its rounds, with **What for**, **Every round** and **This time**. The boxes under **Every round** clear on their own when a round is completed, and the date moves on to the next one.

What you write under **This time** belongs to the round under way. Completing it keeps it in **Rounds**, folded under the page, with how many steps you ticked and when it closed, and the section is blank again for the next one.

## Weekly review

Without a look back now and then, what you capture piles up undecided. **Weekly review**, in the sidebar's row of views, gathers on one page what is worth a look once a week, in three stops. Each stop shows ✓ once nothing waits in it:

1. **To decide**: tasks with no list, with **Open** to give them a list or a day, **Complete** and **Not doing it**. And if ideas are left, **Open Ideas**, where they are sorted.
2. **Marked as past**: documents an agent marked, with its reason. **Archive**, **Delete it** or **Remove the mark**.
3. **Not opened in a while**: the same as in the Library, not opened on this computer nor written in 60 days, to **Open** or **Archive**.

- **Remind me every week** files an ordinary task, **Weekly review**, in the list you pick, that repeats every week and rings on the day and hour you say: Friday at 17:00 unless you change it. It rings even with Tisty closed, like any reminder. Tisty knows it by its **#weekly-review** tag, so you can rename it.
- **Finish the review** completes this week's round, and the next one is born with its reminder.
- **With your agent**: on the day it is due, your agent learns of it when it catches up and can offer to walk it with you. It only counts what waits at each stop and helps with what you ask; it never archives, deletes or closes anything on its own.

![Weekly review and its three stops: To decide, 38, with Open Ideas, 38 waiting; Marked as past, with its ✓ and Nothing waits here; and Not opened in a while, 14 documents not opened nor written in 60 days, each with Archive](https://raw.githubusercontent.com/rgdevment/Tisty/main/assets/screens/app/en-weekly-review-light.webp)

## Completing and dropping

- `Ctrl`/`⌘` + `Enter`, on the task's row in the list, completes it. It goes to the [[archive|Archive]] with everything it holds. While you write on its page, those keys put a page break.
- **Close with a summary** asks for two lines on how it went before completing it. They go first under **When it closes**; in a routine, they stay with its round.
- **Not doing it** drops it: it is put aside without being done, and it lands in the archive too.
- Once it closes, its page is put away with it: it reads but takes no more writing, from you or an agent. Reopen it and it comes back.

Tasks an agent claims are done wait under **To confirm** — see [[What an agent may do|MCP-Permissions]].

## With your agent

The same task that keeps your work is the memory of the AI agent you connect through [[MCP|Agents-and-MCP]].

- **What it files is its own to keep true.** It describes the task, plans the steps, ticks each one when it is done, notes what it learns in the journal, and splits a big job into parts.
- **What settles it stays yours.** On a task you wrote, the agent works as in a document — the description, the page, the open steps, the title and the list — but a step it calls done waits for you to tick it, the day stays yours and closing is always yours. While it waits, the row counts it apart: **1/3 ◆1**, with «1 to confirm» when you rest the pointer on it, and so does **What it carries**, on the whole page.
- **Yours or its own, never both.** What only you can do — trying it by hand, publishing, merging — it hands to a task of yours, one per task, which says **waits on «…»** while it works and **your part of «…»** once it is done; it never holds the agent's open.
- **The page tells it when to stop.** *Done when* says when the task is finished, and the unticked steps say what is left, so the next session starts there.
- **The journal stops it repeating itself.** What was tried and ruled out stays dated, and the next session, or another agent, reads it before trying again.
- **One ticket, one task.** Filed with its source — a ticket, a thread — the same work is never filed twice.
- **The archive answers first.** Before proposing anything, the agent searches the closed tasks, and «how did we solve this?» comes back with the line that says it.

More in [A day with your agent](Agents-and-MCP#a-day-with-your-agent).

## Tisto

Tisto is Tisty's beaver, the one with a pencil behind its ear. Once you have typed a few characters in the bar to write a task, it peeks over it and looks at what you write. It never covers anything, and it leaves on its own. To work without it, turn off **Let Tisto peek in** in **Settings › Look and window**.

When you finish a task, or put it aside with **Not doing it**, a notice says it is kept in the archive and offers **Undo**, which reopens it. It shows for whole tasks you close yourself, not for parts or tasks that repeat, only for the last one you finished, and whether Tisto peeks in or not.
