use serde_json::{Value, json};

const FOLDER_COLORS: [&str; 11] = [
    "red", "orange", "amber", "green", "teal", "blue", "indigo", "purple", "pink", "brown", "gray",
];

fn shaped(what: Value) -> Value {
    let mut kept = serde_json::Map::new();
    kept.insert("type".into(), json!("object"));
    kept.insert("additionalProperties".into(), json!(false));
    if let Value::Object(more) = what {
        for (key, one) in more {
            kept.insert(key, one);
        }
    }
    Value::Object(kept)
}

/// What an agent is handed: each item of `tasks` and `parts` names only `title` and `for`, since
/// every byte of this list is paid on every connection; the description says the rest.
/// The hints sit as literals beside each tool, where a directory that reads the source finds them;
/// a test holds them to `EFFECTS`.
pub(super) fn tools() -> Value {
    listed(Items::Named)
}

/// The same tools with every field an item of `tasks` or `parts` takes, which is what a call is
/// checked against; a test holds the two lists to the same fields.
pub(super) fn tools_for_vetting() -> Value {
    listed(Items::Whole)
}

#[derive(Clone, Copy)]
enum Items {
    Named,
    Whole,
}

fn listed(items: Items) -> Value {
    let mut all = workspace_tools();
    all.extend(task_tools(items));
    all.extend(doc_tools());
    all.extend(file_tools());
    Value::Array(all)
}

fn workspace_tools() -> Vec<Value> {
    vec![
        json!({
            "name": "workspace_catch_up",
            "title": "Resume workspace state and changes",
            "annotations": { "readOnlyHint": true, "destructiveHint": false, "idempotentHint": false, "openWorldHint": false },
            "description": "Call first in each session: where the workspace stands and what moved since your last call, and by whom. Returns lists, folders, top tags, counts, pressing tasks (overdue, today, due soon), newest docs, the open task you were on, and a `cursor`. Writes nothing but your seen-mark. Open items with `workspace_read`; find others with `workspace_search`.",
            "inputSchema": shaped(json!({
                "properties": {
                    "since": { "type": "string", "description": "A `cursor` from an earlier call, or an RFC 3339 time: replays what moved after it, yours too, without moving your mark" }
                }
            }))
        }),
        json!({
            "name": "workspace_search",
            "title": "Search tasks, documents, and taxonomy",
            "annotations": { "readOnlyHint": true, "destructiveHint": false, "idempotentHint": true, "openWorldHint": false },
            "description": "Find open or archived tasks and docs by text, source, parent, list, folder, tag, owner or dates; `due` lists what is overdue, due today or soon, by date. Returns IDs, titles and a matching line, never bodies: open one with `workspace_read`. Search before creating, to update in place. Task filters exclude docs. `{}` gives lists, folders and tags; page with `after`.",
            "inputSchema": shaped(json!({
                "properties": {
                    "mode": { "type": "string", "enum": ["search", "source", "project", "folder", "taxonomy", "in_doc"], "description": "Inferred if omitted" },
                    "query": { "type": "string", "description": "Words (accents ignored; quote phrases); optional when filtering" },
                    "doc": { "type": "string", "description": "Doc ID for an `in_doc` line search with `query`" },
                    "around": { "type": "integer", "description": "Lines each side of an `in_doc` match (0-10, default 1)" },
                    "source": { "type": "string", "description": "Exact source check before creating (not with `query`)" },
                    "part_of": { "type": "string", "description": "Parent task ID or title; alone, its parts by stage" },
                    "list": { "type": "string", "description": "Exact list name" },
                    "folder": { "type": "string", "description": "Folder name, path or ID" },
                    "tag": { "type": "string", "description": "Tag (# optional)" },
                    "for": { "type": "string", "enum": ["agent", "person"], "description": "Tasks with this owner" },
                    "due": { "type": "string", "enum": ["overdue", "today", "soon"], "description": "Open tasks by date: past due, due today, or within 3 days" },
                    "by_agent": { "type": "boolean", "description": "true: tasks an agent created; false: the person's" },
                    "said_done": { "type": "boolean", "description": "Tasks said done, awaiting the person" },
                    "from_source": { "type": "string", "description": "Tasks whose `source` starts with this" },
                    "date_from": { "type": "string", "description": "Tasks with date/deadline >= YYYY-MM-DD" },
                    "date_to": { "type": "string", "description": "Tasks with date/deadline <= YYYY-MM-DD" },
                    "scope": { "type": "string", "enum": ["open", "archive", "either"], "description": "Default \"either\"" },
                    "lines": { "type": "boolean", "description": "Matching line per hit (default true)" },
                    "limit": { "type": "integer", "description": "Max results (default 10, max 100; project 50; folder 50/200)" },
                    "after": { "type": "integer", "description": "Offset for the next page when `total` is larger" }
                }
            }))
        }),
        json!({
            "name": "workspace_read",
            "title": "Read a task, document, card, or table",
            "annotations": { "readOnlyHint": true, "destructiveHint": false, "idempotentHint": true, "openWorldHint": false },
            "description": "Read one task or doc by an ID from `workspace_search` or `workspace_catch_up`; it does not search. Read before you edit: writes need what it returns. `task`: its index of state, steps, records and latest notes; `ref` opens one step or record, `full` every page and the trail (far larger). `doc`: the body and its `print`; past 12,000 chars an outline, then slices by `section`, `from`/`to` or `chars`. `view`: card, links, marks, table, versions, trail or markdown. Read-only.",
            "inputSchema": shaped(json!({
                "properties": {
                    "task": { "type": "string", "description": "Task ID, or its title if only one open task has it" },
                    "doc": { "type": "string", "description": "Doc ID or task-page filename" },
                    "view": { "type": "string", "enum": ["content", "card", "links", "marks", "table", "versions", "trail", "markdown"], "description": "Default \"content\"; \"card\" gives outline, print and links" },
                    "fields": { "type": "array", "items": { "type": "string" }, "description": "Task index keys to keep, e.g. state, steps, journal, parts (a wrong key lists them all)" },
                    "notes": { "type": "integer", "description": "Latest notes to show (each clipped at 4000 chars); 0: all, whole" },
                    "ref": { "type": "string", "description": "Step or record `ref` from the index: its page and a step's trail" },
                    "full": { "type": "boolean", "description": "All pages and the trail" },
                    "section": { "type": "integer", "description": "0-based heading (`at` on the card): that slice or sub-outline" },
                    "from": { "type": "integer", "description": "1-based first line of a doc" },
                    "to": { "type": "integer", "description": "1-based last line (default end; needs `from`)" },
                    "chars": { "type": "integer", "description": "About this many chars per chunk; the reply gives `next`" },
                    "cursor": { "type": "integer", "description": "A chunked read's `next` (with `print`); on `trail`/`versions`, newest entries to skip" },
                    "print": { "type": "string", "description": "`print` of your last read: returns `unchanged` if nothing changed" },
                    "version": { "type": "string", "description": "Past version ID from `view: \"versions\"`, read instead of the body" },
                    "links": { "type": "string", "enum": ["cite", "mention", "structure", "tag", "uses", "all"], "description": "Edges for `view: \"links\"` (default all)" },
                    "table": table_ref_field(),
                    "limit": { "type": "integer", "description": "Neighbours for `view: \"links\"` (default 50, max 100)" }
                }
            }))
        }),
        json!({
            "name": "workspace_guide",
            "title": "Read Tisty rules, syntax, and help",
            "annotations": { "readOnlyHint": true, "destructiveHint": false, "idempotentHint": true, "openWorldHint": false },
            "description": "Read Tisty's own manual, not workspace data: workflow `rules`, `markdown` extensions or app `help`. Use it after a refusal you do not understand or before work of a kind new to this session (ideas, tables, a handoff); the server instructions hold the basics. No `topic` returns a short index; then fetch one topic or section. Static text; writes nothing but a `tisty-*` topic's name in the log.",
            "inputSchema": shaped(json!({
                "properties": {
                    "kind": { "type": "string", "enum": ["rules", "markdown", "help"], "description": "Workflow rules, Markdown extensions, or app help" },
                    "topic": { "type": "string", "description": "From the index: basics, tasks, documents, tidying, ideas, one section as `tasks/<section>`, a recipe (plan, catch-up, handoff, tidy), a `tisty-*` skill, or all" },
                    "lang": { "type": "string", "enum": ["en", "es"], "description": "For `markdown` and `help` (default \"en\")" }
                },
                "required": ["kind"]
            }))
        }),
    ]
}

fn task_tools(items: Items) -> Vec<Value> {
    vec![
        json!({
            "name": "task_create",
            "title": "Create one or more tasks",
            "annotations": { "readOnlyHint": false, "destructiveHint": false, "idempotentHint": false, "openWorldHint": false },
            "description": "Create a task, or up to 32 at once with `tasks`, each with one owner `for`: \"agent\" (you do and verify it) or \"person\" (only they can: pay, sign, decide). `parts` adds subtasks (1 level). With `source` (ticket, URL, idea name) a repeat writes nothing and returns the task that exists; `again` redoes a closed one. Returns each ID, its list and a link for the person; tags it #agent. Lasting reference: `doc_create`; existing tasks: `task_update`.",
            "inputSchema": shaped(json!({
                "properties": {
                    "title": { "type": "string", "description": "One line (<=500 chars)" },
                    "for": { "type": "string", "enum": ["agent", "person"], "description": "Required single owner" },
                    "tasks": { "type": "array", "items": task_item(items), "description": "Up to 32 tasks, each with this call's fields (title and for required); omit the top-level ones" },
                    "parts": { "type": "array", "items": part_item(items), "description": "Up to 32 subtasks, each with the task fields but `parts`; `for` defaults to the parent's" },
                    "part_of": { "type": "string", "description": "Open parent task ID: make this a subtask" },
                    "description": { "type": "string", "description": "Details in Tisty Markdown (<=64,000 chars)" },
                    "date": { "type": "string", "description": "Planned day (YYYY-MM-DD), or start day with `deadline`" },
                    "deadline": { "type": "string", "description": "Hard due date (YYYY-MM-DD)" },
                    "remind": { "type": "array", "items": { "type": "string" }, "description": "Ring times, YYYY-MM-DD HH:MM (<=32); a bare day rings at 09:00" },
                    "priority": { "type": "string", "enum": ["do", "decide", "delegate", "minor"], "description": "Eisenhower quadrant, when the person gives one" },
                    "list": { "type": "string", "description": "Existing list name (see `workspace_catch_up`)" },
                    "new_list": { "type": "boolean", "description": "Make `list` when the person asked for a new list" },
                    "tags": { "type": "array", "items": { "type": "string" }, "description": "Subject words (<=32; reuse existing tags)" },
                    "steps": { "type": "array", "items": { "type": "string" }, "description": "Checklist (<=200, <=100 chars each)" },
                    "source": { "type": "string", "description": "Origin: issue or PR URL, email ID, ticket key or idea name (an idea leaves Ideas)" },
                    "again": { "type": "boolean", "description": "Redo a closed `source`, only when the person asks" },
                    "repeat": { "type": "string", "description": "Repeats from `date`: day, week, month, year, or N of one (`2 weeks`)" },
                    "until": { "type": "string", "description": "Last day `repeat` runs (YYYY-MM-DD)" }
                }
            }))
        }),
        json!({
            "name": "task_update",
            "title": "Update open task metadata",
            "annotations": { "readOnlyHint": false, "destructiveHint": true, "idempotentHint": true, "openWorldHint": false },
            "description": "Change an open task's title, description, dates, reminders, priority, tags, list or parent, its owner, or who leads it. Steps/`state` via `task_edit_steps`, journal via `task_note`, done via `task_resolve`. `description` replaces whole (read first). Dates, priority and tags change only on tasks an agent filed; null clears a date, `priority` or `part_of`. Returns what changed.",
            "inputSchema": on_a_task(
                json!({
                    "title": { "type": "string", "description": "New title (<=500 chars)" },
                    "description": { "type": "string", "description": "Whole new description in Tisty Markdown (<=64,000 chars)" },
                    "date": { "type": ["string", "null"], "description": "Planned/start day (YYYY-MM-DD), null clears" },
                    "deadline": { "type": ["string", "null"], "description": "Due date (YYYY-MM-DD), null clears" },
                    "add_reminders": { "type": "array", "items": { "type": "string" }, "description": "Ring times to add, YYYY-MM-DD HH:MM (<=32)" },
                    "remove_reminders": { "type": "array", "items": { "type": "string" }, "description": "Ring times to take off, as `workspace_read` lists them" },
                    "priority": { "type": ["string", "null"], "enum": ["do", "decide", "delegate", "minor", null], "description": "Eisenhower quadrant; null clears" },
                    "add_tags": { "type": "array", "items": { "type": "string" }, "description": "Tags to add" },
                    "remove_tags": { "type": "array", "items": { "type": "string" }, "description": "Tags to take off" },
                    "list": { "type": "string", "description": "Existing list name" },
                    "new_list": { "type": "boolean", "description": "Make `list` when the person asked for a new list" },
                    "part_of": { "type": ["string", "null"], "description": "Parent task ID (1 level), null detaches" },
                    "lead": { "type": "boolean", "description": "true: this session leads it now; false: let go of it" },
                    "for": { "type": "string", "enum": ["person", "agent"], "description": "\"person\" hands your task to them; \"agent\" asks to take theirs, which they confirm" },
                    "why": { "type": "string", "description": "With `for`: the reason the person reads" }
                }),
                &[],
            )
        }),
        json!({
            "name": "task_edit_steps",
            "title": "Manage task steps and state",
            "annotations": { "readOnlyHint": false, "destructiveHint": true, "idempotentHint": false, "openWorldHint": false },
            "description": "Add, tick, untick, reword, discard (with `why`), mark important, move, or remove/hand off steps on an open task, or set its page `state`. Metadata via `task_update`, notes via `task_note`. On `person` tasks `tick` is your word for them to confirm; `remove` + `to_person: true` hands steps to their subtask. Returns the steps left and the next call.",
            "inputSchema": on_a_task(
                json!({
                    "action": { "type": "string", "enum": ["add", "tick", "untick", "reword", "remove", "set_state", "discard", "undiscard", "important", "unimportant", "move"], "description": "What to do" },
                    "steps": { "type": "array", "items": { "type": "string" }, "description": "Step refs or exact texts, all or nothing (record refs too for discard and important; <=100 chars each to add)" },
                    "step": { "type": "string", "description": "One step ref or exact text (required to `reword`)" },
                    "before": { "type": "string", "description": "To `add` or `move`: put them before this step" },
                    "after": { "type": "string", "description": "To `add` or `move`: put them after this step" },
                    "why": { "type": "string", "description": "Required to `discard`: why it will not be done" },
                    "text": { "type": "string", "description": "New text to `reword` (<=100 chars)" },
                    "to": { "type": "string", "description": "To `remove`: open task ID that takes the steps" },
                    "to_person": { "type": "boolean", "description": "To `remove`: hand the steps to the person's own subtask" },
                    "title": { "type": "string", "description": "That subtask's title if it is made" },
                    "state": { "type": "string", "description": "Where it stands, written whole by the session leading it (<=3,000 chars; with tick or set_state)" }
                }),
                &["action"],
            )
        }),
        json!({
            "name": "task_note",
            "title": "Add or reword a task journal note",
            "annotations": { "readOnlyHint": false, "destructiveHint": true, "idempotentHint": false, "openWorldHint": false },
            "description": "Add a dated note to an open task's journal: a decision, blocker, ruled-out path or fact learnt (<=4,000 chars), optionally about one `step`; `reword` replaces one of your notes by ID. `record` also files or updates a PR, issue or pending item. Returns the note ID. Not for progress (`state` via `task_edit_steps`) nor long drafts or tables (the task page, via `doc_edit`).",
            "inputSchema": on_a_task(
                json!({
                    "action": { "type": "string", "enum": ["add", "reword"], "description": "Add a note or reword one" },
                    "body": { "type": "string", "description": "Note in Tisty Markdown (<=4,000 chars)" },
                    "replaces": { "type": "string", "description": "To `add`: ID of your earlier note this one supersedes (kept, marked)" },
                    "note": { "type": "string", "description": "To `reword`: the note ID from `workspace_read`" },
                    "step": { "type": "string", "description": "Step `ref` or exact text the note is about" },
                    "record": record_field()
                }),
                &["action", "body"],
            )
        }),
        json!({
            "name": "task_resolve",
            "title": "Propose task completion or cancellation",
            "annotations": { "readOnlyHint": false, "destructiveHint": false, "idempotentHint": true, "openWorldHint": false },
            "description": "Propose how an open task ends, for the person to confirm in the window: `done`, `not_doing`, or `reopen` for a closed one; `withdraw` takes back your proposal they have not seen. It never closes, deletes or reopens: it files `body` as proof and marks the task said done, still open, until they decide. Refused, writing nothing, while a step is neither ticked nor discarded or an agent part is open (listed), or if already proposed. Returns the mark and what waits on them. Later findings: `task_note`.",
            "inputSchema": on_a_task(
                json!({
                    "task": { "type": "string", "description": "Task ID (closed, to `reopen`)" },
                    "outcome": { "type": "string", "enum": ["done", "not_doing", "reopen", "withdraw"], "description": "done: finished and checked; not_doing: moot or won't be done; reopen: a closed task needs more" },
                    "body": { "type": "string", "description": "Proof: what you ran or checked and the result; or why not, or why reopen" },
                    "branch": { "type": "string", "description": "Code only: git branch (<=200 chars)" },
                    "pr": { "type": "string", "description": "Code only: pull request number or URL (<=200 chars)" }
                }),
                &["outcome", "body"],
            )
        }),
    ]
}

fn doc_tools() -> Vec<Value> {
    vec![
        json!({
            "name": "doc_create",
            "title": "Create a new document",
            "annotations": { "readOnlyHint": false, "destructiveHint": false, "idempotentHint": false, "openWorldHint": false },
            "description": "Create a doc for lasting reference (tasks use `task_create`); search first with `workspace_search` and update an existing subject in place. The first line is the title; inline `#tags` tag it; a leading `---` block sets properties. Refused if a doc shares the subject, unless `anyway`. Returns its ID, folder, `print` and a link for the person.",
            "inputSchema": shaped(json!({
                "properties": {
                    "body": { "type": "string", "description": "Whole Markdown doc, title first, one line per paragraph (<=64,000 chars)" },
                    "folder": { "type": "string", "description": "Existing folder name, path or ID (folders hold docs, lists hold tasks); omit for the Ideas sheet or ask" },
                    "page_of": { "type": "string", "description": "Parent doc ID: make it a page (1 level; takes its folder)" },
                    "translation_of": { "type": "string", "description": "Doc ID this translates" },
                    "lang": { "type": "string", "description": "BCP-47 tag (`es`, `pt-BR`) with `translation_of`" },
                    "anyway": { "type": "boolean", "description": "Create even if a doc shares the subject" }
                },
                "required": ["body"]
            }))
        }),
        json!({
            "name": "doc_edit",
            "title": "Edit, append, compact, or restore a doc",
            "annotations": { "readOnlyHint": false, "destructiveHint": true, "idempotentHint": false, "openWorldHint": false },
            "description": "Change the text of an existing doc or task page. `patch` replaces one passage, by unique `old` text or by `section`/`from`+`to`; `append` adds at the end or under a heading; `rewrite` replaces the body and `compact` shortens it; `restore` undoes the last write or returns to `version`. Positional patches, rewrites and compacts need the `print` you read. Each write keeps the prior text and returns the new `print`. Not for tables (`doc_edit_table`), journal notes (`task_note`) or new docs (`doc_create`).",
            "inputSchema": shaped(json!({
                "properties": {
                    "doc": { "type": "string", "description": "Doc ID, task-page filename, or task ID for its page" },
                    "mode": { "type": "string", "enum": ["patch", "append", "rewrite", "compact", "digest_task_notes", "restore"], "description": "`digest_task_notes` compacts a task page's notes" },
                    "content": { "type": "string", "description": "New text, for all but `restore` (\"\" deletes in `patch`)" },
                    "old": { "type": "string", "description": "Unique verbatim passage to `patch`" },
                    "section": { "type": "integer", "description": "0-based heading from the card: `patch` replaces what is under it" },
                    "from": { "type": "integer", "description": "1-based first line to `patch`" },
                    "to": { "type": "integer", "description": "1-based last line (default end)" },
                    "under": { "type": "string", "description": "Exact heading to `append` under" },
                    "print": { "type": "string", "description": "From your read; optional right after you read it whole or wrote it" },
                    "version": { "type": "string", "description": "Version ID to `restore` (`workspace_read` versions); omit to undo the last write" },
                    "even_if_more": { "type": "boolean", "description": "To `restore`: also undo newer edits, once read" },
                    "even_if_shorter": { "type": "boolean", "description": "To `rewrite`: allow dropping over half the text or a link" },
                    "echo": { "type": "boolean", "description": "Return the lines around the change" },
                    "person_asked": { "type": "boolean", "description": "To `compact` a doc the person began, at their request" },
                    "keep_compaction": kept_compaction_field()
                },
                "required": ["doc", "mode"]
            }))
        }),
        json!({
            "name": "doc_edit_table",
            "title": "Edit a document table by row/column",
            "annotations": { "readOnlyHint": false, "destructiveHint": true, "idempotentHint": false, "openWorldHint": false },
            "description": "Change one table in a doc or task page by cell, row or column, never its raw Markdown: the safe way to write a table (`doc_edit` is for prose). `set` (`row`, `column`, `value`), `add_row` (`values`), `remove_row` (`row`), `sort` (`column`, `down`), `add_column` (`title`, `type`), `rename_column` (`column`, `title`), `set_type` (`column`, `type`), `remove_column` (`column`). Read it first (`workspace_read`, `view: \"table\"`). Returns columns, rows, off-type cells and the new `print`; undo with `doc_edit` `restore`.",
            "inputSchema": shaped(json!({
                "properties": {
                    "doc": { "type": "string", "description": "Doc ID or task-page filename" },
                    "action": { "type": "string", "enum": ["set", "add_row", "remove_row", "sort", "set_type", "rename_column", "add_column", "remove_column"], "description": "What to change" },
                    "table": table_ref_field(),
                    "row": { "anyOf": [{ "type": "integer" }, { "type": "string" }], "description": "1-based number or first-cell text" },
                    "column": { "anyOf": [{ "type": "integer" }, { "type": "string" }], "description": "1-based number or header, with or without its `{type}`" },
                    "value": { "type": "string", "description": "Cell value (\"\" clears)" },
                    "values": { "type": "object", "additionalProperties": { "type": ["string", "number", "boolean"] }, "description": "Column title to cell value" },
                    "title": { "type": "string", "description": "Column title" },
                    "type": { "type": "string", "description": "text, number, money USD, percent, date, duration, check, select, tags, rating, link or url; add sum or avg to total" },
                    "down": { "type": "boolean", "description": "Sort descending" },
                    "print": { "type": "string", "description": "From your read: refused if someone wrote since" },
                    "keep_compaction": kept_compaction_field()
                },
                "required": ["doc", "action"]
            }))
        }),
        json!({
            "name": "doc_organize",
            "title": "Organize folders, pages, and translations",
            "annotations": { "readOnlyHint": false, "destructiveHint": false, "idempotentHint": true, "openWorldHint": false },
            "description": "Arrange where docs live without touching their text; deletes nothing. `create_folder` (`name`, parent `folder`, `icon`, `color`; <=6 deep), `rename_folder` (`folder`, `name`), `move_folder` (`folder`, `into`), `file` (`docs` into `folder`, or out without it), `add_page`/`remove_page`/`reorder_pages` (pages of `parent`, 1 level), `link_translation`/`unlink_translation` (`docs[0]`, `parent`). Repeating one changes nothing. Text: `doc_edit`; archive or flag: `doc_annotate`. Returns where each now sits.",
            "inputSchema": shaped(json!({
                "properties": {
                    "action": { "type": "string", "enum": ["create_folder", "rename_folder", "move_folder", "file", "add_page", "remove_page", "reorder_pages", "link_translation", "unlink_translation"], "description": "What to arrange" },
                    "docs": { "type": "array", "items": { "type": "string" }, "minItems": 1, "description": "Doc IDs; one for translations or a placed `add_page`" },
                    "folder": { "type": "string", "description": "Folder name, path or ID" },
                    "into": { "type": "string", "description": "New parent folder; \"\" for the top" },
                    "parent": { "type": "string", "description": "Parent doc ID, or the primary doc of a translation" },
                    "position": { "type": "string", "enum": ["first", "last"], "description": "Where `add_page` puts it" },
                    "after": { "type": "string", "description": "Sibling page ID to follow" },
                    "before": { "type": "string", "description": "Sibling page ID to precede" },
                    "order": { "type": "array", "items": { "type": "string" }, "minItems": 2, "description": ">=2 page IDs of `parent` in reading order" },
                    "lang": { "type": "string", "description": "BCP-47 tag of `docs[0]` if its front matter lacks one" },
                    "name": { "type": "string", "description": "Folder name (<=40 chars)" },
                    "icon": { "type": "string", "description": "One emoji or icon name" },
                    "color": { "type": "string", "enum": FOLDER_COLORS, "description": "Folder color" }
                },
                "required": ["action"]
            }))
        }),
        json!({
            "name": "doc_annotate",
            "title": "Archive, flag, or summarize documents",
            "annotations": { "readOnlyHint": false, "destructiveHint": false, "idempotentHint": true, "openWorldHint": false },
            "description": "Set a doc's status, never its text. `archive`/`unarchive` when the person asks. `flag` asks the person to delete a doc or an idea (`sheet#heading`), the only removal path for agents: needs `reason` and `body`, plus `instead` for duplicate_of, moved or superseded; `unflag` lifts an agent's flag. `summarize` keeps an agent-only `summary` and `notes`. Several `docs` per call; nothing is deleted. Text: `doc_edit`; folders: `doc_organize`.",
            "inputSchema": shaped(json!({
                "properties": {
                    "action": { "type": "string", "enum": ["archive", "unarchive", "flag", "unflag", "summarize"], "description": "Status to set" },
                    "docs": { "type": "array", "items": { "type": "string" }, "minItems": 1, "description": "Doc IDs, or `sheet#heading` ideas" },
                    "folder": { "type": "string", "description": "Folder to file it in on (un)archive" },
                    "reason": { "type": "string", "enum": ["duplicate_of", "moved", "superseded", "wrong", "obsolete", "scratch"], "description": "Why it is flagged" },
                    "instead": { "type": "string", "description": "Doc or task ID that replaces it" },
                    "body": { "type": "string", "description": "How you know, in the person's language" },
                    "summary": { "type": "string", "description": "What the doc is for (<=2,000 chars)" },
                    "notes": { "type": "string", "description": "Agent notes on finding things or staleness (<=4,000 chars)" }
                },
                "required": ["action", "docs"]
            }))
        }),
    ]
}

fn file_tools() -> Vec<Value> {
    vec![json!({
        "name": "file_transfer",
        "title": "Attach, import, or export local files",
        "annotations": { "readOnlyHint": false, "destructiveHint": true, "idempotentHint": false, "openWorldHint": false },
        "description": "Copy files between Tisty and this computer: the only tool that touches local paths, and only under Downloads, Documents, Pictures, Desktop or temp. `attach` copies a file (<=650 MB) onto a task's journal or a doc's end. `import_doc` makes a doc from a `.md` (title: `title`, else its heading, else the file name; refused if the subject exists unless `anyway`); an exported task page replaces its task's page. `export_doc` writes a doc, its pages and files into a new subfolder of `path`, never over one. Returns what went where. Text you hold: `doc_create`.",
        "inputSchema": shaped(json!({
            "properties": {
                "action": { "type": "string", "enum": ["attach", "import_doc", "export_doc"], "description": "What to move" },
                "path": { "type": "string", "description": "Absolute path: the file (attach, import_doc) or the folder to export into (made if missing)" },
                "task": { "type": "string", "description": "Open task to `attach` to (or `doc`)" },
                "doc": { "type": "string", "description": "Doc ID to `attach` to or export" },
                "label": { "type": "string", "description": "Shown name (<=200 chars; default the file name)" },
                "title": { "type": "string", "description": "Imported doc's title (<=500 chars)" },
                "folder": { "type": "string", "description": "Folder for the imported doc" },
                "page_of": { "type": "string", "description": "Parent doc ID: import as its page" },
                "anyway": { "type": "boolean", "description": "Import even if a doc shares the subject" }
            },
            "required": ["action", "path"]
        }))
    })]
}

fn part_props() -> serde_json::Map<String, Value> {
    json!({
        "title": { "type": "string", "description": "Title" },
        "for": { "type": "string", "enum": ["agent", "person"], "description": "Owner" },
        "description": { "type": "string", "description": "Details" },
        "date": { "type": "string", "description": "Day ISO" },
        "deadline": { "type": "string", "description": "Due ISO" },
        "remind": { "type": "array", "items": { "type": "string" }, "description": "Ring times" },
        "priority": { "type": "string", "enum": ["do", "decide", "delegate", "minor"], "description": "Priority" },
        "list": { "type": "string", "description": "List name" },
        "new_list": { "type": "boolean", "description": "Make the list" },
        "tags": { "type": "array", "items": { "type": "string" }, "description": "Tags" },
        "steps": { "type": "array", "items": { "type": "string" }, "description": "Steps (<=100 chars)" },
        "source": { "type": "string", "description": "Origin ID/URL" },
        "repeat": { "type": "string", "description": "Repeat" },
        "until": { "type": "string", "description": "Repeat until" }
    })
    .as_object()
    .cloned()
    .unwrap_or_default()
}

// What a client is shown of an item: only the two fields it cannot do without, open to the rest.
fn named_item(required: &[&str]) -> Value {
    json!({
        "type": "object",
        "properties": {
            "title": { "type": "string" },
            "for": { "type": "string", "enum": ["agent", "person"] }
        },
        "required": required
    })
}

fn part_item(items: Items) -> Value {
    match items {
        Items::Named => named_item(&["title"]),
        Items::Whole => shaped(json!({
            "properties": Value::Object(part_props()),
            "required": ["title"]
        })),
    }
}

fn task_item(items: Items) -> Value {
    if let Items::Named = items {
        return named_item(&["title", "for"]);
    }
    let mut props = part_props();
    props.insert(
        "parts".into(),
        json!({ "type": "array", "items": part_item(items), "description": "Up to 32 subtasks" }),
    );
    props.insert(
        "part_of".into(),
        json!({ "type": "string", "description": "Parent task ID" }),
    );
    props.insert(
        "again".into(),
        json!({ "type": "boolean", "description": "Redo closed source" }),
    );
    shaped(json!({
        "properties": Value::Object(props),
        "required": ["title", "for"]
    }))
}

fn record_field() -> Value {
    shaped(json!({
        "description": "A PR, issue or pending item to file or update; the note's `body` says why",
        "properties": {
            "kind": { "type": "string", "enum": ["pr", "issue", "pending"], "description": "To file one" },
            "stage": { "type": "string", "enum": ["open", "failed", "fixed", "merged", "solved", "discarded"], "description": "open to file; failed, fixed, merged: PRs; solved: the rest" },
            "title": { "type": "string", "description": "Name; resent, renames it" },
            "url": { "type": "string", "description": "Link; resent, updates it" },
            "ref": { "type": "string", "description": "`ref`, to update one without `url`" },
            "repo": { "type": "string", "description": "PR repo `host/owner/name` without `url`" },
            "branch": { "type": "string", "description": "PR branch" },
            "commit": { "type": "string", "description": "PR head commit, full" }
        },
        "required": ["stage"]
    }))
}

fn table_ref_field() -> Value {
    json!({
        "anyOf": [{ "type": "integer" }, { "type": "string" }],
        "description": "1-based table number or the heading above it (omit if one)"
    })
}

fn kept_compaction_field() -> Value {
    json!({
        "type": "boolean",
        "description": "Keep an earlier compaction, when the person asks"
    })
}

fn on_a_task(fields: Value, also_required: &[&str]) -> Value {
    let mut properties = serde_json::Map::new();
    properties.insert(
        "task".into(),
        json!({ "type": "string", "description": "Open task ID" }),
    );
    if let Value::Object(more) = fields {
        properties.extend(more);
    }
    let mut required = vec!["task"];
    required.extend_from_slice(also_required);
    shaped(json!({ "properties": properties, "required": required }))
}
