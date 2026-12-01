---
name: tisty-bug
description: 'Use only when the person asks to file or log a bug; never on your own, since a bug you come across is offered in one line first. It files the bug as a task, with the exact error, the steps and what was already tried, and never fixes it. Not for a report on many findings (tisty-report). Examples: "file this bug", "log this bug", «registra este bug», «anota este error».'
---

# Tisty bug

Files a bug the person asked you to log as one Tisty task someone can pick up cold: what fails, how to see it, what was already tried.
It files and never fixes: what you rescue from the conversation is the symptom in their words, the exact error and every try, and nothing you only suspect is written as certain.

## Read the conversation first

Before any write, read the whole conversation, not only its last message: the steps and the tries are scattered through it.

- Write in the language of what you write on: what you add to a document or a task that already exists goes in the language it is written in, and what you start new, like what you say in the chat, goes in the person's. The fixed words of the templates (headings, labels, table heads, set phrases) are shown in Spanish, some in English too: translate them into the language you are writing in. What you quote stays as it was said.
- A key, a token, a password or someone's personal data (an email, a phone number, an id number, an address) is written `[redacted]` in everything you leave in Tisty, also inside evidence quoted «as it appeared»: the rest of the line stays exact. A value given to a key, a token, a code or a password is one, however short or plain it looks. A name the person gave, and what is public on purpose (a version, a commit, a path), are kept.
- When you tell the person about a task or a document in Tisty, made, changed or only read, give each as a link to open it: the `link_for_the_person` its answer brought, as it came, `[Its title](tisty://task?id=…)`; when the answer brought none, build it from the id it gave, `[Its title](tisty://task?id=<id>)` or `[Its title](tisty://doc?id=<id>)`. Never a bare id, nor a title with no link.
- Keep the person's own words where they said it well: quoted, or marked with a pen.
- Write nothing they did not say: no number, owner, reason or date of something that happened is filled in. The one date you supply is today's, for the day you write a line: a history line, a dated row or note.
- When something this skill needs is missing, ask one question; never guess.
- Leave out the chatter, what was repeated, and what was dropped without teaching anything.
- You are done when the person can tell in one minute, without the chat, what fails, how to see it and what was already tried.

What to look for, for a bug:

| Look for | Keep it as | It is noise when |
| :-- | :-- | :-- |
| The symptom, as they saw it | The title and the line marked with a pen | It names a cause, not what one sees |
| The exact error lines | A code block under Evidence, as they appeared, column included | You retyped them from memory |
| The `file:line` it points at | Under Evidence | You guessed the place |
| The steps that led to it | A numbered list | A step nobody took |
| What was expected and what came | The «Esperado» and «Obtenido» lines | It repeats the symptom |
| What was already tried, and what each showed | «Ya probado», one line each; a cause a try ruled out is said there | A try with no result, or what «Desde» already says |
| Version or commit, system, data | Since and Environment: only what the person said or a log here showed | Nobody said it: «desconocido». Your own checkout's branch is not theirs |
| Whether it ever worked | Since, in their words: «en la 1.51.2 no pasaba» | You turned it into «after» yourself |
| The day it was seen | Seen: the day they named; today when it showed in this conversation | Neither: «desconocido» |
| A guess at the cause | Probable cause, as a hypothesis | It is said as fact without proof |
| Where it turned up: a task, a document | «Vino de», linked | A document that is only on the subject |

## Steps

1. **Wait for the ask.** A bug you came across on your own: say it in one line, «I found a bug: X. Shall I log it?», and wait. Several findings of one review are a report: offer `tisty-report` rather than a task each. Done when the person asked.
2. **Search first.** `workspace_search` the symptom's words and the error line; it covers the archive too when `scope` is left out.
   - Still open: file nothing. Add this sighting with `task_note` (`action: "add"`): what was seen this time, where, and the task it came from by title. Its description stays as it is. Tell the person in one line that it was already filed and what you added. Stop.
   - Closed: it is a regression. The new task's description names the closed one by its title, linked, and the day it closed. `source` and `again: true` go in only when this bug has an origin of its own that the closed one carried too; with none, neither, and the link is enough.
3. **File it.** One `task_create`:
   - title «Bug: what fails, where», the symptom and never the cause;
   - `for: "agent"`, the project's list and its tag, which `workspace_catch_up` names, and no `bug` tag;
   - `source` only for an origin of the bug's own, a URL or an error id, never the task it came from;
   - no `priority`: the severity goes in the description, and a priority only the person gives;
   - the four steps and the description of template A.
   Done when Tisty hands back its id.
4. **Link it back** to the task it came from, when there is one and it is open. `workspace_read` it first (`task`), then one `task_edit_steps` (`action: "set_state"`) whose `state` keeps what the state said, word for word:
   - when the bug blocks it, a new first line that opens with «Bloqueado:» in Spanish, «Blocked:» in any other language, says why and links the bug, and what the state said under it. Tisty reads a block only from that first line of the state, never from a note;
   - otherwise one line that links the bug, last;
   - on a task of the person's, a routine, one already said done, or when the state is refused, that line is a `task_note` instead (`action: "add"`), «Bloqueado:» or «Blocked:» first when it blocks. No note follows a state you just wrote;
   - a closed task takes no write: the bug's «Vino de» names it.
5. **Tell the person** the bug by its link and what it says in one line. Done.

## What it leaves

### A. The task

Title: `Bug: <what fails>, <where>`. Labels in **bold**, never headings; these are the Spanish ones. In English: Severity, Frequency, Since, Environment, Seen; Steps to reproduce; Expected, Got; Evidence; Already tried; Probable cause, and «What would confirm it»; Came from.

````markdown
==<What fails, in one line, in their words when they said it well.>==

> [!WARNING]
> <Only when it loses data, is a matter of security or blocks work: which one, in a line.>

**Severidad:** <crítica, alta, media, baja o «sin evaluar»>
**Frecuencia:** <siempre, a veces, una vez, the condition they named, or «desconocida»>
**Desde:** <version or commit, or «desconocido»>
**Entorno:** <system, device, data, or «desconocido»>
**Visto:** <the day it was seen, or «desconocido»>

**Pasos para reproducir**

1. <…>
2. <…>

**Esperado:** <…>
**Obtenido:** <…>

**Evidencia**

```text
<the error lines, exactly as they appeared>
```

`<file:line>`

:::details <The whole log>

```text
<the log, with [redacted] in place of any secret or personal data>
```

:::

**Ya probado**

- <What was tried>: <what it showed, and what that rules out>.

**Causa probable:** <a hypothesis, said as one>. Lo confirmaría: <the check that would>.

**Vino de:** [<its task>](tisty:task/<id>) · [<its document> › <heading>](tisty:doc/<id>#<heading>)
````

- It reads from top to bottom with no table: a label and its value on a line, one line under the other. The `> [!WARNING]` and the fold of the whole log are its only boxes, each only when it applies.
- The symptom is the first thing read: the `> [!WARNING]` comes after it, and is left out for any other bug.
- «Pasos para reproducir» says «No reproducido» as it is when nobody could.
- «Severidad» is what the person said. Else what the symptom itself shows: it loses data or is a matter of security, «crítica»; it blocks work, «alta»; it fails and there is a way around, «media»; it only looks wrong, «baja». When the conversation shows none of these, «sin evaluar».
- «Ya probado» and «Causa probable» are left out when the conversation holds none.
- Later sightings go in the journal, never in the «Visto» line.
- The `#<heading>` is the heading in lower case, a hyphen for each space. «Vino de» names a document only when the bug turned up in it; with no task or document behind it, it is left out.

Its steps, in this order: «Reproducirlo», «Hallar la causa», «Un test que falla antes y pasa después», «Arreglarlo» (Reproduce it, Find the cause, A test that fails before and passes after, Fix it).

### B. A GitHub issue, only when the person asks

Last in the description, folded, in plain Markdown inside a block fenced with four backticks, since it carries a code block of its own. Links go as plain words, and what was redacted stays redacted. The person publishes it; you publish nothing.

`````markdown
:::details Issue para GitHub

````markdown
<The same title, the steps, Expected / Got and the error lines, in plain Markdown.>
````

:::
`````

## A short example

The person, after an hour on it with you: «Registra este bug: al soltar un PDF en "Agregar una tarea" Tisty se cierra, siempre. Con un PNG funciona. En la 1.51.2 no pasaba. El log dice `thread 'main' panicked at attaching.rs:313`.»

````markdown
==Al soltar un PDF en «Agregar una tarea», Tisty se cierra.==

**Severidad:** sin evaluar
**Frecuencia:** siempre
**Desde:** en la 1.51.2 no pasaba
**Entorno:** desconocido
**Visto:** 2026-12-01

**Pasos para reproducir**

1. Soltar un PDF en «Agregar una tarea».

**Esperado:** se adjunta, como un PNG
**Obtenido:** Tisty se cierra

**Evidencia**

```text
thread 'main' panicked at attaching.rs:313
```

`attaching.rs:313`

**Ya probado**

- Con un PNG: funciona.
````

It showed in this conversation, so «Visto» is today. Nobody weighed it, said what it blocks, named the system or guessed a cause: the lines say so, «Desde» keeps their words, and the warning and «Causa probable» are left out.

Then: «Registré [Bug: Tisty se cierra al soltar un PDF en Agregar una tarea](tisty://task?id=…). No lo arreglé; dime si lo tomo.»

## Named failures

- **The unlinked notice.** Telling the person something was left in Tisty with no way to open it. The tell: a title with no link, or an id outside one.
- **The extra box.** A table, a callout or a fold where a line was enough. The tell: a table that compares nothing, or a box whose content fits in a line.
- **The cause as the title.** «Bug: falta un null check». The tell: a fix could be read from the title.
- **The second copy.** It was already filed. The tell: you skipped step 2.
- **The certain guess.** A cause written as fact. The tell: no «quizá» and no check that would confirm it.
- **The retold error.** «It crashed with some panic». The tell: no code block with the lines as they appeared.
- **The leaked log.** A token or an email went in whole. The tell: a long string in the log you did not read.
- **The borrowed fact.** A branch, a system or a «since» nobody said. The tell: you read it off your own machine.
- **The fix slipped in.** You started changing code while filing. The tell: a diff in the same turn.

## Never

- Fix it without being asked, nor resolve or close it.
- Turn its severity into `priority`.
- File a bug that already exists.
- Take the cause for certain.
- Write a secret or personal data from a log.
- Publish anything outside Tisty, nor leave the bug in a loose file or only in the chat.

## If Tisty's tools are missing

Say that Tisty is not connected to this agent and leave no file in its place. Tisty's help tells how with no network (F1, or Help in the sidebar, page "Agents and MCP", «Agentes y MCP»), and Tisty connects this agent in Settings › Agents. If every call is refused, the person opens Tisty's door again there.
