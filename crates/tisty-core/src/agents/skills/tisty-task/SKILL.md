---
name: tisty-task
description: 'Use when the person decides to build a project already defined and asks for its document and its tasks; on a definition that has its plan, it goes on from that plan. Not for a single task or a quick to-do, nor for something still undefined (tisty-define). Examples: "let''s build it", "create the tasks and the document", «construyámoslo», «crea las tareas y el documento».'
---

# Tisty task

Turns a defined project into a design document and one parent task with a part per clear stage, each naming the other, so the next session finds the whole of it from either.
It writes down what was agreed, never what you would have designed.
A definition that `tisty-define` closed already has its plan, «Construir X»: that task is the parent, and this skill adds the design document and the parts to it, never a second plan. The stages are made here only: the plan arrives with steps and, at most, the person's «Decidir …» parts.

## Read the conversation first

Before any write, read the whole conversation and the definition, not only the last message.

- Write in the language of what you write on: what you add to a document or a task that already exists goes in the language it is written in, and what you start new, like what you say in the chat, goes in the person's. The fixed words of the templates (headings, labels, table heads, set phrases) are shown in Spanish, some in English too: translate them into the language you are writing in. What you quote stays as it was said.
- A key, a token, a password or someone's personal data (an email, a phone number, an id number, an address) is written `[redacted]` in everything you leave in Tisty, also inside evidence quoted «as it appeared»: the rest of the line stays exact. A value given to a key, a token, a code or a password is one, however short or plain it looks. A name the person gave, and what is public on purpose (a version, a commit, a path), are kept.
- When you tell the person about a task or a document in Tisty, made, changed or only read, give each as a link to open it: the `link_for_the_person` its answer brought, as it came, `[Its title](tisty://task?id=…)`; when the answer brought none, build it from the id it gave, `[Its title](tisty://task?id=<id>)` or `[Its title](tisty://doc?id=<id>)`. Never a bare id, nor a title with no link.
- Keep the person's own words where they said it well: quoted, or marked with a pen.
- Write nothing they did not say: no number, owner, reason or date of something that happened is filled in. The one date you supply is today's, for the day you write a line: a history line, a dated row or note.
- When something this skill needs is missing, ask one question; never guess.
- Leave out the chatter, what was repeated, and what was dropped without teaching anything.
- You are done when the person can tell in one minute, without the chat, what is being built, what is left and what comes next.

What to look for, in the definition and in the conversation:

| Look for | Where it goes | It is noise when |
| :-- | :-- | :-- |
| The one sentence that says what it is | Summary, marked with a pen | You wrote it, not them |
| The pieces and how they talk | Architecture: told in a paragraph, then one line per piece; the diagram with three or more | A piece nobody mentioned |
| What must not be broken | The one `> [!IMPORTANT]`, under Architecture | It is a preference, not a rule |
| The decisions in force | A list, each naming the definition's section that tells it | It is still a box under «Preguntas abiertas» |
| A decision made in this conversation that the definition lacks | A sentence in the definition's section first, then its line | They were thinking aloud |
| The stages, and how each is known to be done | Stages, and each part's steps | «It works» is not a check |
| Names, ports, paths, limits, numbers | Where they belong, in `code` | They are your guess |
| The risk they fear most | The first paragraph of Risks, in their words | A generic risk |
| What only the person can do | A part of their own | You can do and check it yourself |

## Steps

1. **Search first.** `workspace_search` the project: its definition («X: definición»), its idea on the Ideas sheet, its tag, and any open task that already covers it, the plan «Construir X» first («Build X» in an English one), and «Construir X · 2» when another round left one: they take the new parts instead of a second parent. Read the definition whole: its TL;DR, its sections, its «Preguntas abiertas» and, in an older one, its «Decisiones» table; read the plan too, its description and its steps. With much still undecided, say so and offer `tisty-define`; a small, clear job needs only one task.
2. **Show the stages before writing.** List the stages you will file, one line each with what done looks like, what is theirs to do, and what you leave as a line because it is still vague. With no definition behind it, the same message gives the name and the tag you would use, taken from their words, for them to correct. Wait for their word.
3. **Write the design document.** `doc_create` (`body`, the title its `#` line) in the project's `folder` (with none, ask, and make it with `doc_organize`, `action: "create_folder"`, once they agree), titled by what it is, never by a date or a round: «X: diseño», «X: design» (template A). Technical for software; visual for anything else: what one sees, the flow, how the stages follow. One that exists, as after another round, is patched with the new stages, never made twice.
4. **File the tasks.** One `task_create`: the parent in its list, `for` whoever does it, `tags` the project's one tag, and `parts`, one per clear stage, each with the same tag and with steps you can check (template B). When the project came from an idea, the parent's `source` is the name of the note that names it: the sheet's id, `#` and its heading whole, as the sheet shows it, date and colour: `<sheet id>#2026-12-01 09:26 · lime`. What only the person can do goes in a part of their own, also when it serves a stage still vague: `for: "person"` in the call that makes it, in `parts` or `task_create`, since Tisty changes no owner afterwards. With a plan already there, no parent is made: each stage goes in with `task_create` and `part_of` the plan, the plan's open steps that a part now carries are handed to it (`task_edit_steps`, `action: "remove"`, `to`), and its «Decidir …» parts stay as they are. With «Construir X · 2» there too, each plan is the parent of the stages its own steps name, and a stage neither names goes under the latest one open; the two stay tied as `tisty-define` left them, the second's description naming the first and a note on the first naming the second, and both cite the one design document.
5. **Tie them together.** `doc_edit` (`doc`, `mode: "patch"`, `old`, `content`) the design document: the parent's card under Summary (with two plans, the first's and then the second's) and each part's card under its stage, each alone in its paragraph. Then patch the definition's TL;DR: its «Sigue:» line rewritten to say it is being built and where, and the design document's card right under the TL;DR's lines, with a line that mentions the parent task; the plan's card, when the definition already carries it, stays. A plan that was there gains in its description (`task_update`, read first) the line that names the design document.
6. **Clear the idea.** `source` took one note off the sheet. Mark the idea's other notes `moved` in one `doc_annotate` (`action: "flag"`), each named in `docs` the same way, `instead` the parent task. An «Idea: X» document whose content the design document now holds: first change the links that point at it to the design document (drop the definition's «Nació de la idea» line), then mark it `moved`, `instead` the design document.
7. **Tell the person** the document and the parent task by their links, the parts in order by theirs, what is theirs to do, and what waits for their click.

With no definition, steps 5 and 6 touch only what exists, and «Decisiones vigentes» lists what was decided in this conversation, dated today, with no link.

## What it leaves

### A. The design document, «X: diseño»

These are the Spanish headings. In English: Summary, Architecture, Decisions in force, Stages, Risks, History.

````markdown
---
tags: [<the project's one tag>]
design: own/papel/petroleo/tinta/atkinson
---
# <X>: diseño

## Resumen

<What it is, in one line.>
==<The one sentence to remember, in their words.>==
**Sigue:** <the first stage, by its heading>.

![<Parent task's title>](tisty:task/<id>)

## Arquitectura

<How it works, in a short paragraph: what goes in, what each piece does with it and what comes out.>

```mermaid
flowchart LR
  A[<piece>] --> B[<piece>]
```

- **<Piece>:** <what it does, in one line.>

> [!IMPORTANT]
> <What must not be broken, and what happens if it is.>

## Decisiones vigentes

- <YYYY-MM-DD> · <The decision, one line> ([<X>: definición](tisty:doc/<the definition's id>) § <its heading>).

## Etapas

### <Etapa 1 · its name>

<What it delivers, and what done looks like, in one line.>

![<Its part's title>](tisty:task/<id>)

![<A part of the person's that serves this stage>](tisty:task/<id>)

### <A stage still vague>

<What it will deliver. It gets its part when its work starts.>

## Riesgos

<The one that can stop the project first, in their words: how one would notice it and what is done about it.>

<Each other risk the same way, a sentence or two.>

## Historial

- <Today> · <Created when the build began.>
````

«Next:» for «Sigue:». No pen, callout or heading where a plain line says it, and no line of yours in the Summary beyond these.

- **It reads straight through:** prose under its headings, in short paragraphs of two or three sentences, each on one line. Hierarchy comes from headings, bold and the design, never from boxes.
- **A special block earns its place**, with prose between any two: the diagram only with three or more pieces that talk; the one `> [!IMPORTANT]` only for a rule they gave; a table under Risks («Riesgo», «Señal», «Qué se hace») only with four or more; a `:::details` fold only for a long schema or sample; an outside source is a link in its sentence.
- **The design.** `design:` is how the document looks, written once, when it is made. One that another document of the project (its folder or its tag) already carries is copied as it is. With none, `own/papel/petroleo/tinta/atkinson`, or another `own/<sheet>/<headings>/<text>/<font>` when it reads better, as a serif (`source_serif`, `lora`) for a long one: quiet, never showy or at random. Sheets `papel arena durazno rosa lavanda cielo menta salvia`; headings `grafito vino teja ocre pino petroleo anil ciruela`; text `tinta cafe noche musgo uva humo`; fonts `inter atkinson nunito grotesk source_serif lora fraunces caveat`; ready ones `bosque coral fiordo violeta`. No other name, and a document that has a design keeps it.

Decisions: one made in this conversation or later is first a sentence in the definition's section it belongs to (`doc_edit`, `mode: "patch"`), rewritten to what holds now and within its length, and then its line here. A reason is written only if they gave one.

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

Steps and parts cover only the stages they agreed to in step 2: what merely came up in passing (rotating a pasted key) is no step and no part of anyone's, and step 7 reminds them of it. Each step is something you can check, 100 characters at most. A command or a test's name goes in only when the definition, the conversation or the project gives it; with none, the step says what one sees or gets when it is done. A rule («ningún `--delete`») is a step only with how one looks: a search or a test that shows it.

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

- **The unlinked notice.** Telling the person something was left in Tisty with no way to open it. The tell: a title with no link, or an id outside one.
- **The spattered document.** A short text, a table, a text, a table, a note, a fold. The tell: read straight through it loses the thread, or two special blocks touch.
- **The extra box.** A table, a callout, a fold or a note where a sentence was enough. The tell: a table that compares nothing, or a box whose content fits in a line.
- **The designer.** A component, a stage, a step, a name or a risk nobody agreed to. The tell: you cannot point to it in the definition or the chat.
- **The copied definition.** The definition's sections pasted into the document. The tell: the same reason reads in two places.
- **The second plan.** A new parent beside the plan the definition already has. The tell: two open parents with one title, or one that is neither «Construir X» nor the «Construir X · 2» of another round.
- **The vague step.** «It works», «review», «test it». The tell: no command, test or screen in the step.
- **The early part.** A part filed for a stage still vague. The tell: its steps are guesses.
- **The broken pointer.** A description says «§ Stages» and the heading reads «Etapas». The tell: the words after § are not a heading of the document.
- **The orphan.** A task with no card in the document, or a document no task names. The tell: step 5 skipped.

## Never

- File tasks before the person agreed to the stages.
- Title the document by a date, a ticket or a round.
- Give a date, a deadline or a priority nobody gave.
- Put in your own task a step only the person can do: trying it by hand, signing, publishing, deciding.
- Erase the idea or the definition: they are marked, and the person decides.
- Keep any of it in a loose file.

## If Tisty's tools are missing

Say that Tisty is not connected to this agent and leave no file in its place. Tisty's help tells how with no network (F1, or Help in the sidebar, page "Agents and MCP", «Agentes y MCP»), and Tisty connects this agent in Settings › Agents. If every call is refused, the person opens Tisty's door again there.
