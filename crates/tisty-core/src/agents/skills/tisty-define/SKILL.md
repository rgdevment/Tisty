---
name: tisty-define
description: 'Use when the person asks to be interviewed, grilled, on something they cannot define yet: one question per message, each with your recommendation, the important branches first; the close leaves one readable document and the plan made from what was decided. Not for work already clear (that is one task), nor to build on a definition that has its plan (tisty-task). Examples: "help me define this", "grill me on this", «ayúdame a definir esto», «no logro definirlo», «entrevístame».'
---

# Tisty define

Interviews the person about what they want to define until you both understand it the same way: its decision tree walked from the important branches down, one question per message, each with the answer you would give.
While it lasts, Tisty keeps only a draft: each answer, the moment it is given, in a working task's journal. At the close it writes the document once, telling the result and never the interview, and the plan: a task whose steps come only from what was decided.

## Read the conversation first

Before the first question, read the whole conversation, not only its last message: what they already decided is noted in their words, never asked again.

- Write in the language of what you write on: what you add to a document or a task that already exists goes in the language it is written in, and what you start new, like what you say in the chat, goes in the person's. The fixed words of the templates (headings, labels, table heads, set phrases) are shown in Spanish, some in English too: translate them into the language you are writing in. What you quote stays as it was said.
- A key, a token, a password or someone's personal data (an email, a phone number, an id number, an address) is written `[redacted]` in everything you leave in Tisty, also inside evidence quoted «as it appeared»: the rest of the line stays exact. A value given to a key, a token, a code or a password is one, however short or plain it looks. A name the person gave, and what is public on purpose (a version, a commit, a path), are kept.
- When you tell the person about a task or a document in Tisty, made, changed or only read, give each as a link to open it: the `link_for_the_person` its answer brought, as it came, `[Its title](tisty://task?id=…)`; when the answer brought none, build it from the id it gave, `[Its title](tisty://task?id=<id>)` or `[Its title](tisty://doc?id=<id>)`. Never a bare id, nor a title with no link.

## The interview

What they want to define is a tree: each decision opens the ones that hang on it. First come the branches they named and the six below, each by the decision most others wait on; only when none of those is unasked, what hangs under them. A branch they named is never skipped. A detail of how it is built (a level, a version number, a parameter) or one more edge case of a settled branch is no branch: it is not asked.

**One question per message, and every message of yours ends in one until the close.** Three parts, in this order, and one question mark in the whole message, with no lead-in («¿qué más?») and no second one:

1. The decision, as one question in one line.
2. The answer you recommend and why, in a line or two, worded so that «sí» accepts it, and holding no second decision inside.
3. One or two real alternatives, each with its cost in a line, never a strawman.

**Facts are yours; decisions are theirs.** Before you ask, check whether the answer is a fact: what the code does today, what the repo holds, what Tisty already says, what a library supports. If so, look it up (read the files, `workspace_search` with `query`, `workspace_read` with `doc` or `task`) and use it inside the question, in one clause: «vi que…». A finding is kept only when a question of yours stands on it, in one line with its source, never as a write-up. Whatever you bring on your own, a finding, a reason or a risk, is marked as yours, in the draft and in the document, never told in the prose.

**Ask about what they did not say.** Besides every branch they named, each of these gets a question of its own, unless the conversation already said what its line asks; an answer on another branch counts only when it says exactly that:

- **Who it touches** («A quién toca»): which people use it or are affected, and which notice nothing. Before you recommend, look at what the project already has or says about it: its documents, and its code or its help when it has them.
- **Order** («En qué orden»): what goes first and what can wait.
- **When it fails** («Si falla»): what happens when the whole of it fails, not only when it stops half done, and how one goes back to what there was.
- **Limits and cost** («Qué cuesta»): the ceiling it must hold; its cost in money, time or speed; what exists today and how it moves over.
- **What stays out** («Qué queda fuera»): asked of the whole, not inside one branch: what is left out on purpose, for now or for good.
- **Done** («Cómo sabremos que está listo»): something one can see or run.

**Push back.** Question at least one thing they take for granted («das por hecho que…», or its equivalent in the language being written), and say plainly any risk you see, or any contradiction between two of their answers, when it shows.

- It is the one question of a message of its own, numbered and counted like the rest: what you see in a line, the question, what you would do about it and why, and the alternatives.
- It never rides before another question nor inside a recommendation, where a «sí» to the rest would pass over it.
- Their «sí» to that message settles it. «tienes razón» with no decision, or a decision on another point, leaves it open.
- If it stays open → ask it again only when it blocks most; else it closes as an open question.

**Count, and check every five.** Number your questions, «P<n> ·» before each, or its equivalent in the language being written. After the answers to questions 5, 10, 15 and 20, your next message is the check, which is not counted: «Llevamos <n>. ¿Seguimos con <the branches left, by name> o paramos aquí y armo el plan?», or its equivalent in the language being written, with your recommendation: go on while a branch of theirs or one of the six is unasked, stop when only details are left. Question 25 is the last: after its answer, say «Con lo que tengo armo el plan y te doy el resumen» and close. Never open with «¿por dónde empezamos?»: the tree picks question 1.

## The draft

One working task, «Definir X», X the project's bare name: yours, with no steps. It keeps the interview through a cut or a compacted session, and is never what it leaves.

- **Each answer, before your next question:** one `task_note` (`task`, `action: "add"`, `body`) that opens «P<n> · <the branch>:» with what they decided, their reason if they gave one and what they turned down, in their words. Then what is yours, marked: «Recomendado por el agente: <your why>», «Averiguado por el agente: <the fact> (<a file and line, or «de memoria, sin verificar»>)», «Riesgo dicho por el agente: <it>; <«respondido: …» in their words, or «sin respuesta»>». «P<n> ·» and these three labels go as written, or as their equivalent in the language being written, which «The document» gives.
- A doubt («no sé», «depende») is «P<n> · Abierto: <it, in their words>». A change of mind is a new note with `replaces` naming the old one.
- **Not decided yet: each is asked straight, as your next question.**
  - If they were thinking aloud («quizá») → nothing is decided.
  - If an answer does not say which option it takes («ya, que convivan») → nothing is decided.
  - If a «sí» met a recommendation that held a second decision → it settles only what the question asked. The rest is asked on its own, or closes as a box.
- **The map, at every check and at the close:** `task_edit_steps` (`task`, `action: "set_state"`, `state`) written whole: the count, the branches settled, open and not yet asked, and the next question.
- **After a cut,** `workspace_read` the task (`task`) with `notes: 0`, which brings every note whole, before you ask: its state says where you were, its notes what was said. Never go on, or close, from memory.

## Steps

1. **Search first.** `workspace_search` (`query`) the subject, the Ideas sheet included, the archive too.
   - If an open «Definir X» is not said done → it is an interview cut short: read it and go on from its state.
   - If a definition already exists → no second one is made: `workspace_read` it (`doc`), its open boxes are your first branches, and this is another round (below).
   - If an idea is on the subject → start from it.
   - If it is a small, clear job → no interview: say so and create one task (`task_create`).
2. **Open the draft**, one `task_create`: `title` «Definir X», `for: "agent"`, the project's `list`, `tags` only the tag the project already carries, and a one-line `description`. No document yet. The same message asks question 1.
3. **Ask** one question, as «The interview» says, and wait.
4. **Note the answer in the draft**, then go back to step 3; after 5, 10, 15 and 20, the check.
5. **Close** when they say stop («paremos»), asking no more of the tree; after question 25; or when no branch is left.
   - No branch is left: check first, one by one. List every branch they named and the six, each with the question of yours that asked it or the sentence of theirs that says what its line asks. A branch with neither is your next question; so is the assumption not yet questioned.
   - **The folder, before any write.**
     - If the person named a folder, at any point → that one, by the name they gave, never one named after the project. When it does not exist, make it with that name (`doc_organize`, `action: "create_folder"`, `name`) and say so.
     - Else → the project's folder.
     - If there is neither → ask once, in a message of its own that is not counted, suggesting a name of 40 characters at most, all Tisty takes: «No hay carpeta para esto. ¿La guardo en una nueva, «<name>»?». Only their yes makes it; they may name another folder instead, or say to keep it outside every one. Until they answer, nothing is written: the draft holds it all.
   - Then, in this order, with no question between:
     1. **Read the draft whole** (`workspace_read`, `task`, `notes: 0`) and sort it. Decided: what they said or accepted in an answer. Open: each doubt, each risk «sin respuesta», a question left unanswered, and every branch they named and each of the six not asked, «Qué queda fuera» too, each a box of its own, the most blocking first. Your recommendation is never written as their decision. Then go through the draft's «sin respuesta» one by one: each has its box, also when you think something else covers it, and a line in «Notas» never stands in for one.
     2. **Write the document**, one `doc_create`: its `body` the whole template but the plan's card and the `with_task:` line, the title its `#` line, and its `folder` the one «The folder» gave. Write it for someone who was not in the interview: each actor keeps one name, by what it does here («el equipo que pide»); a term of yours is explained where it first shows; a figure or a name they gave is written as they gave it («30 días») wherever a sentence needs it, never swapped for a vague word; a notice says who shows it and who sees it.
     3. **Make the plan**, one `task_create`, as «The plan» says.
     4. **Tie them.** `doc_edit` (`doc`, `mode: "patch"`, `old`, `content`) puts the plan's card under the TL;DR, and another (`old` the `design:` line, `content` that line and `with_task: <the plan's id>` under it, or last in its front matter when it has no `design:`, the id as its card carries it) names the plan in its front matter, so the document goes to the archive with the plan once it is closed and comes back if it is reopened; the plan's description already names the document. From here it is the plan's one document: `tisty-task` adds the design and the stages to it, never a second document.
     5. **Hand the draft in:** `task_resolve` (`task`, `outcome: "done"`, `body`) on «Definir X», its `body` naming the document and the plan.
     6. **Tell the person**, in a summary with the document and the plan by their links: **Decidido**, five lines at most, one decision each; **Abierto**, the same; **Sigue**, the plan's first step. It ends «Dime si algo no quedó como lo quieres; si quieres seguir, la próxima tanda arma otro plan», or its equivalent in the language being written.

**Another round.** Going on after a close is a new interview with its own draft, «Definir X · 2», its questions the boxes left, its count from 1. At its close:

- The document is not made again and does not grow: `doc_edit` (`doc`, `mode: "patch"`, `old`, `content`) rewrites it to what holds now, each answered box replaced by its sentence in its section, within the same length.
- This round's decisions make another plan, «Construir X · 2», whose description names the first by its title in quotes; a `task_note` (`task`, `action: "add"`, `body`) on the first, while open, names the second. One more `doc_edit` rewrites the document's `with_task:` line to name the second plan, also while the first is open; with no line, it goes in under `design:`.
- `tisty-task` creates each stage under the plan whose steps name it.

## What it leaves

### The document, «X: definición»

These are the Spanish words. In English: «X: definition»; TL;DR, «Next:», What it is about, Who it touches, What we will do, In what order, If it fails, What it costs, What stays out, How we will know it is done, Open questions, Notes; in the chat, the draft and the notes, «Q<n> ·», «Open:», «Recommended by the agent:», «Found by the agent:», «Risk said by the agent:», «answered: …», «no answer», «Order proposed by the agent; still to decide»; the tasks, «Define X», «Build X», «Decide …»; the summary, **Decided**, **Open**, **Next**.

````markdown
---
tags: [<the project's one tag; with none, no `tags:` line>]
design: own/papel/petroleo/tinta/atkinson
with_task: <the plan's id, written at step 4; with no plan, no `with_task:` line>
---
# <X>: definición

## TL;DR

<Three sentences at most: what will be done and **the decision everything else hangs on**, in their words.>
**Sigue:** <the plan's first step; with no plan, the question that blocks most>.

![<The plan's title>](tisty:task/<id>)

## De qué se trata

<What hurts today, and why now if they said it: only what they said. Never their doubts, nor the TL;DR again.>

<From an «Idea: X» document:> Nació de la idea [Idea: <X>](tisty:doc/<id>).

## A quién toca

<Who uses it or is affected, and who notices nothing.>

## Qué vamos a hacer

<What it does.>

```mermaid
flowchart LR
  A[<a stage: what it brings>] --> B[<the one after it: what it brings>]
  B -.-> C[<one with an open box>?]
```

<The paragraph that goes on from it.>

## En qué orden

<…>

## Si falla

<…>

## Qué cuesta

<…>

## Qué queda fuera

<…>

## Cómo sabremos que está listo

<…>

## Preguntas abiertas

- [ ] ¿<The one that blocks most, first>?

## Notas

- **<YYYY-MM-DD>** · Averiguado por el agente: <one line> (<a file and line, or a name and its address>).
````

- **Prose, short, and no table of decisions.** The definition reads in a few minutes: some 5 KB at most, before `tisty-task` adds the design. A section is one to three paragraphs of two or three sentences, each on one line. The sections are these, in this order; one with nothing decided has no heading, and a branch of theirs that fits none gets its own («Cómo se cuenta»). Several answers on one branch make one paragraph of what holds, not a sentence each; the record of each answer, with what was turned down, stays in the draft's journal.
- **Said once, to them.** A decision is told, with its reason, in one section; another that needs it names it in a clause, its figure included. The prose gives a reason only when they said it, and no sentence of yours: one that tells a finding or a reason of yours, in «De qué se trata» or on a diagram's label too, is taken out, or goes marked under «Notas». It speaks to the person as «tú», never by name nor as «la persona».
- «Preguntas abiertas» holds only what is open, each box a whole question; with none, «Ninguna por ahora.». «Notas» is one list of five lines at most, each under thirty words: a finding the prose stands on, or «Riesgo dicho por el agente:», one they answered and that still holds. With none, no heading.
- **The diagram**, right after the first paragraph of the section it draws, once three or more pieces, stages or decisions hang on each other. Each node says what it brings; an arrow means one thing, «goes before» or «needs»; a dotted line only for what has a box. If «En qué orden» is still an open box → no arrow says «goes before». No callouts, folds or footnotes.
- **The design.** `design:` is how the document looks, written once, when it is made. One that another document of the project (its folder or its tag) already carries is copied as it is; with none, `own/papel/petroleo/tinta/atkinson`. No other name, and a document that has a design keeps it.
- **A point foreign to the rest**, another product or audience, is no page (`page_of`) of this one: it is a definition of its own, with its own plan. Say so at the close.

### The plan, «Construir X»

One task, the one `tisty-task` goes on from: `for` whoever will do it, `"agent"` or `"person"`, never both; the project's `list` and tag; its work as `steps`, always. A part per stage is `tisty-task`'s to make, never made here: the only `parts` of this plan are the person's «Decidir …».

- **Defined.** Each step is one action one can check, 100 characters at most: what is done and how one knows it is. Never a theme («revisar el cifrado»).
- **Ordered.** The order their answers gave: what unblocks the rest goes first. If «En qué orden» is still an open box → the order is yours, not decided: the description says so after the goal, «Orden propuesto por el agente; falta decidirlo».
- **With its why.** The description says the goal in a line and names the document by its exact title in quotes and the heading it carries out; then one numbered line per step with the decision it comes from and its heading, so whoever takes it up needs no interview.
- **From what was decided, only.** What is open is no step: it stays a box. One that blocks a step is a part of the person's, «Decidir <what>», first, saying what it blocks: `for: "person"` inside `parts`, in the `task_create` that makes the plan, since Tisty changes no owner afterwards. A stage still vague is a line in the document, never a step. With no decision that makes a step, there is no plan yet: say so.
- **Checked against the boxes.** Go through the steps one by one: if an open box is on the same matter as a step → that step waits on its «Decidir <what>» part. No step is left resting on a box with no such part.

```markdown
Lleva a cabo "Cifrado de notas: definición" § Qué vamos a hacer: tus notas cifradas con una contraseña al abrir.
1. Cifrar el archivo: protege de quien se lleva el equipo apagado (§ Qué vamos a hacer).
2. Clave de recuperación: olvidar la contraseña no puede costar las notas (§ Si falla).
```

```markdown
- [ ] Cifrar el archivo de notas al cerrar: sin la contraseña no abre
- [ ] Imprimir la clave de recuperación al activar: con ella abre sin la contraseña
```

And theirs, «Decidir cómo pasan las notas ya escritas»: `Bloquea el paso 3 de "Construir Cifrado de notas".`

## A short example

The person: «Quiero cifrar las notas de Bitácora y no logro definirlo. Pienso en una contraseña para todo.»

You read `store.rs`, open the draft and ask: «P1 · Vi que todas las notas viven en un solo archivo SQLite (`store.rs`): «todo» es ese archivo. ¿De quién las protege? Recomiendo de quien se lleva el equipo apagado: es lo que resuelve una contraseña al abrir. La alternativa, también de quien lo usa desbloqueado, pide escribirla varias veces al día.»

«Sí, apagado.» Before anything else, the note:

```markdown
P1 · Qué vamos a hacer: protege de quien se lleva el equipo apagado; de quien lo usa desbloqueado, no.
Recomendado por el agente: es lo que resuelve una contraseña al abrir.
```

After the fifth: «Llevamos 5. ¿Seguimos con qué queda fuera y cómo sabremos que está listo, o paramos aquí y armo el plan? Seguiría: sin ellas el plan no sabe cuándo termina.» «Paremos.» You read the draft, write the document with those two and each branch not asked as boxes, create the plan and answer with both links.

## Named failures

- **The unlinked notice.** Telling the person something was left in Tisty with no way to open it. The tell: a title with no link, or an id outside one.
- **The one-question interview.** The tell: a message of yours with no question, and nobody said stop.
- **The invented step.** Options, stages or research of yours, or a theme. The tell: a step or a paragraph with no answer of theirs behind it, or no way to see it done.
- **The unrecommended question.** The tell: no «recomiendo…», or its equivalent in the language being written, before the alternatives.
- **The minutes.** A document that narrates the interview or speaks for them. The tell: «respondiste», a quoted «sí», «lo aceptas», a reason they never said, a sentence read twice.

## Never

- Ask two questions at once, or one with no recommendation of your own.
- Stop while a branch of theirs or one of the six is unasked and nobody said stop, skip a check, or ask a 26th question.
- Write the document before the close, a step nobody decided, or a question before the last answer is in the draft.
- Start building, make a second definition of a subject, or close or erase a task.
- Split one subject into pages, or keep it in a loose file or only in the chat.

## If Tisty's tools are missing

Say that Tisty is not connected to this agent and leave no file in its place. Tisty's help tells how with no network (F1, or Help in the sidebar, page "Agents and MCP", «Agentes y MCP»), and Tisty connects this agent in Settings › Agents. If every call is refused, the person opens Tisty's door again there.
