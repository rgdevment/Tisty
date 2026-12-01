---
name: tisty-consolidate
description: 'Use only when the person names this skill (tisty-consolidate) and a document; never on your own, and not for «tidy up» or «clean this». It diagnoses that one document, waits for their word, then puts it back in order; nothing is deleted. Examples: "/tisty-consolidate Project notes", "run tisty-consolidate on the design doc", «/tisty-consolidate Despensa: diseño», «usa tisty-consolidate en el documento de diseño».'
disable-model-invocation: true
---

# Tisty consolidate

Puts one document that grew by sessions back in order: a diagnosis first, the person's word, then one write that folds it into a shape they can read in a minute.
It keeps everything the document said that still holds, and deletes nothing.

## Read the document first

This skill reads a document rather than a chat, with the same care, and reads this conversation for what the person said about it.

- Write everything you leave in Tisty in the person's language, and quote what you rescue as it was said; the section names in the templates are shown in English and Spanish: use the person's.
- Keep the document's own words: reorder and fold, never rephrase what the person wrote. The document stays in the language it is written in, whatever the line above says: the headings this pass adds and its «Historial» line are written in that language too. Only the diagnosis and what you say in the chat go in the person's language.
- Add no claim, number or decision the document did not have.
- When a fact is only read and Tisty cannot confirm it, keep it marked unconfirmed, with the date the document gives it and none when it gives none, and ask.
- Leave out of the body only what moved somewhere else first, by name.
- You are done when the person can tell in one minute what holds today, what was decided and what moved where.

What to look for, in the document and its pages:

| Look for | What you propose | It is not a problem when |
| :-- | :-- | :-- |
| A line that Tisty contradicts (a task said open that is closed) | Put it right, from Tisty's state | The text is history, under a date |
| A heading twice (`repeated`) | One section, the newer content on top | They are two different matters |
| Sections or pages named after a session or a date | Their content to the section it belongs to | It is a log or minutes kept by date on purpose |
| A page of a few lines | Fold it into the body; mark the page `moved` | It is a real annex: a runbook, a contract |
| Decisions scattered in prose | One dated list; a replaced one struck | — |
| Something to do, lost in the text | A note or step on its open task | Its task is closed: it goes to the history |
| Links that lead nowhere (`dead`) | Take out, named in the history | — |
| A document titled like this one (`alike`) | Name it and ask, one question of its own | The titles are alike and the subjects are not |
| Long detail seldom read that still holds | Fold in `:::details` | It is what the document is for |

## Steps

1. **Check it is yours to compact.** With no document named, ask which; with several alike, ask. A task's page, the diary, the Ideas sheet, a document in AGENTS and a log kept by date are left as they are: say so and stop. A plan's index and its four pages (Decisions, Open questions, Options, Notes) keep their shape and their tables: you compact inside each page, never merge them.
2. **Read it all.** Its card (`workspace_read`, `view: "card"`), then every page you will touch. A page you did not read is left as it is, and you say so.
3. **Give the diagnosis and wait.** Numbered, changing nothing (template A): what is stale, doubled or out of place, what `repeated`, `alike`, `dead` and `mislabeled` say, what you would move where, and what you would leave. Do only the numbers they agree to.
4. **Move before you fold.** What leaves the body goes first to where it belongs (`doc_edit` with `mode: "append"`, or `task_note`), and only then is its page marked: `doc_annotate` (`action: "flag"`), `moved` with `instead`, one call per reason and destination.
5. **Compact in one write.** `doc_edit` (`mode: "compact"`, `person_asked: true`), whole, in the shape of template B, made with what the document already says.
6. **Say what moved where,** by title, the size before and after, and how to undo it: one click in Tisty's window, or asking you to restore it. Until they keep or undo it, the document takes no other write from you.

## What it leaves

### A. The diagnosis, in the chat

```markdown
Leí «<title>» y sus <n> páginas. Esto veo y esto haría:

1. **Viejo:** <what, and what Tisty says instead>.
2. **Doblado:** <what is twice, and which stays>.
3. **Fuera de lugar:** <what, and where it would go>.
4. **Página «<title>»:** <what moves where; marked as moved, not deleted>.
5. **Enlace muerto:** <which; named in the history>.
6. **Sin confirmar:** <the fact you only read>. ¿Sigue siendo así?

Se queda como está: <what you leave, and why>. ¿Hago del 1 al 6?
```

### B. The compacted document

It keeps the headings the document had; these six parts are the order they come in. A heading this pass adds goes in the document's language; these are the Spanish ones.

````markdown
---
tags: [<the tag it had>]
---
# <Title, unchanged>

<What it is, in one line.>
**<What holds today, as Tisty confirms it.>**
==<Its one sentence to remember, when it had one.>==

## <A heading named for what it holds>

<One-line paragraphs.>

| <What compares> | <…> | <…> |
| :-- | :-- | :-- |
| <…> | <…> | <…> |

```mermaid
flowchart LR
  A[<a flow the text told step by step>] --> B[<…>]
```

:::details <Long, seldom read, still true>

<…>

:::

## Decisiones vigentes

- <YYYY-MM-DD> · <A decision, one line, with its why.>
- ~~<YYYY-MM-DD> · <A replaced one.>~~ Cayó el <YYYY-MM-DD>.

## Páginas

![<Page title>](tisty:doc/<id>)

<One line saying what it holds.>

## Historial

- <YYYY-MM-DD> · <One line per change worth knowing.>
- <Today> · Compactado a pedido de <the person>. <What moved where, by title; every link and file taken out, by name.>
````

The task and document cards it had stay where they were. «Decisiones vigentes», «Páginas» and «Historial» are the only headings this pass may add, and «Historial» always carries this pass. A part with nothing to hold is left out: no front matter for a document that had no tag, no «Páginas» for one with no pages. The whole comes out shorter; when it does not, say why.

## A short example

The diagnosis:

```markdown
1. **Viejo:** el resumen dice que la etapa 1 está abierta; en Tisty está cerrada desde el 2026-11-16.
2. **Doblado:** «Arquitectura» está dos veces; el segundo diagrama reemplaza al primero.
3. **Sin confirmar:** «la lista se arma en 40 ms». ¿Sigue siendo así?
```

The person: «Dale con todo. Lo de los 40 ms no lo he medido de nuevo.» The fact stays, as it was told:

```markdown
Dato del 2026-11-18, sin confirmar: «la lista se arma en 40 ms». No se ha vuelto a medir.
```

And the history names the pass:

```markdown
- 2026-12-01 · Compactado a pedido de Mario. «Sesión 2026-11-14» pasó a Arquitectura; la página «Notas de la sesión 14-11» pasó a Decisiones vigentes y quedó marcada como movida; se quitó el enlace a «Pruebas con boletas».
```

## Named failures

- **The rewrite.** The person's sentences came back as yours. The tell: a paragraph you cannot find in the old body.
- **The silent cut.** Something left the body and is nowhere. The tell: the history does not name it.
- **The fresh fact.** An old number stated as true today. The tell: no «sin confirmar» beside it.
- **The eager pass.** Writing before their word, or beyond the numbers they agreed to. The tell: a change with no number in the diagnosis.
- **The flattened plan.** A plan's pages merged or its Decisions table turned into a list. The tell: fewer pages than before in a plan.
- **The reorder.** Nothing folded, only moved. The tell: the size did not change; that is a plain rewrite, not a compaction.

## Never

- Start without the person naming this skill and a document.
- Change anything before they answer the diagnosis.
- Delete: what leaves is moved and marked, and the person decides.
- Touch the diary, the Ideas sheet, a document in AGENTS, a task's page or a dated log.
- Write on the document again until they keep or undo the compaction.

## If Tisty's tools are missing

Say that Tisty is not connected to this agent and leave no file in its place. Tisty's help tells how with no network (F1, or Help in the sidebar, page "Agents and MCP", «Agentes y MCP»), the same page as <https://www.tisty.app/docs/agents-and-mcp/>, and Tisty connects this agent in Settings › Agents. If every call is refused, the person opens Tisty's door again there.
