---
name: tisty-task
description: 'Use when the person decides to build a project already defined and asks for its document and its tasks; on a definition that has its plan, it goes on from that plan. Not for a single task or a quick to-do, nor for something still undefined (tisty-define). Examples: "let''s build it", "create the tasks and the document", «construyámoslo», «crea las tareas y el documento».'
---

# Tisty task

Turns a defined project into one parent task with a part per clear stage, and adds its design to the definition, the parent's one document, each naming the other, so the next session finds the whole of it from either.
It writes down what was agreed, never what you would have designed.
A definition that `tisty-define` closed already has its plan, «Construir X»: that task is the parent, and this skill adds the design to the definition's document and the parts to the plan, never a second plan nor a second document. The stages are made here only: the plan arrives with steps and, at most, the person's «Decidir …» parts.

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
| The decisions in force | A sentence in the definition's section that tells it; with no definition, a line under «Decisiones vigentes» | It is still a box under «Preguntas abiertas» |
| A decision made in this conversation that the definition lacks | A sentence in the definition's section; with no definition, its line under «Decisiones vigentes» | They were thinking aloud |
| The stages, and how each is known to be done | Stages, and each part's steps | «It works» is not a check |
| Names, ports, paths, limits, numbers | Where they belong, in `code` | They are your guess |
| The risk they fear most | The first paragraph of Risks, in their words | A generic risk |
| What only the person can do | A part of their own | You can do and check it yourself |

## Steps

1. **Search first.** `workspace_search` (`query`) the project: its definition («X: definición»), its idea on the Ideas sheet, its tag, and any open task that already covers it.
   - The plan «Construir X» («Build X» in an English one), and «Construir X · 2» when another round left one, take the new parts: no second parent is made.
   - `workspace_read` (`doc` or `task`) the definition whole: its TL;DR, its sections, its «Preguntas abiertas» and, in an older one, its «Decisiones» table. Read the plan too: its description, its steps and its «Decidir …» parts.
   - If much is still undecided → say so and offer `tisty-define`.
   - If it is a small, clear job → one task is enough.
2. **Show the stages before writing anything.** The design is a write too. List the stages you will create, one line each with what done looks like, what is theirs to do, and what you leave as a line because it is still vague. With no definition behind it, the same message gives the name and the tag you would use, taken from their words, for them to correct. Wait for their word.
3. **Add the design to the definition**, only after their word on the stages: one `doc_edit` (`doc` the definition, `mode: "patch"`, `old`, `content`) puts «Arquitectura», «Etapas» and «Riesgos» before «Preguntas abiertas», and «Historial» last (template A). It is the parent's one document: no «X: diseño», and a part gets a page of it (`doc_create` with `page_of`) only when a complex audit needs one. With no definition, `doc_create` the whole of template A but the parent's card and the `with_task:` line, in the project's `folder` (with none, ask, and make it with `doc_organize`, `action: "create_folder"`, once they agree), titled by what it is, never by a date, a ticket or a round: «X: diseño», «X: design». Technical for software; visual for anything else. A later round patches the new stages in, never a second document.
4. **Create the tasks.** One `task_create`: the parent in its list, `for` whoever does it, `tags` the project's one tag, and `parts`, one per clear stage, each with the same tag and with steps you can check (template B).
   - If the project came from an idea → the parent's `source` is the name of the note that names it: the sheet's id, `#` and its heading whole, as the sheet shows it, date and colour: `<sheet id>#2026-12-01 09:26 · lime`.
   - Each part is worked on itself: its steps, notes with `step`, records and state. The parent's state sums the parts up and is written, like every tick, by the session that leads the parent; a session given one step leaves notes and records on it.
   - What only the person can do (trying it by hand, signing, publishing, deciding) goes in a part of their own, never as a step of yours, also when it serves a stage still vague: `for: "person"` in the call that makes it, in `parts` or `task_create`, so it is theirs from the start rather than handed over later.
   - If a plan is already there → no parent is made. Each stage goes in with `task_create` and `part_of` the plan, its `steps` only the ones the plan lacks. Then each open step of the plan that a stage carries goes to it as it is written, never said again in other words: `task_edit_steps` on the plan (`task`, `action: "remove"`, `steps`, `to` the stage's id), or a part of the person's (made first), when the step is theirs. A step of a stage still vague stays in the plan.
   - A «Decidir …» part that names a step by its number («Bloquea el paso 3») now points at nothing: `task_update` (`task`, `description`) rewrites that reference to the stage the step went to, by its exact title. `description` replaces the whole, so read the part first with `fields: ["description"]`, which brings it whole (the index cuts it at 1,000), and change only those words.
   - If «Construir X · 2» is there too → each plan is the parent of the stages its own steps name, and a stage neither names goes under the latest one open. The two stay tied as `tisty-define` left them, and both cite the one document.
5. **Tie them together**, each with `doc_edit` (`doc`, `mode: "patch"`, `old`, `content`):
   - Each part's card under its stage in «Etapas», alone in its paragraph; the plan's card stays under the TL;DR where `tisty-define` left it, with a second plan's right after it; with no plan's card there, the parent's card goes under the TL;DR.
   - The TL;DR's «Sigue:» line, rewritten to say it is being built and where, in these words: «**Sigue:** en construcción, desde § <Etapa 1 · its name>.»; in an English one, «**Next:** being built, from § <Stage 1 · its name>.»
   - The document's front matter names the parent: `with_task: <its id>`, under `design:` (with none, last in its front matter), so the document goes to the archive with it once it is closed and comes back if it is reopened. One that already names it is left as it is; with two plans, it names the latest one open.
   - With no definition, the parent's card goes under «Resumen» instead, alone in its paragraph (with two plans, the first's and then the second's).
6. **Clear the idea.** `source` took one note off the sheet.
   - Mark the idea's other notes `moved` in one `doc_annotate` (`action: "flag"`), each named in `docs` the same way, `instead` the parent task.
   - If the definition now holds what an «Idea: X» document said → first change the links that point at it to the definition (drop the definition's «Nació de la idea» line), then mark it `moved`, `instead` the definition.
7. **Tell the person** the document and the parent task by their links, the parts in order by theirs, what is theirs to do, what waits for their click, and what only came up in passing.

With no definition, steps 5 and 6 touch only what exists, and «Decisiones vigentes» lists what was decided in this conversation, dated today, with no link.

## What it leaves

### A. The design

In the definition's document only «Arquitectura», «Etapas», «Riesgos» and «Historial» go in: its TL;DR is the summary and its sections are the decisions in force. The whole template is a document of its own, «X: diseño», only when there is no definition.

These are the Spanish headings. In English: Summary, with «Next:» for «Sigue:», Architecture, Decisions in force, Stages, Risks, History.

````markdown
---
tags: [<the project's one tag; with none, no `tags:` line>]
design: own/papel/petroleo/tinta/atkinson
with_task: <the parent's id, written at step 5>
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

- <YYYY-MM-DD> · <The decision, one line>.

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

No pen, callout or heading where a plain line says it, and no line of yours in the Summary beyond these.

- **It reads straight through:** prose under its headings, in short paragraphs of two or three sentences, each on one line. Hierarchy comes from headings, bold and the design, never from boxes.
- **A special block earns its place**, with prose between any two: the diagram only with three or more pieces that talk; the one `> [!IMPORTANT]` only for a rule they gave; a table under Risks («Riesgo», «Señal», «Qué se hace») only with four or more; a `:::details` fold only for a long schema or sample; an outside source is a link in its sentence.
- **The design.** `design:` is how the document looks, written once, when it is made. One that another document of the project (its folder or its tag) already carries is copied as it is; with none, `own/papel/petroleo/tinta/atkinson`. The person may ask for colors and a font of their own, and you may choose them when the document reads better: `own/<sheet>/<headings>/<text>/<font>`, sheet `papel|arena|durazno|rosa|lavanda|cielo|menta|salvia`, headings `grafito|vino|teja|ocre|pino|petroleo|anil|ciruela`, text `tinta|cafe|noche|musgo|uva|humo`, font `inter|atkinson|nunito|grotesk|source_serif|lora|fraunces|caveat`; quiet, never at random. No other name, and a document that has a design keeps it.

Decisions: one made in this conversation or later is first a sentence in the definition's section it belongs to (`doc_edit`, `doc`, `mode: "patch"`, `old`, `content`), rewritten to what holds now and within its length; with no definition, its line under «Decisiones vigentes». A reason is written only if they gave one.

### B. The tasks

| Field | Parent | A stage's part | A part of the person's |
| :-- | :-- | :-- | :-- |
| `title` | «Construir X», what is done | «Etapa N · its name», the same words as its heading | what they do: «Crear la cuenta de B2» |
| `for` | `agent` or `person` | the same | `person` |
| `list` | the project's list | the same | the same |
| `tags` | the one tag | the same | the same |
| `source` | the idea's note, when there is one | omit | omit |
| `date`, `deadline`, `priority` | only when the person gave them | the same | the same |

Each description, two lines at most, names the project's document by its exact title in quotes and the heading it carries out, written as the heading is written. A part of the person's names the stage it serves:

```markdown
Lleva a cabo "<the document's title>" § <Etapa N · its name>.
Antes de <the risky thing>, lee "<the document's title>" § Arquitectura.
```

```markdown
Es lo tuyo de "<the document's title>" § <Etapa N · its name>.
```

- Steps and parts cover only the stages they agreed to in step 2. What merely came up in passing (rotating a pasted key) is no step and no part of anyone's: step 7 reminds them of it.
- Each step is something you can check, 100 characters at most: a command, a test or what one sees, never «it works», «review» or «test it».
- A command or a test's name goes in only when the definition, the conversation or the project gives it; with none, the step says what one sees or gets when it is done.
- A rule («ningún `--delete`») is a step only with how one looks: a search or a test that shows it.

```markdown
- [ ] `<a command>` <and what it prints>
- [ ] El test `<name>` pasa: <what it proves>
- [ ] <What one sees or gets when it is done, in their words>
```

## A short example

The person: «Construyámoslo.» You: «Creo dos etapas: 1. Inventario y escaneo, hecha cuando `npm test` pasa y un escaneo sin señal llega al volver; 2. Lista del sábado, hecha cuando `GET /lista` devuelve solo lo que falta. Tuyo: probarlo en los cuatro teléfonos. Los avisos de vencimiento quedan como una línea: aún no se sabe cómo se captura la fecha. ¿Va así?» — «Va.»

```markdown
Lleva a cabo "Despensa: definición" § Etapa 1 · Inventario y escaneo.
Antes de tocar los datos, lee "Despensa: definición" § Arquitectura.
```

```markdown
- [ ] `npm test` pasa: un `entra` suma y un `sale` resta en el inventario
- [ ] El test `cola-offline` pasa: un escaneo sin señal se envía al volver
```

And theirs, «Probar el escaneo en los cuatro teléfonos»: `Es lo tuyo de "Despensa: definición" § Etapa 1 · Inventario y escaneo.`

## Named failures

- **The unlinked notice.** Telling the person something was left in Tisty with no way to open it. The tell: a title with no link, or an id outside one.
- **The designer.** A component, a stage, a step, a name or a risk nobody agreed to. The tell: you cannot point to it in the definition or the chat.
- **The copied definition.** A definition's section said again under «Arquitectura» or «Etapas». The tell: the same reason reads in two places.
- **The broken pointer.** A description says «§ Stages» and the heading reads «Etapas», or «el paso 3» of a plan whose steps moved. The tell: the words after § are not a heading of the document, or the step named is no longer there.

## Never

- Write the design or create tasks before the person agreed to the stages.
- Erase the idea or the definition: they are marked, and the person decides.
- Keep any of it in a loose file.

## If Tisty's tools are missing

Say that Tisty is not connected to this agent and leave no file in its place. Tisty's help tells how with no network (F1, or Help in the sidebar, page "Agents and MCP", «Agentes y MCP»), and Tisty connects this agent in Settings › Agents. If every call is refused, the person opens Tisty's door again there.
