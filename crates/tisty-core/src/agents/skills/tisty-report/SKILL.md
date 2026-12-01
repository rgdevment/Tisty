---
name: tisty-report
description: 'Use only when the person explicitly asks to write up the report of something already audited, investigated or gone wrong. It leaves a document anyone can read, with each finding and its evidence as it appeared. Not for «report back», a bug to file (tisty-bug), nor a status or periodic report. Examples: "write up the report", "write up the audit findings", «deja el informe», «escribe el informe de la auditoría».'
---

# Tisty report

Leaves the findings of an audit, an investigation or an incident as one Tisty document another person can read in a minute: the verdict, each finding with its evidence, what is proposed and what was not checked.
The work itself stays on its task; the report is what outlasts it, one per thing examined, written because the person asked, and it claims nothing nobody checked.

## Read the conversation first

Before any write, read the whole conversation, not only its last message: the findings and their proof are scattered through the work.

- Write everything you leave in Tisty in the person's language, and quote what you rescue as it was said; the section names in the templates are shown in English and Spanish: use the person's.
- Keep the person's own words where they said it well: quoted, or marked with a pen.
- Write nothing they did not say. No date, number, owner or reason is filled in.
- When something this skill needs is missing, ask one question; never guess.
- Leave out the chatter, what was repeated, and what was dropped without teaching anything.
- You are done when the person can tell in one minute, without the chat, what the verdict is, what backs it and what comes next.

What to look for, for a report:

| Look for | Keep it as | It is noise when |
| :-- | :-- | :-- |
| What was examined, and the question it answers | The title and «Alcance» | It is the whole project |
| How: what was read, run or measured | «Método», one line | It lists every command |
| Each finding | A row of «Hallazgos», the most severe first | Two rows say the same |
| Its evidence, as it appeared: `file:line`, a command and what it printed, a number | The Evidence cell, and the line whole in its `:::details` | You retold it in your words |
| How severe, and why | The Severity cell | Nobody weighed it |
| What the person said matters | The verdict, in their words | — |
| A decision taken on the way, and its why | «Decisiones y riesgos» | It was only one option |
| What was ruled out, and why | «Decisiones y riesgos» | It taught nothing |
| What was not checked, or could not be | Said as not checked, in its row or under «Alcance» | — |
| The risk that would stop the work | The `> [!WARNING]` | It is a worry with no sign |

Write only from this conversation and what Tisty holds: never read other agents' transcripts, logs or session files, nor anything outside Tisty, to fill it.

## Steps

1. **Wait for the ask.** Only a report the person asked for, once the work has its findings. «Report back» is an answer in the chat, and a single bug is `tisty-bug`. Done when they asked.
2. **Search first.** `workspace_search` for a report on the same thing; it covers the archive too when `scope` is left out. One exists: update it in place with `doc_edit`, its old verdict moved to «Historia» with the day it held; never a second report.
3. **Write it** in the shape of template A, titled by what was examined and never by a date, with a word that says what it is: «Auditoría: sincronización de adjuntos», «Incidente: cierre al abrir el Diario».
   - As a page of the document on what was examined, when there is one (not the project's whole design): `doc_create` with `page_of` that document, or of its book when the document is itself a page. Its card lands at the end of that document; with `doc_edit` (`mode: "patch"`) put one line under the card saying what the report holds.
   - When no document covers the subject: a document of its own, `doc_create` in the subject's folder, with the project's one tag in a properties block that opens `body`.
   Done when Tisty hands back its id.
4. **Link it both ways.** The report names the investigation's task and each task and document it leans on. That task, when there is one and it is open, takes a `task_note` with the report's card alone in its paragraph and a line saying what the report holds (template B).
   - When it is an agent's and its steps are done, `task_resolve` it (`outcome: "done"`) with the report as its proof.
   - One already said done, or the person's, is not resolved. With no task, none is made for it; a closed one is only named.
5. **Propose the follow-ups**, numbered, each with what it would do, and wait. Create only what the person picks: a bug as `tisty-bug` does, the rest as one task each. Each one created is linked in the row of its finding.
6. **Tell the person** the report by its title, its verdict in a line, and the follow-ups to pick from. Done.

## What it leaves

### A. The report

Headings from the findings down, in the person's language; these are the Spanish ones. In English: Audit, Scope, Method, Came from; Findings, with Finding, Severity, Evidence, What is proposed; Decisions and risks; History. A pointer to a section, «§ Hallazgos», uses the heading as the document writes it.

````markdown
---
tags: [<the project's one tag, when it is a document of its own>]
---
# Auditoría: <what was examined>

==<The verdict, in one line, in their words when they said it well.>== <What follows from it, in one line.>

**Alcance:** <what was examined, and what was left out or not checked>.

**Método:** <what was read, run or measured>.

Vino de: [<the investigation's task>](tisty:task/<id>).

## Hallazgos

| Hallazgo | Severidad | Evidencia | Qué se propone |
| :-- | :-- | :-- | :-- |
| <The most severe first> | <crítica, alta, media, baja o «sin evaluar»> | `<file:line>` | <…> |
| <…> | <…> | `<command>` printed «<…>» | <…> |
| <One nobody could prove> | <…> | sin comprobar | <How to check it> |

:::details <The first finding, titled as its row>

<What was seen, how, and what it means.>

```text
<the evidence, exactly as it appeared>
```

:::

```mermaid
flowchart LR
  A[<only when a flow is easier seen than told>] --> B[<…>]
```

## Decisiones y riesgos

- **<YYYY-MM-DD>:** <what was decided, and why>.
- <What was ruled out, and why>.

> [!WARNING]
> <The risk that stops the work, and its sign.>

## Historia

- **<YYYY-MM-DD>:** <this pass: what changed>. Veredicto: <the verdict it replaces, or «primero» (first)>.
````

- Each finding gets its `:::details`, folded, under the table. The diagram goes only where a flow is easier seen than told.
- «Método», «Vino de», «Decisiones y riesgos», the `> [!WARNING]` and the diagram are left out when the conversation holds none. The verdict, «Alcance», «Hallazgos» and «Historia» always stay, and «Historia» carries this pass.
- A page of a book takes no `tags:` block; the book carries the tag.
- A second pass rewrites the verdict and the rows, and adds its line to «Historia» with the verdict it replaces.

### B. On the investigation's task

```markdown
![Auditoría: <what was examined>](tisty:doc/<id>)

El informe: veredicto, <n> hallazgos con su evidencia y lo que se propone.
```

## A short example

The person, after an afternoon on it: «Deja el informe de la auditoría de subida de adjuntos a Drive. Es grave: los de más de 25 MB no suben, el log dice `413 Payload Too Large`. Los chicos suben bien. Probamos solo en Windows; no alcanzamos macOS. Habría que subirlos por partes.»

```markdown
# Auditoría: subida de adjuntos a Drive

==Los adjuntos de más de 25 MB no suben a Drive.== El resto sube bien.

**Alcance:** la subida de adjuntos en Windows; macOS sin comprobar.

## Hallazgos

| Hallazgo | Severidad | Evidencia | Qué se propone |
| :-- | :-- | :-- | :-- |
| Un adjunto de más de 25 MB se rechaza | alta | log: `413 Payload Too Large` | Subida por partes |
| El mismo caso en macOS | sin evaluar | sin comprobar | Repetirlo en macOS |

## Historia

- **2026-12-01:** primera pasada. Veredicto: primero.
```

Nobody weighed the macOS case, named a method or took a decision: the cell says «sin evaluar» and those parts are left out. The `:::details` of each finding are not shown here.

Then: «Dejé "Auditoría: subida de adjuntos a Drive". Veredicto: lo de más de 25 MB no sube. Propongo: 1. registrar el bug del 413; 2. probarlo en macOS. ¿Cuáles creo?»

## Named failures

- **The buried verdict.** The first line tells the steps you took. The tell: the answer is only in the last paragraph.
- **The retold evidence.** «The test failed» instead of what it printed. The tell: an Evidence cell with no code and no number.
- **The claim without proof.** Something reads as checked that nobody checked. The tell: you cannot point to where in the conversation it was seen.
- **The dated title.** «Informe del 1 de diciembre». The tell: two passes would need two documents.
- **The eager follow-ups.** Tasks filed before the person picked. The tell: a task created in the same turn as the report.

## Never

- Write a status or a periodic report.
- Create a task without the person's yes.
- Title it by a date.
- Read other agents' transcripts or anything outside Tisty to fill it.
- Claim what was not checked.
- Leave the report in a loose file or only in the chat.

## If Tisty's tools are missing

Say that Tisty is not connected to this agent and leave no file in its place. Tisty's help tells how with no network (F1, or Help in the sidebar, page "Agents and MCP", «Agentes y MCP»), the same page as <https://www.tisty.app/docs/agents-and-mcp/>, and Tisty connects this agent in Settings › Agents. If every call is refused, the person opens Tisty's door again there.
