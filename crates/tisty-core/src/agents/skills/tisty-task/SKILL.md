---
name: tisty-task
description: 'Use when the person decides to build a project already defined and asks for its document and its tasks. Not for a single task or a quick to-do, nor for something still undefined (tisty-plan). Examples: "let''s build it", "create the tasks and the document", «construyámoslo», «crea las tareas y el documento».'
---

# Tisty task

Turns a defined project into a design document and one parent task with a part per clear stage, each naming the other, so the next session finds the whole of it from either.
It writes down what was agreed, never what you would have designed.

## Read the conversation first

Before any write, read the whole conversation and the plan, not only the last message.

- Write in the language of what you write on: what you add to a document or a task that already exists goes in the language it is written in, and what you start new, like what you say in the chat, goes in the person's. The fixed words of the templates (headings, labels, table heads, set phrases) are shown in Spanish, some in English too: translate them into the language you are writing in. What you quote stays as it was said.
- A key, a token, a password or someone's personal data (an email, a phone number, an id number, an address) is written `[redacted]` in everything you leave in Tisty, also inside evidence quoted «as it appeared»: the rest of the line stays exact. A value given to a key, a token, a code or a password is one, however short or plain it looks. A name the person gave, and what is public on purpose (a version, a commit, a path), are kept.
- Keep the person's own words where they said it well: quoted, or marked with a pen.
- Write nothing they did not say: no number, owner, reason or date of something that happened is filled in. The one date you supply is today's, for the day you write a line: a history line, a dated row or note.
- When something this skill needs is missing, ask one question; never guess.
- Leave out the chatter, what was repeated, and what was dropped without teaching anything.
- You are done when the person can tell in one minute, without the chat, what is being built, what is left and what comes next.

What to look for, in the plan and in the conversation:

| Look for | Where it goes | It is noise when |
| :-- | :-- | :-- |
| The one sentence that says what it is | Summary, marked with a pen | You wrote it, not them |
| The pieces and how they talk | Architecture: the diagram and one line per piece | A piece nobody mentioned |
| What must not be broken | `> [!IMPORTANT]` under Architecture | It is a preference, not a rule |
| The decisions in force | A list, linked to the plan's Decisions page | It was struck: the history stays in the plan |
| A decision made in this conversation that the plan lacks | A row of «Decisiones · X» first, then its line | They were thinking aloud |
| The stages, and how each is known to be done | Stages, and each part's steps | «It works» is not a check |
| Names, ports, paths, limits, numbers | Where they belong, in `code` | They are your guess |
| The risk they fear most | `> [!WARNING]` under Risks, in their words | A generic risk |
| What only the person can do | A part of their own | You can do and check it yourself |

## Steps

1. **Search first.** `workspace_search` the project: its plan, its idea on the Ideas sheet, its tag, and any open task that already covers it, which takes the new parts instead of a second parent. Read the plan's index and its Decisions page. With much still undecided, say so and offer `tisty-plan`; a small, clear job needs only one task.
2. **Show the stages before writing.** List the stages you will file, one line each with what done looks like, what is theirs to do, and what you leave as a line because it is still vague. With no plan behind it, the same message gives the name and the tag you would use, taken from their words, for them to correct. Wait for their word.
3. **Write the design document.** `doc_create` in the project's folder (with none, ask, and make it with `doc_organize`, `action: "create_folder"`), titled by what it is, never by a date or a round: «X: diseño», «X: design» (template A). Technical for software; visual for anything else: what one sees, the flow, how the stages follow.
4. **File the tasks.** One `task_create`: the parent in its list, `for` whoever does it, `tags` the project's one tag, and `parts`, one per clear stage, each with the same tag and with steps you can check (template B). When the project came from an idea, the parent's `source` is the name of the note that names it: the sheet's id, `#` and its heading whole, as the sheet shows it, date and colour: `<sheet id>#2026-12-01 09:26 · lime`. What only the person can do goes in a part of their own, `for: "person"`, also when it serves a stage still vague.
5. **Tie them together.** `doc_edit` (`mode: "patch"`) the design document: the parent's card under Summary and each part's card under its stage, each alone in its paragraph. Then patch the plan's index: the design document's card right under the opening lines with a line that mentions the parent task, and its opening lines and its `> [!NOTE]`, added when it has none, rewritten to say it is being built and where.
6. **Clear the idea.** `source` took one note off the sheet. Mark the idea's other notes `moved` in one `doc_annotate` (`action: "flag"`), each named in `docs` the same way, `instead` the parent task. An «Idea: X» document whose content the design document now holds: first change the links that point at it to the design document (drop the index's «Nació de la idea» line; the one about the sheet stays), then mark it `moved`, `instead` the design document.
7. **Tell the person** the document and the parent task by title, the parts in order by the titles they have in Tisty, what is theirs to do, and what waits for their click.

With no plan, steps 5 and 6 touch only what exists, and «Decisiones vigentes» lists what was decided in this conversation, dated today, with no link.

## What it leaves

### A. The design document, «X: diseño»

These are the Spanish headings. In English: Summary, Architecture, Decisions in force, Stages, Risks, History.

````markdown
---
tags: [<the project's one tag>]
---
# <X>: diseño

## Resumen

<What it is, in one line.>
==<The one sentence to remember, in their words.>==
**Sigue:** <the first stage, by its heading>.

![<Parent task's title>](tisty:task/<id>)

## Arquitectura

```mermaid
flowchart LR
  A[<piece>] --> B[<piece>]
```

- **<Piece>:** <what it does, in one line.>

> [!IMPORTANT]
> <What must not be broken, and what happens if it is.>

:::details <Long detail: a schema, a contract, a sample>

<…>

:::

## Decisiones vigentes

- <YYYY-MM-DD> · [<The decision, one line>](tisty:doc/<Decisions page id>).

## Etapas

### <Etapa 1 · its name>

<What it delivers, and what done looks like, in one line.>

![<Its part's title>](tisty:task/<id>)

![<A part of the person's that serves this stage>](tisty:task/<id>)

### <A stage still vague>

<What it will deliver. It gets its part when its work starts.>

## Riesgos

| Riesgo | Señal | Qué se hace |
| :-- | :-- | :-- |
| <Risk> | <How you would notice> | <What is done about it> |

> [!WARNING]
> <The one that can stop the project, in their words.>

## Historial

- <Today> · <Created when the build began.>

[^1]: <An outside source: its name and address.>
````

English table heads: Risk, Sign, What to do; «Next:» for «Sigue:». No pen, callout or heading where a plain line says it, and no line of yours in the Summary beyond these. A decision made in this conversation or later is a row of «Decisiones · X» first (`doc_edit_table`, `action: "add_row"`), and then its line here. In that row a reason not given is «sin razón dicha» («no reason given»), never a dash, and «Qué se descartó» holds only what they named and dropped.

### B. The tasks

| Field | Parent | A stage's part | A part of the person's |
| :-- | :-- | :-- | :-- |
| `title` | «Construir X», what is done | «Etapa N · its name», the same words as its heading | what they do: «Crear la cuenta de B2» |
| `for` | `agent` or `person` | the same | `person` |
| `list` | the project's list | the same | the same |
| `tags` | the one tag | the same | the same |
| `source` | the idea's note, when there is one | omit | omit |
| `date`, `deadline`, `priority` | only when the person gave them | the same | the same |

Each description, two lines at most, names the design document by its exact title in quotes and the heading it carries out, written as the heading is written. A part of the person's names the stage it serves:

```markdown
Lleva a cabo "<X>: diseño" § <Etapa N · its name>.
Antes de <the risky thing>, lee "<X>: diseño" § Arquitectura.
```

```markdown
Es lo tuyo de "<X>: diseño" § <Etapa N · its name>.
```

Steps and parts cover only the stages they agreed to in step 2: what merely came up in passing (rotating a pasted key) is no step and no part of anyone's, and step 7 reminds them of it. Each step is something you can check, 100 characters at most. A command or a test's name goes in only when the plan, the conversation or the project gives it; with none, the step says what one sees or gets when it is done. A rule («ningún `--delete`») is a step only with how one looks: a search or a test that shows it.

```markdown
- [ ] `<a command>` <and what it prints>
- [ ] El test `<name>` pasa: <what it proves>
- [ ] <What one sees or gets when it is done, in their words>
```

## A short example

The person: «Construyámoslo.» You: «Archivo dos etapas: 1. Inventario y escaneo, hecha cuando `npm test` pasa y un escaneo sin señal llega al volver; 2. Lista del sábado, hecha cuando `GET /lista` devuelve solo lo que falta. Tuyo: probarlo en los cuatro teléfonos. Los avisos de vencimiento quedan como una línea: aún no se sabe cómo se captura la fecha. ¿Va así?» — «Va.»

```markdown
Lleva a cabo "Despensa: diseño" § Etapa 1 · Inventario y escaneo.
Antes de tocar los datos, lee "Despensa: diseño" § Arquitectura.
```

```markdown
- [ ] `npm test` pasa: un `entra` suma y un `sale` resta en el inventario
- [ ] El test `cola-offline` pasa: un escaneo sin señal se envía al volver
```

And theirs, «Probar el escaneo en los cuatro teléfonos»: `Es lo tuyo de "Despensa: diseño" § Etapa 1 · Inventario y escaneo.`

## Named failures

- **The designer.** A component, a stage, a step, a name or a risk nobody agreed to. The tell: you cannot point to it in the plan or the chat.
- **The copied plan.** The Decisions table pasted into the document. The tell: the same reason reads in two places.
- **The vague step.** «It works», «review», «test it». The tell: no command, test or screen in the step.
- **The early part.** A part filed for a stage still vague. The tell: its steps are guesses.
- **The broken pointer.** A description says «§ Stages» and the heading reads «Etapas». The tell: the words after § are not a heading of the document.
- **The orphan.** A task with no card in the document, or a document no task names. The tell: step 5 skipped.

## Never

- File tasks before the person agreed to the stages.
- Title the document by a date, a ticket or a round.
- Give a date, a deadline or a priority nobody gave.
- Put in your own task a step only the person can do: trying it by hand, signing, publishing, deciding.
- Erase the idea or the plan: they are marked, and the person decides.
- Keep any of it in a loose file.

## If Tisty's tools are missing

Say that Tisty is not connected to this agent and leave no file in its place. Tisty's help tells how with no network (F1, or Help in the sidebar, page "Agents and MCP", «Agentes y MCP»), the same page as <https://www.tisty.app/docs/agents-and-mcp/>, and Tisty connects this agent in Settings › Agents. If every call is refused, the person opens Tisty's door again there.
