# Brainsty: everything joined

This sheet is a page of the guide.
It's about Brainsty, Tisty's brain.
It shows you how to join a document to another one, and to its tasks, while you write.
It also shows you how to see everything you keep as one network.
You can try almost all of it right here, on this guide.

What you keep was already joined.
A document cites another. A task was born in some meeting minutes. A book has pages.
Brainsty makes those ties visible and lets you walk them.
It hands them to your agent too.

## Linking a document to another

1. Type `[[` where you want the link.
2. Go on with a few words of the title.
3. Tisty offers up to eight documents that match. It ignores accents and capitals, and puts first the ones that start that way.
4. Pick one with `Enter`.

You get a link with the document's title.
It points at the document, not at its name: if you rename it, the link still gets there.

**Try it:** at the end of this paragraph type `[[rina` and pick **Rina**, this guide's sample page. You get a link like this one: [Rina](tisty:page).

**To land on a section**
Follow the title with `#`.
For example, `[[what is#tasks` offers the sections of this guide's cover that hold that word.
That link opens the guide right at **Tasks**.
If that section stops existing, the link opens the document at the top.

**To peek at a link**
Rest the pointer on a link to another document and its preview appears: its first lines, or the section it points at.
To open it while you write, use `Ctrl` + click (`⌘` + click on a Mac).
A plain click only puts the caret there.

## Who links to it

The panel beside a document has, under **Info**, a **Linked from** row.
It lists every document and every task that cites or mentions it, with the section where it does.
A click takes you there.

**Try it:** open Rina's page with the link above.
In the panel beside it, open **Linked from**: this sheet is there, and so is the guide's cover.
Tisty builds that list in the background, so a link you just wrote shows up a few seconds later.

## Citing a task

What you know about a subject lives in its document.
The work you did on it lives in its tasks.
Cite the task in the document, and you'll find it where you go looking for it.

1. Type `/` to open the menu.
2. Under **Task**, pick **A task**.
3. Search: it looks among the open tasks and the archived ones.
4. Pick one. Its card stays alone in its own paragraph.

![The cards of «Renew the car insurance» and «Change the car tyres» in the «Car» document, each with its list, Finance, and «1 of 3 steps»; the second one also with its date](card.png)

The card reads the task again every time it's drawn.
It shows its list and its dates.
It shows how many steps are done.
It shows how many wait for you to confirm, when an agent says it did them («1 of 3 steps · 1 to confirm»).
If the task closed, it shows the day.

- A click on the card opens the task.
- Its circle marks it done.
- Its count unfolds the steps, so you can tick them right there.

A closed task can still be read, but it no longer changes from the document.

**Try it:** on an empty line of this sheet type `/`, pick **A task** under **Task** and write a word of one of your tasks.
If you have none yet, the quick capture is one `Ctrl` + `Shift` + `Space` away.

## Creating a task without leaving the document

In some meeting minutes or a plan, a «we need to…» comes up.

1. Type `/` to open the menu.
2. Under **Task**, pick **A new task**. The quick capture's field opens right there.
3. Write the task the way you'd say it.
4. Press `Enter`.

Tisty creates it with its date, its list, its tags and its priority.
Its card stays in that place.

**Try it:** on an empty line, below here, type `/task`, `Enter`, and then `Walk Rina and Roger on Saturday #rina`.
Open the task with a click on its card.
Beside its page, **Born in** names this sheet, and a click brings you back.
`Esc` in the field lets it go without creating anything.

On a task's page, **A new task** creates a part of that task, in its same list.

## The network

Click **Brainsty**, in the sidebar under the task views.
It opens everything you keep as one network.
It opens in the content panel, like any other view, with the sidebar in sight and **Brainsty** marked in it.
You see the whole network at first.
The document or the task you were on stays as the starting point for the arrows.

![Tisty's window with the sidebar on the left, Brainsty marked in it and the Diary open below; in the content panel, the network zoomed out: at the top the count, «1,931 nodes · 2,811 connections», each document and each task in the colour of its folder or its list, documents as squares and tasks as circles, the network turned a little like a globe, and at the bottom left the Legend, folded](network.png)

- **It costs something only while you look at it.** When you move to another view, everything the network ran stops: the drawing, the settling of the dots and its work in the background.
- **It is read again each time you come in**, so what you wrote meanwhile is already there.
  It starts clean: without the dot you had picked or the filters from last time.
  What each computer does remember is how you left the legend, **Travellers**, **Turning** and **Show AGENTS**.
  If something new arrives while you look at it, like a step your agent ticks or a sync round, the network stays as it was: the same view, the same layout, and your **Travellers** and **Turning** as you left them.
- **Legend**, at the bottom left, says what everything you see means. It comes folded, and a click opens it. Each computer remembers whether you left it open.

**The network is alive.**
It turns by itself like a globe, once a minute.
What's at the back looks smaller and fainter.
**Travellers** walk its lines: dots of light with a short trail.
They flash as they cross a tag or a node with many ties.
They prefer what someone wrote.
When they choose where to go next, a citation, a mention or a part weighs twice as much as a line to a file, and ten times as much as a tag.
How many there are, and how often they go from one node to the next, depends on how many nodes your network has.
That count includes the nodes a filter hides:

| Nodes | Travellers | One node every |
| --- | --- | --- |
| under 60 | 4 | 3 seconds |
| 60 to 99 | 8 | 4 seconds |
| 100 to 149 | 10 | 5 seconds |
| 150 to 349 | 12 | 6 seconds |
| 350 or more | 14 | 7 seconds |

**Up close, the globe holds still.**
As soon as you bring the view closer, with the wheel, a search or the arrows, it stops turning.
It doesn't turn again until you see the whole network once more.
The travellers keep walking.
It also rests while the pointer is on the network, and while you have a node picked.
Over the empty space around it, it keeps turning.
**A double click on an empty spot** takes you back to the whole network, and the globe turns again.
To turn it yourself, drag with the right button or with `Shift`.
A plain drag still moves the view.

**To stop the movement**
At the top, inside the open **Legend**, there are two switches: **Travellers** and **Turning**.
Each has a dot that lights up.
They come on, even if your system asks for reduced motion.
With no turning, the network lies flat.
With both off, it stays still.
Each computer remembers how you left them.

**The rest of the legend**
The **Legend** also has four parts:

- **What it is** shows the shape of each kind there is in your network.
- **Colour: its folder or list** shows the coloured folders and lists, the fullest first.
  Past six, **N more** shows the rest.
  What has no colour takes its kind's tone.
  If you turned **Show AGENTS** on in the filters, **AGENTS** shows right there, apart from your colours.
  With the pointer on it, it tells you they are your agents' files that Tisty keeps in step.
- **State** shows how these look: what is still under way, a done task and an archived document.
- **Lines, up close** shows each kind of line in your network, and **Alike** too when Tisty thinks something is alike.

This table says the same:

| In the network | It is |
| --- | --- |
| Square | a document or a page, in its folder's colour |
| Small square, faint coral | a document in **Agents**, only with **Show AGENTS**: your agents' files, which do not crowd yours |
| Circle | a task, in its list's colour: bright while under way, faint once done |
| Purple dot, faint | a tag |
| Grey dot | a picture or a file |
| Solid, strong line | a citation, a card |
| Dashed line | a mention, a link in a sentence |
| Solid line | **Part of**: a page and its book, a part and its task, the document a task was born in |
| Thin, faint line | a tag, or what uses a file |
| Amber curve | an alike pair: two things Tisty thinks are alike because they share uncommon words, one with a typo or a translation, and that nobody tied |

Folders and lists are not dots in the network.
They give their things their colour and tint their zone.
They have their place in the legend.
The card of each document or task says which one it is in.

**Agents** comes hidden.
Its files are not drawn and don't show in the search or the legend.
The travellers don't go through them.
That changes when you turn **Show AGENTS** on in the filters.
That button shows only if you have files there.
Each computer remembers how you left it, and **Show everything** doesn't touch it.
What that folder is, [Agents: your agents' rules](tisty:agents) tells.

**What you wrote leads.**
As it settles, the network draws together what cites, mentions or is part of the same thing.
A line to a file pulls half as much, and a shared tag, barely.
Alike pairs move nobody.
That's why tags look faint: they say what something is about, not what you wrote.
If you cite the task «Rina's yearly vaccine» on Rina's sheet, the two sit together.
They do even though the task lives in the **Home** list and the sheet in the **Pets** folder.

The network changes with the distance.

**From afar**
That's how it opens, or what you see with the wheel backwards.
Its dots make a brain seen from the side, with no titles.
Each kind has the shape in the table.

**At middle distance**
The most connected nodes carry a title.
With **Turning** off, the coloured zones show.

**Up close**
Every title shows, each kind of line, the tags and each picture's thumbnail.
Each node becomes its icon, in its folder or list colour:

- a sheet for a document
- a few lines of text for a page
- a box for a task, and a tick once it's done
- a `#` for a tag
- a clip for a file

With **Turning** on, as it comes, the zones stay hidden, even while the globe rests, and fewer titles show.

![«Rina's record» picked up close in Brainsty, in the content panel beside the sidebar: around it, each node drawn as its icon in its folder or list colour (a document's sheet, a task's box, a file's clip) and Rina's photo as a thumbnail; at the bottom left, the Legend open; on the right, its card: «Document · Health · 7 connections», the rows Last written, Created and Size with its words, the rina tag, Connections with 6 mentions and 1 tag, Pointing here with «Go to the vet for Rina's vaccine» and «Saturday walks», the Link with Copy link and the Open button](network-near.png)

- **A click** on a dot lights it up with its neighbours and opens its card, on the right.
  The card doesn't show the document's text.
  It shows its facts, so you know what it is before you open it.
- **Open**, `Enter` or a double click opens the document, the task or the tag in this same window, in the network's place.
  To come back to the network, click **Brainsty** again.
  A picture or a file opens with your system's program, and **Show in folder** takes you to it.
- **Search the network**, at the top, or `/`: type part of a title, and `Enter` centres the network on it.
- **Filters**, the funnel beside the search box. You choose:
  - which kinds to show
  - **Alike**, for the amber curves
  - **Show AGENTS**, if you have files of your agents
  - the state (**Under way**, **Done** and **Archived**, which holds for tasks, documents and pages)
  - a tag
  - **Touched**, to see only what changed in the last days
- **With the keyboard**:
  `Tab` goes round the search box, the filters and the network.
  The arrows walk from a dot to its neighbour; the first one sets out from the document or the task you were on.
  `Enter` opens.
  `Esc` lets go in layers: first the search, then the dot, and the last one takes you back to where you were.
  An `Esc` you type in a field of the sidebar stays in that field.
  `Ctrl`/`⌘` + `Shift` + `M` shows, beside the legend, what drawing each frame costs.

The card changes with what you pick:

| You pick | The card shows |
| --- | --- |
| A document or a page | **Page of**, if it is a page of a book; **Last written**, **Created**, **Size** with its words and **Language** |
| A task | **State**, like «Under way · Due soon»; **Day**, **Deadline**, **Part of**, **Parts**, **Steps**, like «1 of 3 done», or «1 of 3 done · 1 to confirm» when an agent says it did one of yours, and **Source** |
| A tag | what it is and how many connections it has |
| A picture or a file | its thumbnail, or the icon of its type; **Type**, **Size** and **Modified**; **Used in**, with each document or task that uses it, a click away, and the buttons **Open** and **Show in folder** |

Below that comes:

- its **Tags**;
- its **Connections** by kind, like «2 cites 3 mentions»;
- **Pointing here**, with what cites or mentions what you picked; a click on one picks it in the network;
- its **Alike**, each with its why;
- on a document, a page or a task, its **Link**, with **Copy link** and a **?** that says what it's for.

That link is for pasting into a document, to get there with a click.
Or for handing to your agent, so it reads that very thing, always inside Tisty.
A document's link is the same one you copy from its panel with **Copy link**, to paste in a chat or hand to your agent.
[This guide's cover](tisty:guide) tells it, under **Its link**:

```text
tisty://doc/pets/rina?id=…
```

**Try it:**

1. Open **Brainsty** now. The network opens whole, turning slowly, with its travellers walking.
2. Rest the pointer on it. The globe stops.
3. Search `brainsty`, `Enter`. The network comes close to this sheet and picks it, with its neighbours around it, each with its icon. Its card opens.
4. Under **Pointing here** is the guide's cover, which cites it with its card. While you look at it up close, the globe doesn't move.
5. Close the card with its cross and double-click an empty spot. You're back at the whole network, and the globe keeps turning.
6. Open the **Legend** and turn **Turning** off. The network lies flat.
7. Search `one of`, `Enter`, and **Open**. **One of each** opens in the network's place.
8. Come back with another click on **Brainsty**.
9. This time, leave with `Esc`. The last one takes you back to **One of each**, where you were.

## What your agent reads

Your agent reads the same network, but as an index.

- With `workspace_search`, it finds tasks and documents by their words, the Archive beside the rest.
  It sees a project grouped as blocked, under way, waiting for you and not started.
- With `workspace_read` (`view: "card"`), it brings a document's or task's card without reading it whole.
  The card has its sections, who cites it, and its decisions in force first.

On the card, what Tisty thinks is alike comes apart, under `guessed`.
It comes with the shared words or the pair of words that ties them, like `pagar≈pay`.
It also says how Tisty tied them: by words, by a letter of difference or by translation.
That way it's never mistaken for what someone wrote.

A task you hid never reaches it.
One you dropped reaches it only as your decision not to do it, with its title, the day and the reason noted.
If you linked either in a document, there it reads only «a task out of sight».
When it rewrites that document, your link comes back intact.

When it names a task or a document by its exact title between quotes, Tisty links it when saving, as when you do.
[Your agent's page](tisty:agent) tells it step by step.

## Good to know

- **Everything stays on this computer.** The network is worked out here and rebuilds itself.
  It isn't synced, and it doesn't leave with what you share or export.
  Each computer draws it again from your documents and tasks.
- **What you put away does not show.** A hidden or dropped task, the pages hung under it, and your Diary with its pages are not dots in the network.
  Nothing points at them: not a line, an alike pair, a traveller or **Pointing here**.
  They don't reach your agent either, except a dropped task, which it sees only as your decision not to do it.
  **Archived** still shows the documents you archived.
- **Outside Tisty**, a link to another document and a task's card stay only as their words: in standard Markdown, in Word, in the PDF and in Folio.
- **Up to 12,000 dots.** Past that, the network keeps what you touched last, its neighbours, your documents and the tasks under way.
  It tells you at the top how much was left out.
- **You wrote every straight line; not the amber curve.** Tisty ties as alike what nobody tied, with three clues and in this order:
  - **Shared words:** at least two uncommon ones, like *quote* and *roof*.
  - **A typo:** «La imrpesora nueva no imprime en color» with «Instalar la impresora nueva».
  - **A translation:** a task in Spanish and its twin in English, like «Pagar la cuenta del agua» with «Pay the water bill».

  The curve shows up close, or around the dot you pick.
  The card says why, with what each side wrote: «Tisty thinks they are alike: they share *pagar ≈ pay* and *agua ≈ water*».
  There is no AI in this.
  The translation comes from a fixed list of Spanish–English words, made by linguists, and all of it runs on your computer.
  It reads only the prose you wrote.
  Code, HTML, addresses, paths and file names don't count.
  Neither do a task's progress notes, nor the words that only say how a text is built, like *bold*, *table* or *link*.
  The files in **Agents**, hidden or dropped tasks and your Diary never go through it.
  [The Brainsty network](https://www.tisty.app/docs/brainsty-network/), in the help, tells it.

Every detail, with an example from start to end, is in the help: [linking documents](https://www.tisty.app/docs/linking-documents/), [tasks in documents](https://www.tisty.app/docs/tasks-in-documents/) and [the Brainsty network](https://www.tisty.app/docs/brainsty-network/).
