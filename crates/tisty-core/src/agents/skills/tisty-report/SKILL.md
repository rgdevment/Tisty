---
name: tisty-report
description: 'Use only when the person explicitly asks to write up the report of something already audited, investigated or gone wrong. It leaves a document anyone can read, with each finding and its evidence as it appeared. Not for «report back», a bug to log (tisty-bug), nor a status or periodic report. Examples: "write up the report", "write up the audit findings", «deja el informe», «escribe el informe de la auditoría».'
---

# Tisty report

Leaves the findings of an audit, an investigation or an incident in the one document of that work, where another person can read it in a minute: the verdict, each finding with its evidence, what is proposed and what was not checked.
The work itself stays on its task; the report goes in the document of that task's parent, the one document of that work, and what outlasts the work goes on to its subject's living document before the parent is said done. One per thing examined, written because the person asked, it claims nothing nobody checked.

## Read the conversation first

Before any write, read the whole conversation, not only its last message: the findings and their proof are scattered through the work.

- Write in the language of what you write on: what you add to a document or a task that already exists goes in the language it is written in, and what you start new, like what you say in the chat, goes in the person's. The fixed words of the templates (headings, labels, table heads, set phrases) are shown in Spanish, some in English too: translate them into the language you are writing in. What you quote stays as it was said.
- A key, a token, a password or someone's personal data (an email, a phone number, an id number, an address) is written `[redacted]` in everything you leave in Tisty, also inside evidence quoted «as it appeared»: the rest of the line stays exact. A value given to a key, a token, a code or a password is one, however short or plain it looks. A name the person gave, and what is public on purpose (a version, a commit, a path), are kept.
- When you tell the person about a task or a document in Tisty, made, changed or only read, give each as a link to open it: the `link_for_the_person` its answer brought, as it came, `[Its title](tisty://task?id=…)`; when the answer brought none, build it from the id it gave, `[Its title](tisty://task?id=<id>)` or `[Its title](tisty://doc?id=<id>)`. Never a bare id, nor a title with no link.
- Keep the person's own words where they said it well: quoted, or marked with a pen.
- Write nothing they did not say: no number, owner, reason or date of something that happened is filled in. The one date you supply is today's, for the day you write a line: a history line, a dated row or note.
- When something this skill needs is missing, ask one question; never guess.
- Leave out the chatter, what was repeated, and what was dropped without teaching anything.
- You are done when the person can tell in one minute, without the chat, what the verdict is, what backs it and what comes next.

What to look for, for a report:

| Look for | Keep it as | It is noise when |
| :-- | :-- | :-- |
| What was examined, and the question it answers | The title and «Alcance» | It is the whole project |
| How: what was read, run or measured | «Método», one line | It lists every command |
| Each finding | A row of «Hallazgos», the most severe first, titled by what was seen and counted | Two rows say the same, or the title claims more than the evidence |
| Its evidence, as it appeared: `file:line`, a command and what it printed, a number | The Evidence cell; what does not fit it, whole under the finding's own `###`, secrets apart | You retold it in your words |
| How severe the person said it is | The Severity cell | Nobody weighed it: «sin evaluar» |
| What the person said matters | The verdict, in their words | — |
| A decision taken on the way, and its why | «Decisiones y riesgos» | It was only one option |
| What was ruled out, and why | «Decisiones y riesgos» | It taught nothing |
| What was not checked, or could not be | Said as not checked, in its row or under «Alcance» | — |
| The risk that would stop the work | The one `> [!WARNING]` | It is a worry with no sign |

Write only from this conversation and what Tisty holds: never read other agents' transcripts, logs or session files, nor anything outside Tisty, to fill it.

## Steps

1. **Wait for the ask.** Only a report the person asked for, once the work has its findings. «Report back» is an answer in the chat, and a single bug is `tisty-bug`. Done when they asked.
2. **Search first.** `workspace_search` for a report on the same thing; it covers the archive too when `scope` is left out. One exists: update it in place with `doc_edit` (`doc`, `mode: "patch"`, `old`, `content`), in its language and under its title, its old verdict moved to «Historial» with the day it held; never a second report.
3. **Write it** in the shape of template A, titled by what was examined and never by a date or the word for what it was: «Sincronización de adjuntos», never «Auditoría: sincronización de adjuntos».
   - In the document of the investigation's parent task, by default: one `doc_edit` (`doc`, `mode: "patch"`, `old`, `content`) puts the report before that document's own `## Historial`, or at its end when it has none, as a section, `## <what was examined>`, its headings one level down and with no `tags:`, `design:` nor `with_task:`.
   - As a page of that document (`doc_create` with `page_of`), only when the task is a part and its audit is complex: findings that need sections of their own.
   - When the parent has no document → `doc_create` it, titled by the subject, the report its body, its front matter naming the parent, `with_task: <its id>`, so it goes to the archive with it once it is closed. Its `folder` is the one the person named, else the subject's or the project's; with neither, ask once, suggesting a name of 40 characters at most, and make it with `doc_organize` (`action: "create_folder"`, `name`) only on their yes; with no one to answer, leave it in no folder and say so. With no task → make the parent first, one `task_create` (`for: "agent"`, the subject's `list`, titled by what was examined); it is the one task this skill makes without asking.
   Done when Tisty hands back the document.
4. **Link it both ways.** The report names the investigation's task and each task and document it leans on, each by its title: `workspace_read` (`task` or `doc`) one whose title you do not have. That task, when there is one and it is open, takes a `task_note` with the report's card alone in its paragraph and a line saying what the report holds (template B), with `step` when the investigation was one step's: `task`, `action: "add"`, `body`. A report that is a section has no card of its own: the note carries the card of the document that holds it and a line naming its section, «§ <what was examined>».
   - When it is an agent's and its steps are done, `task_resolve` it (`task`, `outcome: "done"`, `body`) with the report as its proof. When it is the parent, first fold what outlasts it into its subject's living document; the document that holds the report is not flagged here: it goes with the parent once it is closed when its front matter names it in `with_task:`, and one without the line waits for `tisty-handoff`.
   - One already said done, or the person's, is not resolved; a closed one is only named.
5. **Propose the follow-ups**, numbered, each with what it would do, and wait. What the person said they will do themselves is not proposed: it is written in «Qué se propone» as theirs. Create only what they pick: a bug as `tisty-bug` does, the rest as one task each. Each one created is linked in the row of its finding.
6. **Tell the person** the report by its link, its verdict in a line, and the follow-ups to pick from. Done.

## What it leaves

### A. The report

Headings from the findings down; these are the Spanish ones. In English: Scope, Method, Came from; Findings, with Finding, Severity, Evidence, What is proposed; Decisions and risks; History. A pointer to a section, «§ Hallazgos», uses the heading as the document writes it.

````markdown
---
tags: [<the project's one tag, if it has one>, <auditoria, incidente or investigacion>]
design: own/papel/petroleo/tinta/atkinson
with_task: <the parent's id, only when the report makes the parent's document; a section or a page has no such line>
---
# <what was examined>

==<The verdict, in one line, in their words when they said it well.>== <What follows from it, in one line.>

**Alcance:** <what was examined, and what was left out or not checked>.

**Método:** <what was read, run or measured>.

Vino de: [<the investigation's task>](tisty:task/<id>).

## Hallazgos

| Hallazgo | Severidad | Evidencia | Qué se propone |
| :-- | :-- | :-- | :-- |
| <The most severe first> | <crítica, alta, media, baja o «sin evaluar»> | `<file:line>` | <…> |
| <…> | <…> | `<command>` printed «<…>» | <…> |
| <One nobody could prove> | sin evaluar | sin comprobar | <How to check it> |

### <A finding that needs more than its row, titled as its row>

<What was seen, how, and what it means, in a short paragraph.>

```text
<the evidence, exactly as it appeared, with [redacted] in place of any secret or personal data>
```

<Only when a flow is easier seen than told, the sentence that leads into it.>

```mermaid
flowchart LR
  A[<a step of that flow>] --> B[<…>]
```

## Decisiones y riesgos

- **<YYYY-MM-DD>:** <what was decided, and why>.
- <What was ruled out, and why>.

> [!WARNING]
> <The risk that stops the work, and its sign.>

## Historial

- **<YYYY-MM-DD>:** <«Primera pasada», or on a later one what changed>. <Later only:> Antes: «<the verdict it replaces>».
````

- **It reads straight through:** short paragraphs of two or three sentences, each on one line. «Hallazgos» is its one table; a single finding is a paragraph instead. The diagram, the one `> [!WARNING]` and a `:::details` fold (only for evidence past twenty lines) go in only when a sentence cannot do it, with prose between any two.
- A finding gets a `###` of its own under the table only when it has evidence to show whole or context its row cannot hold. One that is «sin comprobar» gets none: its row says how to check it.
- **The design.** `design:` is how the document looks, written once, when it is made. One that another document of the project (its folder or its tag) already carries is copied as it is; with none, `own/papel/petroleo/tinta/atkinson`. The person may ask for colors and a font of their own, and you may choose them when the document reads better: `own/<sheet>/<headings>/<text>/<font>`, with the names `workspace_help` (`kind: "markdown"`, `topic: "properties"`) gives; quiet, never at random. No other name, and a document that has a design keeps it. A page copies its book's `design:` line, or writes none when the book has none; its tag is the book's. A page or a section writes no `tags:` nor `with_task:` line, and a section no `design:` either.
- A finding's title says what was seen, in the unit it was counted in: «212 líneas de fallo en el log», never «212 envíos perdidos» when nobody counted sendings.
- «Severidad» is the person's weighing of that finding, never yours: «nos tiene parados» is «alta». You set one only where the evidence itself shows data lost or a secret exposed: «crítica». Every other finding is «sin evaluar», however it looks to you. One already fixed keeps its level and adds «, corregido».
- «Método», «Vino de», «Decisiones y riesgos», the `> [!WARNING]` and the diagram are left out when the conversation holds none. The verdict, «Alcance», «Hallazgos» and «Historial» always stay, and «Historial» carries this pass, dated today.
- A second pass rewrites the verdict and the rows, keeps the title, and adds its line to «Historial» with the verdict it replaces.

### B. On the investigation's task

```markdown
![<The report's title>](tisty:doc/<id>)

El informe: veredicto, <n> hallazgos con su evidencia y lo que se propone.
```

When the report is a section, the card is the document's, `![<The document's title>](tisty:doc/<id>)`, and the line names it: «El informe, en § <what was examined>: veredicto, <n> hallazgos con su evidencia y lo que se propone.»

## A short example

The person, after an afternoon on it: «Deja el informe de la auditoría de subida de adjuntos a Drive. Los de más de 25 MB no suben y eso nos tiene parados, el log dice `413 Payload Too Large`. Los chicos suben bien. Probamos solo en Windows; no alcanzamos macOS. Habría que subirlos por partes.»

```markdown
# Subida de adjuntos a Drive

==Los adjuntos de más de 25 MB no suben a Drive.== El resto sube bien.

**Alcance:** la subida de adjuntos en Windows; macOS sin comprobar.

## Hallazgos

| Hallazgo | Severidad | Evidencia | Qué se propone |
| :-- | :-- | :-- | :-- |
| Un adjunto de más de 25 MB se rechaza | alta | log: `413 Payload Too Large` | Subida por partes |
| El mismo caso en macOS | sin evaluar | sin comprobar | Repetirlo en macOS |

## Historial

- **2026-12-01:** Primera pasada.
```

The investigation's parent had no document, so the report is its body. It stops their work, by their own word, so the first row is «alta». Nobody weighed the macOS case, named a method or took a decision: the cell says «sin evaluar» and those parts are left out. The one log line is whole in its cell, so no finding gets a section of its own.

Then: «Dejé [Subida de adjuntos a Drive](tisty://doc?id=…). Veredicto: lo de más de 25 MB no sube. Propongo: 1. registrar el bug del 413; 2. probarlo en macOS. ¿Cuáles creo?»

## Named failures

- **The unlinked notice.** Telling the person something was left in Tisty with no way to open it. The tell: a title with no link, or an id outside one.
- **The buried verdict.** The first line tells the steps you took. The tell: the answer is only in the last paragraph.
- **The copied secret.** A password went in because the evidence carried it. The tell: a quoted line with a value after `pass`, `key` or `token`.
- **The report in pieces.** A page where a section of the parent's document would do, or one report split across pages. The tell: the parent reads whole without it and nothing in it asks for an annex.

## Never

- Write a status or a periodic report.
- Create a task without the person's yes, but the report's parent when there is none.
- Claim what was not checked.
- Leave the report in a loose file or only in the chat.

## If Tisty's tools are missing

Say that Tisty is not connected to this agent and leave no file in its place. Tisty's help tells how with no network (F1, or Help in the sidebar, page "Agents and MCP", «Agentes y MCP»), and Tisty connects this agent in Settings › Agents. If every call is refused, the person opens Tisty's door again there.
