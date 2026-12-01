---
name: tisty-plan
description: 'Use when the person asks to be interviewed to define something they cannot pin down yet. Not for «plan this» on work already clear (that is one task), nor to build something already defined (tisty-task). Examples: "grill me on this", "help me define this", «entrevístame», «ayúdame a definir esto», «no logro definirlo».'
---

# Tisty plan

Interviews the person, one question at a time, until nothing open blocks a first stage, and keeps every answer in a plan in Tisty as it comes.
The plan is an index and four pages: what was decided and why, what is still open, what was compared, and the rest.

## Read the conversation first

Before the first question, read the whole conversation, not only its last message: much of the plan is often already said.

- Write in the language of what you write on: what you add to a document or a task that already exists goes in the language it is written in, and what you start new, like what you say in the chat, goes in the person's. The fixed words of the templates (headings, labels, table heads, set phrases) are shown in Spanish, some in English too: translate them into the language you are writing in. What you quote stays as it was said.
- A key, a token, a password or someone's personal data (an email, a phone number, an id number, an address) is written `[redacted]` in everything you leave in Tisty, also inside evidence quoted «as it appeared»: the rest of the line stays exact. A value given to a key, a token, a code or a password is one, however short or plain it looks. A name the person gave, and what is public on purpose (a version, a commit, a path), are kept.
- Keep the person's own words where they said it well: quoted, or marked with a pen.
- Write nothing they did not say: no number, owner, reason or date of something that happened is filled in. The one date you supply is today's, for the day you write a line: a history line, a dated row or note.
- When something this skill needs is missing, ask one question; never guess.
- Leave out the chatter, what was repeated, and what was dropped without teaching anything.
- You are done when the person can tell in one minute, without the chat, what was decided, what is open and what comes next.

What to look for, before and during the interview:

| Look for | Where it goes | It is noise when |
| :-- | :-- | :-- |
| A choice they made, and the reason they gave | A row of Decisions | They were only thinking aloud: ask «is that decided?» |
| What they ruled out, and why | «Qué se descartó» in that row; Options | It was never a real option, or nobody said it lost: «todo lo demás» is yours |
| A doubt, or something they said they do not know | Open questions | A later answer settled it |
| Alternatives they weighed | A table in Options | Only one was ever on the table |
| Numbers, limits, dates, prices | In the row or option they belong to, as given | They are your estimate |
| What they said matters to them | The «Por qué» of the decision it drove | It changed nothing, or someone else said it about another thing |
| A change of mind | The old row struck, the new one naming it | — |
| Facts about their world (who, when, what exists) | Notes | You could look it up yourself: do, never ask |

## Steps

1. **Search first.** `workspace_search` the subject, the Ideas sheet included; it covers the archive too when `scope` is left out. Read the card of what you find (`workspace_read`, `view: "card"`). A plan that exists is gone on with, in its language and under its titles, never made twice; an idea or a document on it is where you start, and its tag is the project's one tag. A small, clear job needs no interview: say so and file it as one task, the only task this skill ever files: `task_create` with `title`, `for` (who does it), `list`, `steps`, and `description` for what else they said. `date` only for a day they named; `source` only when it came from an idea or a document.
2. **Set up the plan before the first question.**
   - Its folder: the one `workspace_catch_up` names for the project; with none, ask («Shall I keep it in a new folder X?») and make it with `doc_organize` (`action: "create_folder"`) once they agree.
   - The index: `doc_create`, titled by the project's bare name (template A), with no cards yet.
   - Four pages, `doc_create` with `page_of` the index, in this order (templates B to E). Each one's card lands in the index by itself; with `doc_edit` (`mode: "patch"`) put one line under each card saying what the page holds.
   - Write into the pages what the conversation already settled, before asking anything.
3. **Ask one question per message:** the one whose answer unblocks most. Give 2 or 3 real options, each with its cost in a line, yours first and why. Facts you can find in Tisty or in the project, you find; only decisions are asked.
4. **Write the answer down before the next question.**
   - A decision: a row of Decisions (`doc_edit_table`, `action: "add_row"`), and its question ticked with its date; one that had no question gets its box already ticked. With no reason given, the «Por qué» cell says «sin razón dicha»: you neither make one up nor spend a question on it. «Qué se descartó» holds only an option they named and dropped; with none it stays empty.
   - A doubt: a box in Open questions.
   - An option weighed: its row in Options, when a for, an against or a cost was said. The chosen one always has its row once the matter has a table, with `::star::` at the start of its «Opción» cell and « · decidido el <date>» after its name; its other cells stay empty when nothing was said for it.
   - Anything else worth keeping: a dated line in Notes (`doc_edit`, `mode: "append"`).
   - A decision that changes an earlier one: in the old row, strike the Decision, Why and Ruled-out cells and add « · cayó el <date>» after the struck decision; leave its date cell as it is. The new row says which it replaces.
   - Keep the index's two opening lines and its «Sigue:» line true.
5. **Stop** when the person says so, or when nothing open blocks a first stage.
   - They named the first stage: a line in Notes names it, and the index's «Sigue:» says it.
   - They stopped before naming it: it is the first box of Open questions, and «Sigue:» says «definir la primera etapa».
   - Read the plan back to them in a few lines — decided, open, next — each page named by its title, and ask whether it matches what they meant. «Let's build it» turns it into a document and tasks (`tisty-task`).

## What it leaves

The forms below are the Spanish ones. X is the project's name, so no two plans share a title.

### A. The index, titled X

```markdown
---
tags: [<the project's one tag>]
---
# <X>

<What it is, in one line.>
**<Where it stands: what is decided and what is open, in one line.>**
**Sigue:** <the next thing, one action: the question that blocks most, or the first stage once it has a name>.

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

The cards are the index: write no list of contents by hand. English: «Next:» for «Sigue:».

### B. «Decisiones · X» (Decisions)

```markdown
# Decisiones · <X>

<One line saying what it holds.>

| Fecha {date} | Decisión | Por qué | Qué se descartó |
| :-- | :-- | :-- | :-- |
| <YYYY-MM-DD> | <The decision, in a few words> | <Their reason, or «sin razón dicha»> | <What they said lost, and why; else nothing, the cell blank> |
| <YYYY-MM-DD> | ~~<A replaced decision>~~ · cayó el <YYYY-MM-DD> | ~~<…>~~ | ~~<…>~~ |
| <YYYY-MM-DD> | <The new one>. Reemplaza la del <YYYY-MM-DD> sobre <…> | <…> | <…> |
```

Newest row last; the date is the day it was decided. English heads: Date, Decision, Why, Ruled out; «no reason given».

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
| ::star:: <The chosen one> · decidido el <YYYY-MM-DD> | <…> | <…> | <…> |
| <Another> | <…> | <…> | <…> |

:::details <What is long about an option>

<…>

:::
```

English heads: Option, For, Against, Cost. A cell nobody spoke to stays empty, with no dash; a row with all three empty is written only for the chosen one, so no table shows the losers alone; any other is named in «Qué se descartó», or nowhere. English: « · decided on <date>».

### E. «Notas · X» (Notes)

```markdown
# Notas · <X>

- **<YYYY-MM-DD>** · <A fact, a constraint, something said worth keeping.>
```

Dated lines, newest last. What a line names is linked: `[its words](tisty:doc/<id>)`, `[its words](tisty:task/<id>)`, or `[[Its title]]` for one not yet written. A `mermaid` diagram goes here only for a flow the person told step by step, with their steps and no others.

## A short example

You: «¿Dónde viven los datos? 1. En el mini PC de la casa (la mía): sin cuota y los datos no salen; cuesta dejarlo encendido. 2. En la nube: se ve desde cualquier parte; cuesta 5 USD al mes y los datos quedan afuera.»

The person: «La 1. No quiero que los datos salgan de la casa.»

Before the next question you add this row, tick the question, star the option and bring «Sigue:» up to date:

```markdown
| 2026-11-07 | Los datos viven en el mini PC de la casa | No quiere que los datos salgan de la casa | Nube: 5 USD al mes y los datos afuera |
```

```markdown
**Sigue:** decidir quién puede cambiar el inventario.
```

## Named failures

- **The questionnaire.** Two or more questions in one message. The tell: an «and» between question marks.
- **The chat-only answer.** An answer acknowledged and not written. The tell: you are about to ask and the last write is older than their last answer.
- **The invented reason.** A «Por qué» or a «Qué se descartó» they never gave, or one borrowed from someone else. The tell: you cannot quote them saying it of this decision.
- **The premature decision.** Thinking aloud filed as decided. The tell: «maybe», «I guess», «podría ser» in their sentence.
- **The lazy question.** Asking what Tisty or the project already says. The tell: the answer is a fact, not a choice.
- **The erased past.** An old decision rewritten in place. The tell: Decisions has fewer rows than answers given.
- **The missing winner.** An Options table with no starred row.
- **The drawn guess.** A diagram or an option row nobody described. The tell: boxes or cells you filled from your own head, or with dashes.

## Never

- Ask two questions at once, or a question with no option of your own.
- Start building, or file the project's tasks: that is `tisty-task`, on the person's word. The one task of step 1, for a small clear job, is no plan and is the only exception.
- Make a second plan for a subject that has one.
- Erase a decision or an answered question.
- Keep the plan in a loose file or only in the chat.

## If Tisty's tools are missing

Say that Tisty is not connected to this agent and leave no file in its place. Tisty's help tells how with no network (F1, or Help in the sidebar, page "Agents and MCP", «Agentes y MCP»), the same page as <https://www.tisty.app/docs/agents-and-mcp/>, and Tisty connects this agent in Settings › Agents. If every call is refused, the person opens Tisty's door again there.
