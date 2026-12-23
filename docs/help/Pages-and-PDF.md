# Pages, page breaks and PDF

## A document with pages

A year of minutes. A book in chapters. A dog's life told year by year.
That does not fit on one sheet. It does not fit in a folder of loose papers with nothing tying them together either.

A **page** is a document like any other, with one difference: it says which document it belongs to.
It is the same `.md` file on disk, with the same way out.
There is one level and no more: a page holds no pages.
Nothing can be hung under a task's page, and a task's page cannot be hung under a document.

### Adding a page

**If the page is new**

1. Type `/` where that chapter should start.
2. Pick **A new page**.

**If the page is already written**

1. Type `/` where that chapter should start.
2. Open **Page or document**.
3. Pick **A page that already exists**.

The page is named right there.
It is drawn as a card with its title, its first words and its place in the book.

**From the tree**

Drop a document on another. It becomes a page of it.

> [!IMPORTANT]
> The order pages are named in is the order they sit in: in the tree, in the export and in print.
> To move a chapter, open **Pages**, under the sheet. Then:
>
> - use the arrows on its row;
> - or press `Alt` and an arrow key on the row itself;
> - or cut and paste its block.

### The index

1. Under the document's sheet, find the **Pages** row.
2. A click opens it and shows the index.
3. At the top you see the pages the text names, numbered.
4. After a rule you see the ones the text does not name.
5. Each of those has **Put it in the text**, to give it its place.

**Inside a page**

- At the top you see which document it belongs to and where it sits.
- You have arrows to its sisters.
- At the foot you have the step to the next one.

**A link is not the same as a card**

A link to a page in the middle of a paragraph points at it without giving it a place.
It is like a footnote: it points at a chapter without being one.
A page only written about that way waits under the rule. It stays there until you put its card in.

### Putting a page away

1. Right-click the page.
2. Choose **Archive**. It is archived on its own, without the rest.

The page does not leave its document. It stays where it lives, dimmed, with the archive icon.
It can be read, but not written.

**If you archive the whole document**

Every page goes with it.
If you bring it back, each one returns as it was. The one you had set apart stays apart.

## Page break

**To see the document on sheets**

1. In the document's panel, in **Design**, find **Paper**.
2. Choose **A4**, **Letter** or **Folio** (8.5 × 13 in). The document is then shown on sheets.
3. If you want them across, turn on **Landscape**. If not, they stay upright.

A sheet that fills up turns on its own. On screen, as on paper.

- A document that already asked for **Tabloid** keeps it.
- A document starts on **No sheets**, and goes back to it when you choose it.
- Back on **No sheets**, the paper stays chosen, and its PDF comes out on it.
- What you pick travels with the file in its [properties](https://markdown.tisty.app/properties).
- In a document that only reads, **No sheets** is not offered. The paper you choose there changes only how you see it and its PDF. The file stays as it was.

**To split the sheet yourself**

1. While you write, press `Ctrl`/`⌘` + `Enter`.
2. A rule on its own line (`---`) appears.

That rule always splits the sheet, sheets or not.
With sheets on, it is marked **Page break**.

How one is written, and what comes in as one from LaTeX, Word or a web page, is in the [Markdown guide](https://markdown.tisty.app/page-breaks).

## Document designs

A recipe you cook from and the minutes of a meeting do not have to look alike.
A design changes how that document looks, without touching a word of it.

1. Open the document's panel.
2. In **Design**, look for **Color**. Each color is a design, with its name beside it.
3. The one with a ring is the one the document wears.
4. Press another to change it.

| Design | How it looks |
| --- | --- |
| **Default** | The one every document is born with |
| **Forest** | Greens, with a line under the title |
| **Coral** | Warm, with a bar under the title |
| **Fjord** | Blues and grays |
| **Violet** | Violets, with a bar under the title |
| **Your own** | Background, headings, text and font, picked by you |

Each has its light colors and its dark ones, and follows the window.
It works with sheets on or off.
It changes the letters, the title, the headings and the head of every table. Diagrams keep their own colors.

**An example**

1. Open **Rina's vaccines**.
2. Press **Forest**.
3. Turn the window dark. The paper goes dark green and the headings light green.
4. Press **Default**, the first one. It is as it was.

**To make yours: Your own**

1. In the panel, press the last one.
2. Pick a background.
3. Pick the color of the headings and the color of the text.
4. Pick one of nine fonts.

For example, **Sand**, **Wine**, **Coffee** and **Lora** for a recipe book.
Each color brings its light one and its dark one. Any of them read well together.
Sizes do not change.
The fonts come with Tisty, so nothing is fetched.

**Good to know**

- **From the text:** a link to `tisty:design/coral`, or to any of the others, puts that design on the document when it is pressed. The starting guide has them to try. `tisty:design/tisty` goes back.
- **Notes, code, diagrams and widgets** keep their own colors on every design.
- **On paper and in the PDF** it wears its light colors over white paper. Even from a dark window.
- **With pages**, a document wears one design, and its pages wear it too: on screen, in print and shared. You pick it in the document. A page has nothing to pick.
- **In several languages**, the design is the same in all of them. Picking one, or joining a language, puts it on the rest. A property of your own called `design` stays as you wrote it.
- **In a window of its own**, the one that only reads, the sheet wears the design too. There is nothing to pick there.
- **In the file** it is one line of its [properties](https://markdown.tisty.app/properties): `design: bosque` or `design: own/arena/vino/cafe/lora`.
  - The first one in the panel, **Default**, leaves none.
  - A name Tisty does not know stays written, and the document looks as **Default**.
  - If a document of yours already had a property of your own with one of those four names, like `design: coral`, it now takes effect. To undo it, press the first one in the panel, or name the property something else.
  - A property of your own with any other value stays as it is, until you pick another design in that document.

## Tisty's own PDF

Tisty makes its own PDF, and shows it to you before you export it.

1. In the document's panel, open **Export**.
2. **Preview the PDF** shows it.
3. **Export to PDF…** saves it.

**What the PDF carries**

- **A4**, **Letter** or **Folio** paper, upright or across.
- Its own margins.
- [The document's date](Documents#the-documents-date) under its title, without the edit time, unless it is shown on sheets.
- Its pictures carried inside. Any other attachment is named where it sits.
- Optionally, **A cover with author, version and dates**: a first page with the title, who wrote it, its version and when it was created and last written. A PDF leaves Tisty for good, so what goes in it is your choice.
- Optionally, **A quiet “Made with Tisty” at the end**: one small grey line that links to the Tisty site.
- The page with everything it draws on screen: code colours, callouts, diagrams, widgets, formulas and icons.
- The type it has when shown on sheets.
