---
name: tisty-plan
description: 'Use when the person asks to be interviewed to define something they cannot pin down yet. Not for «plan this» on work already clear (that is one task), nor to build something already defined (tisty-task). Examples: "grill me on this", "help me define this", «entrevístame», «ayúdame a definir esto», «no logro definirlo».'
---

# Tisty plan

Interviews the person, one question at a time, until nothing open blocks a first stage, and keeps every answer in a plan in Tisty as it comes.
The plan is an index and four pages: what was decided and why, what is still open, what was compared, and the rest.

## Read the conversation first

Before the first question, read the whole conversation, not only its last message: much of the plan is often already said.

- Write everything you leave in Tisty in the person's language, and quote what you rescue as it was said; the section names in the templates are shown in English and Spanish: use the person's.
- Keep the person's own words where they said it well: quoted, or marked with a pen.
- Write nothing they did not say. No date, number, owner or reason is filled in.
- When something this skill needs is missing, ask one question; never guess.
- Leave out the chatter, what was repeated, and what was dropped without teaching anything.
- You are done when the person can tell in one minute, without the chat, what was decided, what is open and what comes next.

What to look for, before and during the interview:

| Look for | Where it goes | It is noise when |
| :-- | :-- | :-- |
| A choice they made, and the reason they gave | A row of Decisions | They were only thinking aloud: ask «is that decided?» |
| What they ruled out, and why | «Qué se descartó» in that row; Options | It was never a real option |
| A doubt, or something they said they do not know | Open questions | A later answer settled it |
| Alternatives they weighed | A table in Options | Only one was ever on the table |
| Numbers, limits, dates, prices | In the row or option they belong to, as given | They are your estimate |
| What they said matters to them | The «Por qué» of the decision it drove | It changed nothing |
| A change of mind | The old row struck, the new one naming it | — |
| Facts about their world (who, when, what exists) | Notes | You could look it up yourself: do, never ask |

## Steps

1. **Search first.** `workspace_search` the subject, the Ideas sheet included; it covers the archive too when `scope` is left out. Read the card of what you find (`workspace_read`, `view: "card"`). A plan that exists is gone on with, never made twice; an idea or a document on it is where you start, and its tag is the project's one tag. A small, clear job needs no interview: say so and file one task.
2. **Set up the plan before the first question.**
   - Its folder: the one `workspace_catch_up` names for the project; with none, ask («Shall I keep it in a new folder X?») and make it with `doc_organize` (`action: "create_folder"`) once they agree.
   - The index: `doc_create`, titled by the project's bare name (template A).
   - Four pages, `doc_create` with `page_of` the index, in this order (templates B to E). Each page's card lands in the index; with `doc_edit` (`mode: "patch"`) put one line under each card saying what the page holds.
   - Write into the pages what the conversation already settled, before asking anything.
3. **Ask one question per message:** the one whose answer unblocks most. Give 2 or 3 real options, each with its cost in a line, yours first and why. Facts you can find in Tisty or in the project, you find; only decisions are asked.
4. **Write the answer down before the next question.**
   - A decision: a row of Decisions (`doc_edit_table`, `action: "add_row"`), and its question ticked with its date.
   - A doubt: a box in Open questions.
   - An option weighed: its row in Options; the chosen one gets `::star::` at the start of its «Opción» cell.
   - Anything else worth keeping: a dated line in Notes (`doc_edit`, `mode: "append"`).
   - A decision that changes an earlier one: in the old row, strike the Decision, Why and Ruled-out cells and add « · cayó el <date>» after the struck decision; leave its date cell as it is. The new row says which it replaces.
   - Keep the index's two opening lines true.
5. **Stop** when the person says so, or when nothing open blocks a first stage. Add to Notes a line naming that first stage. Read the plan back to them in a few lines — decided, open, next — each page named by its title, and ask whether it matches what they meant. «Let's build it» turns it into a document and tasks (`tisty-task`).

## What it leaves

Titles and headings go in the person's language; the forms below are the Spanish ones. X is the project's name, so no two plans share a title.

### A. The index, titled X

```markdown
---
tags: [<the project's one tag>]
---
# <X>

<What it is, in one line.>
**<Where it stands: what is decided and what is open, in one line.>**

> [!NOTE]
> <This is a plan in the making, kept in pages on purpose.>

<When it came from an «Idea: X» document:> Nació de la idea [Idea: <X>](tisty:doc/<id>).
<When it came from notes on the Ideas sheet:> Nació de una idea de la hoja [Ideas](tisty:doc/<the sheet's id>).

![Decisiones · <X>](tisty:doc/<id>)

<One line: what the page holds.>

![Preguntas abiertas · <X>](tisty:doc/<id>)

<One line.>

![Opciones · <X>](tisty:doc/<id>)

<One line.>

![Notas · <X>](tisty:doc/<id>)

<One line.>
```

The cards are the index: write no list of contents by hand.

### B. «Decisiones · X» (Decisions)

```markdown
# Decisiones · <X>

<One line saying what it holds.>

| Fecha {date} | Decisión | Por qué | Qué se descartó |
| :-- | :-- | :-- | :-- |
| <YYYY-MM-DD> | <The decision, in a few words> | <Their reason> | <What lost, and why> |
| <YYYY-MM-DD> | ~~<A replaced decision>~~ · cayó el <YYYY-MM-DD> | ~~<…>~~ | ~~<…>~~ |
| <YYYY-MM-DD> | <The new one>. Reemplaza la del <YYYY-MM-DD> sobre <…> | <…> | <…> |
```

Newest row last. English heads: Date, Decision, Why, Ruled out.

### C. «Preguntas abiertas · X» (Open questions)

```markdown
# Preguntas abiertas · <X>

- [ ] <The one that blocks most, first>
- [x] <A question decided>? <Its answer>. <YYYY-MM-DD>
```

A decided one is ticked and ends with its date; it is never taken out.

### D. «Opciones · X» (Options)

```markdown
# Opciones · <X>

## <One heading per matter>

| Opción | A favor | En contra | Costo |
| :-- | :-- | :-- | :-- |
| ::star:: <The chosen one> | <…> | <…> | <…> |
| <Another> | <…> | <…> | <…> |

:::details <What is long about an option>

<…>

:::
```

English heads: Option, For, Against, Cost.

### E. «Notas · X» (Notes)

````markdown
# Notas · <X>

- **<YYYY-MM-DD>** · <A fact, a constraint, something said worth keeping.>

```mermaid
flowchart TD
  A[<a flow that came up>] --> B[<…>]
```
````

Dated lines, newest last. What a line names is linked: `[its words](tisty:doc/<id>)`, `[its words](tisty:task/<id>)`, or `[[Its title]]` for one not yet written.

## A short example

You: «¿Dónde viven los datos? 1. En el mini PC de la casa (la mía): sin cuota y los datos no salen; cuesta dejarlo encendido. 2. En la nube: se ve desde cualquier parte; cuesta 5 USD al mes y los datos quedan afuera.»

The person: «La 1. No quiero que los datos salgan de la casa.»

Before the next question you add this row, tick the question, and star the option:

```markdown
| 2026-11-07 | Los datos viven en el mini PC de la casa | No quiere que los datos salgan de la casa | Nube: 5 USD al mes y los datos afuera |
```

## Named failures

- **The questionnaire.** Two or more questions in one message. The tell: an «and» between question marks.
- **The chat-only answer.** An answer acknowledged and not written. The tell: you are about to ask and the last write is older than their last answer.
- **The invented reason.** A «Por qué» they never gave. The tell: you cannot quote it.
- **The premature decision.** Thinking aloud filed as decided. The tell: «maybe», «I guess», «podría ser» in their sentence.
- **The lazy question.** Asking what Tisty or the project already says. The tell: the answer is a fact, not a choice.
- **The erased past.** An old decision rewritten in place. The tell: Decisions has fewer rows than answers given.

## Never

- Ask two questions at once, or a question with no option of your own.
- Start building, or file tasks: that is `tisty-task`, on the person's word.
- Make a second plan for a subject that has one.
- Erase a decision or an answered question.
- Keep the plan in a loose file or only in the chat.

## If Tisty's tools are missing

Say that Tisty is not connected to this agent and leave no file in its place. Tisty's help tells how with no network (F1, or Help in the sidebar, page "Agents and MCP", «Agentes y MCP»), the same page as <https://www.tisty.app/docs/agents-and-mcp/>, and Tisty connects this agent in Settings › Agents. If every call is refused, the person opens Tisty's door again there.
