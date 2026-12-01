---
name: tisty-handoff
description: 'Use when the person asks to leave work ready for another session or agent, and before you stop or compact a long session. Not for a day''s account (tisty-daily) nor for where things stand. Examples: "leave it ready", "hand this over", «déjalo listo», «pásaselo a otra sesión».'
---

# Tisty handoff

Leaves the work so a session that knows nothing can go on from it: the task's state, the notes that change something, and the decisions that outlast the task in the document on its subject.
It points at what exists and never copies it.

## Read the conversation first

Before any write, read the whole conversation, not only its last hour: the reason for a choice is often far back.

- Write everything you leave in Tisty in the person's language, and quote what you rescue as it was said; the section names in the templates are shown in English and Spanish: use the person's.
- Keep the person's own words where they said it well.
- Write nothing that did not happen. No estimate, promise or cause is filled in.
- When you cannot tell which task this is, or whether something was decided, ask one question; never guess.
- Leave out the story of the session, errors already solved and what is already written elsewhere.
- You are done when the next agent can act from the first line of the state, and the person can tell in one minute what is done, what is left and what comes next.

What to look for, for a handoff:

| Look for | Where it goes | It is noise when |
| :-- | :-- | :-- |
| Where it stands and the very next action | The state's first line | It needs two sentences: it is not one action yet |
| What holds now, with branch, commit and test result | `Done:` | It was undone later in the session |
| What is still to do | `Left:`, and the unticked steps | It is already a step: do not say it twice |
| A decision, and why | A `task_note`; one line under `Decided:` | It is already in a note or a document: point at it |
| What was tried and failed, and why | A `task_note`; `Ruled out:` | It failed for a typo: nobody will try it again |
| What blocks it | The first line, opening «Blocked:» | It was unblocked |
| What the next agent must read before acting | `Read:`, by exact title and heading | It is nice to know, not needed for the next step |
| A decision that will matter after this task closes | The document on its subject | It only matters to this task |
| Keys, passwords, tokens, personal data | Nowhere | — |

## Steps

1. **Find the task.** `workspace_read` the task you are on; when it is not plain which, `workspace_search`, and ask the person if several fit.
2. **Note what changes something.** `task_note` (`action: "add"`), one per decision, thing ruled out or block, each with its why. When it undoes an agent's earlier note, name that note in `replaces`. Notes go before the state, so the state stays the newest word on the task.
3. **Write the state.** Leave it in one `task_edit_steps` (`action: "tick"` or `"set_state"`): the steps you finished, if any, and `state` with what is done, what is left and the decisions in force. Write that `state` whole over the last, in the shape of template A; `"set_state"` is for when no step was finished.
4. **Make it a brief.** Work for another session is a brief in a task: the one you are on when it is that work; else `task_create` with `for: "agent"` in its list, with what to read first, its steps and what done looks like (template B).
5. **Resolve it when it is done.** If every step is ticked and the work holds, `task_resolve` (`outcome: "done"`) with the proof: branch, commit, how you checked.
6. **Keep the lasting decisions.** A decision that outlasts the task goes in the document on its subject with `doc_edit` (`mode: "patch"`): dated, with its why, under the heading it belongs to. When the project has a plan, it is a row of «Decisiones · X» first and then its line in the design document. One it replaces is struck through with the day it fell, never erased. With no document on the subject, keep it in the state and tell the person, rather than starting one.
7. **Tell the person** in a few lines what you left, by title, and end with the line to paste in the other session (template C). Change nothing else.

## What it leaves

### A. The state

Plain lines, one key each, about 800 characters in all. Only the first line shows on the task's card and in `workspace_catch_up`, cut at 200 characters. Labels go in the person's language; these are the Spanish ones.

```markdown
Ahora: <where it stands, a few words> · Sigue: <the next step, one action>
Hecho: <what holds now>; rama `<branch>`, commit `<hash>`; <the check and its result>
Falta: <what is still to do>
Decidido: <a decision in force, one line>; nota del <YYYY-MM-DD>
Descartado: <what was tried>, <why not>
Leer: "<Document title>" § <heading>, <when to follow it: antes de …>
```

English labels: `Now:` · `Next:`, `Done:`, `Left:`, `Decided:`, `Ruled out:`, `Read:`. A blocked task opens its first line with «Blocked:», «Bloqueada:» or «Bloqueado:» and why: that is how Tisty tells it is blocked. Order the lines as the next agent needs them and drop a key with nothing to say. When the person named a next step other than the first unticked one, theirs is `Next:`, and `Left:` names the step that waits and that they said so; the steps are neither reordered nor ticked to match. A document is named by its exact title in quotes, which Tisty links.

### B. A brief for another agent, when a new task is needed

| Field | Value |
| :-- | :-- |
| `title` | what is to be done, one line |
| `for` | `agent` |
| `list` | the list of the work it belongs to |
| `tags` | the project's one tag |
| `part_of` | its parent, when it has one |

```markdown
<What it is, in one line.>
Lee primero "<Document title>" § <heading>.
Está hecha cuando <the check that proves it>.
```

```markdown
- [ ] `<a command>` <and what it prints>
- [ ] El test `<name>` pasa
- [ ] <What one sees or gets when it is done, in their words>
```

### C. The line to paste

The one place an id goes, since the other session needs it to find the task in one call.

```text
Retoma la tarea de Tisty "<its title>", de la lista <its list>, id <task id>: léela con workspace_read y sigue desde su estado.
```

## A short example

After a long session on «Etapa 1 · Inventario y escaneo», the note:

```markdown
Descartado: escanear con `BarcodeDetector`. El Safari del iPhone no lo trae y dos de los cuatro teléfonos son iPhone. Se escanea con ZXing.
```

And the state:

```markdown
Ahora: escaneo y movimientos andan, 3 de 5 pasos · Sigue: hacer pasar el test `cola-offline`
Hecho: API de movimientos; rama `feat/inventario`, commit `a41c9e2`; `npm test` pasa 18 de 20
Falta: la cola sin señal y el alta sin código
Decidido: se escanea con ZXing; nota del 2026-11-12
Leer: "Despensa: diseño" § Arquitectura, antes de tocar la cola
```

## Named failures

- **The diary.** The state tells the session in order. The tell: «first», «then», «after that».
- **The copy.** A passage of a document or a note pasted into the state. The tell: the state is past 800 characters.
- **The vague next.** «Continue the work», «keep going». The tell: the next step has no object.
- **The lost why.** A decision with no reason. The tell: `Decided:` with no note or document behind it.
- **The stale state.** Something undone later still reads as done. The tell: `Done:` and `Left:` name the same thing.
- **The loose file.** A handoff written to disk. The tell: you are about to create a `.md`.

## Never

- Write the handoff in a loose file, or only in the chat.
- Put a key, a password, a token or personal data in a note or a state.
- Tick a step you did not finish, or resolve a task with a step open.
- Start a document to hold one decision.
- Change the person's own headings or opening lines.
- Name anything by its id, except in the line to paste.

## If Tisty's tools are missing

Say so to the person and leave no file with the handoff in their place. Tisty's help tells how with no network (F1, or Help in the sidebar, page "Agents and MCP", «Agentes y MCP»), the same page as <https://www.tisty.app/docs/agents-and-mcp/>, and Tisty connects this agent in Settings › Agents. If every call is refused, the person opens Tisty's door again there.
