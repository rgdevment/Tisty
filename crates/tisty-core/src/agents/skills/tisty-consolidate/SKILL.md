---
name: tisty-consolidate
description: 'Use only when the person names this skill (tisty-consolidate) and a document; never on your own, and not for «tidy up» or «clean this». It diagnoses that one document, waits for their word, then puts it back in order; nothing is deleted. Examples: "/tisty-consolidate Project notes", "run tisty-consolidate on the design doc", «/tisty-consolidate Despensa: diseño», «usa tisty-consolidate en el documento de diseño».'
disable-model-invocation: true
---

# Tisty consolidate

Puts one document that grew by sessions back in order: a diagnosis first, the person's word, then one write that folds it into a shape they can read in a minute.
It keeps everything the document said that still holds, and takes out only filler it names.

## Read the document first

Here you read a document, and this conversation for what the person said about it.

- Write in the language of what you write on: what you add to a document or a task that already exists goes in the language it is written in, and what you start new, like what you say in the chat, goes in the person's. The fixed words of the templates (headings, labels, table heads, set phrases) are shown in Spanish, some in English too: translate them into the language you are writing in. What you quote stays as it was said.
- A key, a token, a password or someone's personal data (an email, a phone number, an id number, an address) is written `[redacted]` in everything you leave in Tisty, also inside evidence quoted «as it appeared»: the rest of the line stays exact. A value given to a key, a token, a code or a password is one, however short or plain it looks. A name the person gave, and what is public on purpose (a version, a commit, a path), are kept.
- When you tell the person about a task or a document in Tisty, made, changed or only read, give each as a link to open it: the `link_for_the_person` its answer brought, as it came, `[Its title](tisty://task?id=…)`; when the answer brought none, build it from the id it gave, `[Its title](tisty://task?id=<id>)` or `[Its title](tisty://doc?id=<id>)`. Never a bare id, nor a title with no link.
- Here the headings this pass adds, its fixed phrases and its «Historial» line go in the document's language; the diagnosis and the chat, in the person's.
- Keep the document's own words: reorder, fold and cut, never rephrase a claim. Filler may be cut: a sentence that carries no fact, decision or reason («esto lo dije yo y quedó claro»), one that says again what another line says, or a lead-in that only announced a patch («Actualización del diseño:») once its content sits in its section. The diagnosis and the history count it.
- Add no claim, number or decision the document did not have. Two fixed phrases are yours, each in Spanish or its equivalent in the language being written: «Según Tisty: "<task>" se cerró el <date>.» where Tisty corrects a line, and «Sin confirmar (dato del <date>): …» for a fact only read, «(sin fecha en el documento)» when it gives none. In English: «According to Tisty: "<task>" was closed on <date>.», «Unconfirmed (as of <date>): …», «(no date in the document)». Ask about that fact too.
- A secret the document already carries has its number in the diagnosis: where, never its value. Agreed, the body writes it `[redacted]` and the history says so; not agreed, you do not compact.
- Leave out of the body only what moved somewhere else first, by name, and the filler the history counts.
- You are done when the person can tell in one minute what holds today, what was decided and what moved where.

What to look for, in the document and its pages:

| Look for | What you propose | It is not a problem when |
| :-- | :-- | :-- |
| A line that Tisty contradicts (a task said open that is closed) | Put it right, with the fixed phrase | The text is history, under a date |
| A heading twice (`repeated`) | One section, the newer content on top | They are two different matters |
| A section another one replaces | Fold it under «Versiones anteriores», at the end, in `:::details <its heading> · <its date, or «sin fecha»>` | It says the same word for word: take it out, named in the history |
| Sections or pages named after a session or a date | Their content to the section it belongs to | It is a log or minutes kept by date on purpose |
| A page of a few lines | Fold it into the body; mark the page `moved` | It is a real annex: a runbook, a contract |
| A page's card that shows another name than the page's title (`mislabeled`) | Write that card line again with the title | — |
| Decisions scattered in prose | One dated list; a replaced one struck | — |
| Something to do, lost in the text | A note on its open task | Its task is closed: it leaves, named in the history in a few words. No open task is plainly its own: it stays, in a list «Pendientes sueltos» |
| Links that lead nowhere (`dead`) | Take out, named in the history | — |
| A document titled like this one (`alike`) | Name it and ask, one question of its own | The titles are alike and the subjects are not |
| Filler and sentences said twice | Cut, counted, one quoted as a sample | It holds a fact, a reason or how a decision was reached |
| Long detail seldom read that still holds | Fold in `:::details`, when it is past a screen | It is what the document is for, or it is short |
| A box around what a sentence says: a table that compares nothing, a callout or a fold of a line or two, a footnote | The same words as a sentence or a plain list, the box gone | It compares several things on several counts, or it truly must not be missed |

## Steps

1. **Check it is yours to compact.** With no document named, ask which; with several alike, ask. A task's page, the diary, the Ideas sheet, a document in AGENTS and a log kept by date are left as they are: say so and stop. A definition («X: definición») keeps its TL;DR, its sections of prose, its Open questions and its Notes: you compact inside each. An older one that has a Decisions table keeps it, never as a list, and one without it gains none. An older one kept as an index and four pages stays in pages, and is gathered into one document only when the diagnosis proposed it and the person agreed to that number.
2. **Read it all.** Its card first (`workspace_read`, `doc`, `view: "card"`): the outline, its `print`, its `chars` and `lines`, and what `repeated`, `alike`, `dead` and `mislabeled` say. Then its content and every page you will touch. A page you did not read is left as it is, and you say so.
3. **Give the diagnosis and wait.** Numbered, changing nothing (template A): what is stale, doubled, replaced, out of place or filler, what you would move where and leave. The question about a document alike goes apart, after the list: «¿Hago del 1 al N?» does not cover it. Do only the numbers they agree to.
4. **Move before you fold.** What leaves the body goes first to where it belongs (`doc_edit` with `doc`, `mode: "append"` and `content`, or `task_note`), and only then is its page marked: `doc_annotate` (`action: "flag"`), `moved` with `instead`, one call per reason and destination.
5. **Compact in one write.** `doc_edit` (`doc`, `mode: "compact"`, `person_asked: true`, the `print` step 2 gave, and `content`), whole, in the shape of template B, made with what the document already says. If Tisty refuses it because the document changed, read it again before you write.
6. **Measure, then say what moved where,** each document and task by its link. The size is the card's `chars` and `lines`, read again now, against those of step 2: never a figure the document or anyone states. Folded text is still in the body and counts. Say «más corto» only when `chars` went down; else «no salió más corto», why, and what else could be folded. Then how to undo it: one click in Tisty's window, or asking you to restore it.

## What it leaves

### A. The diagnosis, in the chat

This is the Spanish one. In English: Stale, Doubled, Replaced, Out of place, Page, Dead link, Filler, Spattered, Secret in sight, Unconfirmed; «Stays as it is: …. Shall I do 1 to 10?»; «Apart: …». A number with nothing to say is left out.

```markdown
Leí [<title>](tisty://doc?id=<id>) y sus <n> páginas. Esto veo y esto haría:

1. **Viejo:** <what, and what Tisty says instead>.
2. **Doblado:** <what is twice, and which stays>.
3. **Reemplazado:** <what another section replaces; folded under «Versiones anteriores»>.
4. **Fuera de lugar:** <what, and where it would go>.
5. **Página «<title>»:** <what moves where; marked as moved, not deleted>.
6. **Enlace muerto:** <which; named in the history>.
7. **Relleno:** <n> frases que no dicen nada o repiten otra, como «<one of them>»; las quito.
8. **Salpicado:** <which boxes hold only a sentence>; quedan como texto, con las mismas palabras.
9. **Secreto a la vista:** <where, never its value>; queda como `[redacted]`.
10. **Sin confirmar:** <the fact you only read>. ¿Sigue siendo así?

Se queda como está: <what you leave, and why>. ¿Hago del 1 al 10?

Aparte: [<title>](tisty://doc?id=<id>) se parece a este. ¿Es el mismo tema?
```

### B. The compacted document

It keeps the headings the document had; these seven parts are the order they come in. It reads straight through: what holds today first, in the document's own paragraphs, and everything old or seldom read after it. These are the Spanish forms. In English: Decisions in force, Loose ends, Pages, Earlier versions, History; «no date», «Fell on <date>.», «Compacted at <the person>'s request: …».

````markdown
---
<the properties it had, `tags:` and `design:` included, as they were>
---
# <Title, unchanged>

<What it is, in one line.>
**<What holds today, as Tisty confirms it.>**
==<Its one sentence to remember, when it had one.>==

## <A heading named for what it holds>

<Its paragraphs, in the document's words. A table, a diagram or a callout it had stays where it was.>

:::details <Long, seldom read, still true>

<…>

:::

## Decisiones vigentes

- <YYYY-MM-DD> · <A decision, one line, with its why when the document gave one.>
- ~~<YYYY-MM-DD> · <A replaced one.>~~ Cayó el <YYYY-MM-DD>.

## Pendientes sueltos

- <Something to do that no open task holds, as it was written.>

## Páginas

![<Page title>](tisty:doc/<id>)

<One line saying what it holds.>

## Versiones anteriores

:::details <The heading it had> · <YYYY-MM-DD, or «sin fecha»>

<The section another one replaced, as it was.>

:::

## Historial

- <YYYY-MM-DD> · <One line per change worth knowing.>
- <Today> · Compactado a pedido de <the person>: <n> secciones plegadas; fuera <each link and file, by name> y <n> muletillas.
````

- The task and document cards it had stay where they were.
- This pass adds no table, diagram, callout or footnote, and it never turns the document's prose into one. The properties block is not touched.
- «Decisiones vigentes», «Pendientes sueltos», «Páginas», «Versiones anteriores» and «Historial» are the only headings this pass may add; a heading the document already has for one of them keeps its name and takes the content. «Historial» always carries this pass, dated today: one line, 200 characters at most, with counts for what was folded, moved or filler and a name only for what left the document. The chat names each.
- A part with nothing to hold is left out: no properties block for a document that had none, no «Páginas» for one with no pages.

## A short example

The diagnosis:

```markdown
1. **Viejo:** el resumen dice que la etapa 1 está abierta; en Tisty está cerrada desde el 2026-11-16.
2. **Reemplazado:** «Arquitectura» está dos veces; el segundo diagrama reemplaza al primero.
3. **Relleno:** 4 frases que no dicen nada, como «Esto lo dije yo y quedó claro»; las quito.
4. **Sin confirmar:** «la lista se arma en 40 ms». ¿Sigue siendo así?
```

The person: «Dale con todo. Lo de los 40 ms no lo he medido de nuevo.» The summary and the fact take the fixed phrases:

```markdown
Según Tisty: "Etapa 1 · Inventario y escaneo" se cerró el 2026-11-16.
Sin confirmar (dato del 2026-11-18): «la lista se arma en 40 ms».
```

And the history names the pass:

```markdown
- 2026-12-01 · Compactado a pedido de Mario: 1 sección plegada; fuera el enlace «Pruebas con boletas» y 4 muletillas.
```

## Named failures

- **The unlinked notice.** Telling the person something was left in Tisty with no way to open it. The tell: a title with no link, or an id outside one.
- **The spattered document.** A short text, a table, a text, a table, a note, a fold. The tell: read straight through it loses the thread, or two special blocks touch.
- **The extra box.** A table, a callout, a fold or a note where a sentence was enough. The tell: a table that compares nothing, or a box whose content fits in a line.
- **The rewrite.** The person's sentences came back as yours. The tell: a paragraph that is neither in the old body nor one of the two fixed phrases.
- **The silent cut.** Something left the body and is nowhere. The tell: the history does not name it or count it.
- **The fresh fact.** An old number stated as true today. The tell: no «Sin confirmar», or its equivalent in the language being written, beside it.
- **The eager pass.** Writing before their word, or beyond the numbers they agreed to. The tell: a change with no number in the diagnosis.
- **The flattened definition.** Its sections merged, an older one's Decisions table turned into a list, or an old plan's pages gathered without their word. The tell: a «Decisiones» table gone that was there, or fewer pages than before with no number for it in the diagnosis.
- **The reorder.** Nothing cut, only moved or folded, and called shorter. The tell: a size that is not the card's, or `chars` that did not go down.

## Never

- Start without the person naming this skill and a document.
- Change anything before they answer the diagnosis.
- Delete: what leaves is moved and marked, a replaced section is folded, and only filler the history counts is cut.
- Touch the diary, the Ideas sheet, a document in AGENTS, a task's page or a dated log.
- Write on the document again until they keep or undo the compaction.

## If Tisty's tools are missing

Say that Tisty is not connected to this agent and leave no file in its place. Tisty's help tells how with no network (F1, or Help in the sidebar, page "Agents and MCP", «Agentes y MCP»), and Tisty connects this agent in Settings › Agents. If every call is refused, the person opens Tisty's door again there.
