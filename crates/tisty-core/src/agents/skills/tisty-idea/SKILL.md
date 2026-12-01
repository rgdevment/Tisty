---
name: tisty-idea
description: 'Use only when the person explicitly asks to save an idea; never on your own, nor for a thought said in passing, nor for something to do (that is a task). Examples: "save this idea", "jot this idea down", «guarda esta idea», «anota esta idea».'
---

# Tisty idea

Saves an idea the person asked you to keep: its few defining phrases on Tisty's Ideas sheet and, when it already has a body, a short document on it.
The value is in the choosing: what you keep is what they meant, in their words, and nothing they did not say.

## Read the conversation first

Before any write, read the whole conversation, not only its last message.

- Write everything you leave in Tisty in the person's language, and quote what you rescue as it was said; the section names in the templates are shown in English and Spanish: use the person's.
- Keep the person's own words where they said it well: quoted, or marked with a pen.
- Write nothing they did not say. No date, number, owner or reason is filled in.
- When something this skill needs is missing, ask one question; never guess.
- Leave out the chatter, what was repeated, and what was dropped without teaching anything.
- You are done when the person can tell in one minute, without the chat, what it is, what is open and what comes next.

What to look for, for an idea:

| Look for | Keep it as | It is noise when |
| :-- | :-- | :-- |
| The phrase that names the idea | The first note, «Its name: what it is» | It only restates the title |
| The problem, as they lived it | One note, in their words | It is a complaint with no link to the idea |
| For whom | One note | Nobody said it: ask, it shapes everything |
| A first step they named | One note | You thought of it, not them |
| Concrete numbers and cases | The document, folded | They are guesses |
| A doubt they voiced | A note, and an open question | They answered it later in the chat |
| A choice already made | The gist, marked with a pen | It was only one option among several |

## Steps

1. **Find the sheet.** `workspace_catch_up` names Ideas. With no sheet yet, make it as `workspace_guide` (`kind: "rules"`, `topic: "ideas"`) says. Done when you hold the sheet's id.
2. **See whether it already lives somewhere.** `workspace_search` its subject; it covers the archive too when `scope` is left out.
   - Already on the sheet: jot nothing; say so.
   - Its subject has a plan: add it to that plan's «Notas · X» page as a dated line (`doc_edit`, `mode: "append"`), or to «Preguntas abiertas · X» when it is a doubt.
   - Its subject has a document: append it there as a sticky note of its own (template C).
   - In those cases nothing goes on the sheet: say where it went and why, and stop.
3. **Jot it.** One `doc_edit` (`mode: "append"`) on the sheet: 1 to 7 notes, one per list item, 140 characters at most each, plain (template A). One note when the idea is one thought; more only when each says something the others do not.
4. **Give it a document only when it has a body:** a shape, several choices made, or more than seven notes would hold. `doc_create` «Idea: its name» in the folder of its subject (ask when none fits, and make it with `doc_organize`, `action: "create_folder"`, once they agree), in the shape of template B.
5. **Tell the person** in a line or two what you jotted and where, each thing named by its title. Say what comes next: «help me define this» plans it (`tisty-plan`), «let's build it» files it (`tisty-task`).

## What it leaves

### A. On the Ideas sheet

Plain items. Tisty dates each one and gives it its colour; you write no heading, no `[!IDEA]` line, no pen and no link.

```markdown
- <Name>: <what it is, in their words>
- <The problem, as they said it>
- <For whom>
- <A first step they named>
- <A doubt they voiced>
```

### B. The document «Idea: <name>»

Headings in the person's language; the Spanish names are given in «».

````markdown
---
tags: [<the project's one tag>]
---
# Idea: <name>

> [!IDEA] <YYYY-MM-DD HH:MM> · <colour>
> <The idea in one line.>

## The gist («Lo esencial»)

<Two to four one-line paragraphs. Their two or three defining phrases marked ==like this==, and no more.>

```mermaid
flowchart LR
  A[<only when a flow is easier seen than told>] --> B[<…>]
```

## Why it matters («Por qué importa»)

- **For whom:** <…>
- **What changes:** <…>

:::details <What is long: a case, a transcript, a first sketch>

<Their numbers and examples, as they gave them.>

:::

## Open questions («Preguntas abiertas»)

- [ ] <One question per box, the one that blocks most first>
````

The `tags:` block is the first thing in `body`, before the title; it is the tag the plan and the tasks will carry. The sticky note takes the date, minute and colour its first note got on the sheet, so read the sheet back after step 3. Its colour is one of `pink`, `coral`, `orange`, `yellow`, `lime`, `green`, `teal`, `cyan`, `blue`, `lavender`, `violet`, `magenta`.

### C. A sticky note in a document that already covers the subject

Appended alone, in its own paragraph:

```markdown
> [!IDEA] <YYYY-MM-DD HH:MM> · <colour> · right
> <The idea in one line.>
```

## A short example

The person: «Anota esta idea: una app para saber qué hay en la despensa de la casa sin abrirla. Compramos repetido y se nos vence lo del fondo. Escanear el código de barras al guardar y al gastar. No sé qué hacer con lo que no tiene código, como la fruta.»

You ask one thing, because it is missing and it matters: «¿Para quién es: solo tú o toda la casa?» — «Los cuatro de la casa, cada uno desde su teléfono.»

```markdown
- Despensa: saber qué hay en la despensa de la casa sin abrirla
- El problema: compramos repetido y se nos vence lo del fondo
- Para quién: los cuatro de la casa, cada uno desde su teléfono
- Primer paso: escanear el código de barras al guardar y al gastar
- Duda: ¿qué se hace con lo que no tiene código, como la fruta?
```

Then: «Anoté "Despensa" en Ideas, en cinco notas. Cuando quieras definirla, dime "ayúdame a definir esto".»

## Named failures

- **The helpful extra.** You add a benefit, a feature or a step they never said. The tell: a note you cannot point to in the conversation.
- **The summary.** Their sharp phrase became your bland one. The tell: none of their words survive in the notes.
- **The padded sheet.** Seven notes for a one-line thought. The tell: two notes say the same thing.
- **The early answer.** A doubt they left open comes back answered. The tell: an open question with no question mark.
- **The second copy.** The idea was already on the sheet or in its plan. The tell: you skipped step 2.

## Never

- Jot an idea nobody asked you to keep.
- Write a heading, a `[!IDEA]` line, a pen or a link on the sheet.
- Go past 140 characters in a note: a longer thought belongs in the document.
- Turn the idea into a task or a plan here: that is the person's next word.
- Leave the idea in a loose file or only in the chat.

## If Tisty's tools are missing

Say that Tisty is not connected to this agent and leave no file in its place. Tisty's help tells how with no network (F1, or Help in the sidebar, page "Agents and MCP", «Agentes y MCP»), the same page as <https://www.tisty.app/docs/agents-and-mcp/>, and Tisty connects this agent in Settings › Agents. If every call is refused, the person opens Tisty's door again there.
