---
name: tisty-daily
description: 'Use when the person asks what was done today or to close the day. Not for what is pending, late or where things stand. Examples: "what did I do today?", "wrap up the day", «¿qué hice hoy?», «cierra el día».'
---

# Tisty daily

Gives a short account of the day, read from what Tisty saw move and from this conversation: what was closed, what advanced and what was decided.
It only reads; it writes in the diary only when the person asks.

## Read the conversation first

Read the whole of this conversation as well as Tisty: part of the day happened here.

- Write everything you leave in Tisty in the person's language, and quote what you rescue as it was said; the section names in the templates are shown in English and Spanish: use the person's.
- Keep the person's own words where they said it well.
- Say nothing Tisty or this conversation does not show. No progress is rounded up.
- When the day is partly out of sight, say from when the account runs; never guess the rest.
- Leave out reads, searches and steps along the way.
- You are done when the person can tell in one minute what they closed, what advanced and what was decided today.

What to look for, for a day:

| Look for | Say it as | It is noise when |
| :-- | :-- | :-- |
| What was closed today | «cerrado:» and its title, first | It was closed another day |
| What advanced | Its title and the number that says how far: «3 de 5 pasos» | Only read or opened |
| A decision made today | Its name, and where it was written | It is already in yesterday's notes |
| Something ruled out or blocked | One clause, with the why | — |
| What this conversation did and Tisty did not see | Added to its project's line | It left nothing behind |

## Steps

1. **Read the day.** `workspace_catch_up` without `since`, then again with `since` set to the `since` it handed back: the same stretch, this time with what you and your other sessions moved. If this session already called it, use the `since` that answer gave. When it says it shows only the first that moved, ask again as it says.
2. **Keep today.** Keep what moved today, by today's date. `workspace_read` each of those tasks, by `task`, for its notes and ticks of today.
3. **Add this conversation.** What was decided or done here today and belongs to one of those projects.
4. **Say from when.** The account starts where `since` starts, not at midnight. When that is later today, open with it: «Desde las 10:40». `since` comes in UTC: say it in the person's local time, and when you cannot tell their zone, say the hour with «UTC».
5. **Answer in the chat** (template A). One line per project, six at most; with more, a last line says how many are left out.
6. **Only when they ask, keep it in the diary** (template B): one `doc_edit` (`mode: "append"`) on the diary. When no diary turns up it is shut to agents or not begun: say so, and that they open it from Tisty's window.

## What it leaves

### A. The answer in the chat

No heading and no table. The project is the project's one tag, else its list. Each task and document goes by its title, never by its id.

```markdown
<Desde las HH:MM de hoy:>

**<Project>**: cerrado <title>; avanzó <title>, <how far>; se decidió <what>, en <title>.
**<Project>**: cerrado <title>.

<What is out of sight, in one line, when the account starts late.>
```

### B. The diary entry, only when asked

The same lines as a list, one item per project, each task and document a link in the sentence. No heading: Tisty writes the day's and the minute.

```markdown
- **<Project>**: cerrada [<title>](tisty:task/<id>); avanzó [<title>](tisty:task/<id>), <how far>, y [<title>](tisty:doc/<id>) sumó <what>.
- **<Project>**: cerrada [<title>](tisty:task/<id>).
```

## A short example

The person, at 19:40: «¿Qué hice hoy?»

```markdown
Desde las 09:10 de hoy:

**Despensa**: cerrado «Despensa: lo que te toca»; avanzó «Etapa 1 · Inventario y escaneo», con 3 de 5 pasos; se decidió escanear con ZXing, en «Despensa: diseño».
**Casa**: cerrado «Pagar las contribuciones de noviembre»; en «Cotizar el arreglo de la gotera» llegó la segunda cotización.

Lo de antes de las 09:10 no lo veo.
```

## Named failures

- **The log.** Every read, search and tick listed. The tell: more than one line for a project.
- **The rounded day.** «Almost done» where Tisty says 3 of 5. The tell: an adverb where a number exists.
- **The midnight guess.** An account of the morning when `since` starts at noon. The tell: no «desde» line.
- **The forecast.** What is left or what comes tomorrow. The tell: a future tense; that is a catch-up, `workspace_guide` (`kind: "rules"`, `topic: "catch-up"`).
- **The uninvited entry.** A diary write nobody asked for. The tell: step 6 ran on your own.

## Never

- Write anything unless the person asks for the diary.
- Read other agents' transcripts, logs or session files, or anything outside Tisty and this conversation.
- Name a task or a document by its id.
- Add a heading to the diary, or start a diary: `diary: on` is the person's to write.
- Answer from memory when Tisty's tools are missing.

## If Tisty's tools are missing

Say that Tisty is not connected to this agent, and do not answer from memory. Tisty's help tells how with no network (F1, or Help in the sidebar, page "Agents and MCP", «Agentes y MCP»), the same page as <https://www.tisty.app/docs/agents-and-mcp/>, and Tisty connects this agent in Settings › Agents. If every call is refused, the person opens Tisty's door again there.
