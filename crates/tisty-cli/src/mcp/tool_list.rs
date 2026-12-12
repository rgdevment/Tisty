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
            "name": "workspace_resume",
            "title": "Resume workspace state and changes",
            "annotations": { "readOnlyHint": true, "destructiveHint": false, "idempotentHint": false, "openWorldHint": false },
            "description": "Call first in each session: where the workspace stands and what moved since your last call, and by whom. Returns lists, folders, top tags, counts, pressing tasks (overdue, today, due soon), newest docs, the open tasks you worked on, and a `cursor`. Writes nothing but your seen-mark. Open items with `workspace_read`; find others with `workspace_search`.",
            "inputSchema": shaped(json!({
                "properties": {
                    "since": { "type": "string", "description": "Earlier `cursor`, RFC 3339 time or YYYY-MM-DD day" }
                }
            }))
        }),
        json!({
            "name": "workspace_search",
            "title": "Search tasks, documents, and taxonomy",
            "annotations": { "readOnlyHint": true, "destructiveHint": false, "idempotentHint": true, "openWorldHint": false },
            "description": "Find open or archived tasks and docs by text, source, parent, list, folder, tag, owner or dates; `due` lists what is overdue, due today or soon, by date. Returns IDs, titles and a matching line, never bodies: open one with `workspace_read`. Search before creating. Task filters but `tag` exclude docs. `{}` gives lists, folders and tags; page with `after`.",
            "inputSchema": shaped(json!({
                "properties": {
                    "mode": { "type": "string", "enum": ["search", "source", "project", "folder", "taxonomy", "in_doc"] },
                    "query": { "type": "string" },
                    "doc": { "type": "string" },
                    "around": { "type": "integer", "description": "`in_doc` context lines (0-10)" },
                    "source": { "type": "string" },
                    "part_of": { "type": "string" },
                    "list": { "type": "string" },
                    "folder": { "type": "string" },
                    "tag": { "type": "string" },
                    "for": { "type": "string", "enum": ["agent", "person"] },
                    "due": { "type": "string", "enum": ["overdue", "today", "soon"], "description": "Open tasks: past due, due today, or a deadline within 3 days" },
                    "by_agent": { "type": "boolean" },
                    "said_done": { "type": "boolean" },
                    "from_source": { "type": "string" },
                    "date_from": { "type": "string", "description": "YYYY-MM-DD" },
                    "date_to": { "type": "string", "description": "YYYY-MM-DD" },
                    "scope": { "type": "string", "enum": ["open", "archive", "either"] },
                    "lines": { "type": "boolean" },
                    "limit": { "type": "integer" },
                    "after": { "type": "integer" }
                }
            }))
        }),
        json!({
            "name": "workspace_read",
            "title": "Read a task, document, card, or table",
            "annotations": { "readOnlyHint": true, "destructiveHint": false, "idempotentHint": true, "openWorldHint": false },
            "description": "Read one task or doc by an ID from `workspace_search` or `workspace_resume`; it does not search. Read before you edit: writes need what it returns. `task`: its index of state, steps, records and latest notes; `ref` opens one step, record or note, `full` every page and the trail (far larger). `doc`: the body and its `print`; past 12,000 chars an outline, then slices by `section`, `from`/`to` or `chars`. `view`: card, links, marks, table, versions, trail or markdown. Read-only.",
            "inputSchema": shaped(json!({
                "properties": {
                    "task": { "type": "string", "description": "Task ID, or its title if unique" },
                    "doc": { "type": "string" },
                    "view": { "type": "string", "enum": ["content", "card", "links", "marks", "table", "versions", "trail", "markdown"] },
                    "fields": { "type": "array", "items": { "type": "string" }, "description": "Index keys, e.g. state, steps; the notes are `journal`, the page `document`" },
                    "notes": { "type": "integer", "description": "Latest notes; 0: all, whole, to 40,000 chars" },
                    "only": { "type": "string", "enum": ["corrections"], "description": "With `view: \"trail\"`: what was set right" },
                    "ref": { "type": "string" },
                    "full": { "type": "boolean" },
                    "section": { "type": ["integer", "string"], "description": "Heading's `at` on the card, or its title" },
                    "from": { "type": "integer" },
                    "to": { "type": "integer" },
                    "chars": { "type": "integer" },
                    "cursor": { "type": "integer", "description": "Chunked read's `next`; trail/versions: entries to skip" },
                    "print": { "type": "string", "description": "Your last `print`: `unchanged` if same" },
                    "version": { "type": "string" },
                    "links": { "type": "string", "enum": ["cite", "mention", "structure", "tag", "uses", "all"] },
                    "table": table_ref_field(),
                    "limit": { "type": "integer" }
                }
            }))
        }),
        json!({
            "name": "workspace_help",
            "title": "Read Tisty rules, syntax, and help",
            "annotations": { "readOnlyHint": true, "destructiveHint": false, "idempotentHint": true, "openWorldHint": false },
            "description": "Read Tisty's own manual, not workspace data: workflow `rules`, `markdown` extensions or app `help`. Use it after a refusal you do not understand or before work of a kind new to this session (ideas, tables, a handoff); the server instructions hold the basics. No `topic` returns a short index; then fetch one topic or section. Static text; writes nothing; a `tisty-*` topic logs its name only.",
            "inputSchema": shaped(json!({
                "properties": {
                    "kind": { "type": "string", "enum": ["rules", "markdown", "help"], "description": "Default `rules`" },
                    "topic": { "type": "string", "description": "From the index: basics, tasks, documents, tidying, ideas, a section (`tasks/<section>`), a recipe (plan, catch-up, handoff, tidy), a `tisty-*` skill, or all" },
                    "lang": { "type": "string", "enum": ["en", "es"] }
                }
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
            "description": "Create a task, or up to 32 at once with `tasks`, each with one owner `for`: \"agent\" (you do and verify it) or \"person\" (only they can: pay, sign, decide). `date` is the planned day (the start, with a hard `deadline`); `list` an existing list, or a new one with `new_list` when the person asks; `part_of` hangs it under an open task and `parts` adds subtasks (1 level); `repeat` and `until` repeat it from `date`. With `source` a repeat writes nothing and returns the task that exists; `again` redoes a closed one. Returns each ID, its list and a link for the person; tags it #agent. Lasting reference: `doc_create`; existing tasks: `task_update`.",
            "inputSchema": shaped(json!({
                "properties": {
                    "title": { "type": "string" },
                    "for": { "type": "string", "enum": ["agent", "person"], "description": "Required: \"agent\" or \"person\"" },
                    "tasks": { "type": "array", "items": task_item(items), "description": "Each with this call's fields" },
                    "parts": { "type": "array", "items": part_item(items), "description": "Up to 32 subtasks, each with the task fields but `parts`; `for` defaults to the parent's" },
                    "part_of": { "type": "string" },
                    "description": { "type": "string" },
                    "date": { "type": "string", "description": "YYYY-MM-DD" },
                    "deadline": { "type": "string", "description": "YYYY-MM-DD" },
                    "remind": { "type": "array", "items": { "type": "string" }, "description": "YYYY-MM-DD HH:MM" },
                    "priority": { "type": "string", "enum": ["do", "decide", "delegate", "minor"], "description": "Eisenhower quadrant" },
                    "list": { "type": "string" },
                    "new_list": { "type": "boolean" },
                    "tags": { "type": "array", "items": { "type": "string" } },
                    "steps": { "type": "array", "items": { "type": "string" }, "description": "<=100 chars each" },
                    "source": { "type": "string" },
                    "again": { "type": "boolean" },
                    "repeat": { "type": "string", "description": "`week`, `2 weeks` or `month after done`" },
                    "until": { "type": "string" }
                }
            }))
        }),
        json!({
            "name": "task_update",
            "title": "Update open task metadata",
            "annotations": { "readOnlyHint": false, "destructiveHint": true, "idempotentHint": true, "openWorldHint": false },
            "description": "Change an open task's title, description, dates, reminders, priority, tags, list or parent, its owner, or who leads it. Steps/`state` via `task_edit_steps`, journal via `task_note`, done via `task_resolve`. `description` replaces whole (read first). Dates, priority and tags change on any open task when asked; null clears a date, `priority` or `part_of`. Returns what changed and, in `was`, what it replaced.",
            "inputSchema": on_a_task(
                json!({
                    "title": { "type": "string" },
                    "description": { "type": "string" },
                    "date": { "type": ["string", "null"], "description": "YYYY-MM-DD" },
                    "deadline": { "type": ["string", "null"], "description": "YYYY-MM-DD" },
                    "add_reminders": { "type": "array", "items": { "type": "string" } },
                    "remove_reminders": { "type": "array", "items": { "type": "string" } },
                    "priority": { "type": ["string", "null"], "enum": ["do", "decide", "delegate", "minor", null], "description": "Eisenhower quadrant; null clears" },
                    "add_tags": { "type": "array", "items": { "type": "string" } },
                    "remove_tags": { "type": "array", "items": { "type": "string" } },
                    "list": { "type": "string" },
                    "new_list": { "type": "boolean" },
                    "part_of": { "type": ["string", "null"] },
                    "lead": { "type": "boolean", "description": "true: you lead it; false: let it go" },
                    "for": { "type": "string", "enum": ["person", "agent"], "description": "person: hand yours to them; agent: ask for theirs" },
                    "body": { "type": "string", "description": "With `for`: why, for the person" }
                }),
                &[],
            )
        }),
        json!({
            "name": "task_edit_steps",
            "title": "Manage task steps and state",
            "annotations": { "readOnlyHint": false, "destructiveHint": true, "idempotentHint": false, "openWorldHint": false },
            "description": "Add, tick, untick, reword, discard, mark important, move, or remove/hand off steps on an open task, or set its page `state`; its metadata goes through `task_update`, notes through `task_note`. Fields by action: `add` `steps` (+`before`/`after`), `reword` `step`+`text`, `discard` `why`, `move` `step`+`before`/`after`, `remove` `to` or `to_person`. On `person` tasks `tick` is your word for them to confirm. Returns the steps left and the next call.",
            "inputSchema": on_a_task(
                json!({
                    "action": { "type": "string", "enum": ["add", "tick", "untick", "reword", "remove", "set_state", "discard", "undiscard", "important", "unimportant", "move"] },
                    "steps": { "type": "array", "items": { "type": "string" }, "description": "Refs or texts (<=100 chars to add); a note's ID to mark it" },
                    "step": { "type": "string", "description": "Ref or text" },
                    "before": { "type": "string" },
                    "after": { "type": "string" },
                    "why": { "type": "string" },
                    "text": { "type": "string" },
                    "to": { "type": "string", "description": "Task ID that takes them" },
                    "to_person": { "type": "boolean", "description": "`to_person: true` hands them to the person" },
                    "title": { "type": "string", "description": "Its title, if made" },
                    "state": { "type": "string" }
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
                    "action": { "type": "string", "enum": ["add", "reword"] },
                    "body": { "type": "string" },
                    "replaces": { "type": "string", "description": "ID of your note this supersedes" },
                    "note": { "type": "string" },
                    "step": { "type": "string" },
                    "important": { "type": "boolean", "description": "A decision, block or must-know: the index lists it" },
                    "record": record_field()
                }),
                &["action", "body"],
            )
        }),
        json!({
            "name": "task_resolve",
            "title": "Propose task completion or cancellation",
            "annotations": { "readOnlyHint": false, "destructiveHint": false, "idempotentHint": true, "openWorldHint": false },
            "description": "Propose how an open task ends, for the person to confirm in the window: `done`, `not_doing`, or `reopen` for a closed one; `withdraw` takes back your proposal they have not seen. It never closes, deletes or reopens: it files `body` as proof and marks the task said done, still open, until they decide. Refused, writing nothing, while a step is neither ticked nor discarded, an agent part is open (listed), a pending item is open or a PR failed, or if already proposed. Returns the mark, what waits on them and, first, what is not published. Later findings: `task_note`.",
            "inputSchema": on_a_task(
                json!({
                    "task": { "type": "string" },
                    "outcome": { "type": "string", "enum": ["done", "not_doing", "reopen", "withdraw"] },
                    "body": { "type": "string" },
                    "branch": { "type": "string" },
                    "pr": { "type": "string" },
                    "why": { "type": "string", "description": "With done: why what local git shows unpublished is not this task's" }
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
                    "body": { "type": "string" },
                    "folder": { "type": "string", "description": "Omit for the Ideas sheet" },
                    "page_of": { "type": "string", "description": "Parent doc ID" },
                    "translation_of": { "type": "string", "description": "Doc ID this translates" },
                    "lang": { "type": "string", "description": "BCP-47 tag" },
                    "anyway": { "type": "boolean" }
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
                    "doc": { "type": "string", "description": "Doc, task-page or task ID" },
                    "mode": { "type": "string", "enum": ["patch", "append", "rewrite", "compact", "digest_task_notes", "restore"], "description": "`digest_task_notes`: compact task-page notes" },
                    "content": { "type": "string", "description": "The text `patch`, `append` and `rewrite` write" },
                    "old": { "type": "string" },
                    "section": { "type": ["integer", "string"], "description": "Heading's `at` or title; a patch replaces what is under it, sub-headings too" },
                    "from": { "type": "integer" },
                    "to": { "type": "integer" },
                    "under": { "type": "string" },
                    "print": { "type": "string" },
                    "version": { "type": "string" },
                    "even_if_more": { "type": "boolean", "description": "To `restore`: undo newer edits too" },
                    "even_if_shorter": { "type": "boolean", "description": "To `rewrite`: allow big cuts; to a `section` patch: drop its sub-headings" },
                    "echo": { "type": "boolean" },
                    "person_asked": { "type": "boolean", "description": "To `compact` a doc the person began" },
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
                    "doc": { "type": "string" },
                    "action": { "type": "string", "enum": ["set", "add_row", "remove_row", "sort", "set_type", "rename_column", "add_column", "remove_column"] },
                    "table": table_ref_field(),
                    "row": { "anyOf": [{ "type": "integer" }, { "type": "string" }], "description": "1-based number or first-cell text" },
                    "column": { "anyOf": [{ "type": "integer" }, { "type": "string" }], "description": "1-based number or header" },
                    "value": { "type": "string" },
                    "values": { "type": "object", "additionalProperties": { "type": ["string", "number", "boolean"] }, "description": "Column title to value" },
                    "title": { "type": "string" },
                    "type": { "type": "string", "description": "Column type, e.g. `number` or `money USD sum`" },
                    "down": { "type": "boolean" },
                    "print": { "type": "string" },
                    "keep_compaction": kept_compaction_field()
                },
                "required": ["doc", "action"]
            }))
        }),
        json!({
            "name": "doc_organize",
            "title": "Organize folders, pages, and translations",
            "annotations": { "readOnlyHint": false, "destructiveHint": false, "idempotentHint": true, "openWorldHint": false },
            "description": "Arrange where docs live without touching their text; deletes nothing. `create_folder` (`name`, parent `folder`, `icon`, `color`; <=6 deep), `rename_folder` (`folder`, new `name`), `move_folder` (`name` into `folder`, \"\" for the top), `file` (`docs` into `folder`, or out without it), `add_page`/`remove_page`/`reorder_pages` (pages of `parent`, 1 level), `link_translation`/`unlink_translation` (`docs[0]`, `parent`). Repeating one changes nothing. Text: `doc_edit`; archive or flag: `doc_annotate`. Returns where each now sits.",
            "inputSchema": shaped(json!({
                "properties": {
                    "action": { "type": "string", "enum": ["create_folder", "rename_folder", "move_folder", "file", "add_page", "remove_page", "reorder_pages", "link_translation", "unlink_translation"] },
                    "docs": { "type": "array", "items": { "type": "string" } },
                    "folder": { "type": "string" },
                    "parent": { "type": "string", "description": "Parent doc ID, or a translation's primary" },
                    "position": { "type": "string", "enum": ["first", "last"] },
                    "after": { "type": "string" },
                    "before": { "type": "string" },
                    "order": { "type": "array", "items": { "type": "string" } },
                    "lang": { "type": "string", "description": "BCP-47 tag" },
                    "name": { "type": "string" },
                    "icon": { "type": "string", "description": "Emoji or icon name" },
                    "color": { "type": "string", "enum": FOLDER_COLORS }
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
                    "action": { "type": "string", "enum": ["archive", "unarchive", "flag", "unflag", "summarize"] },
                    "docs": { "type": "array", "items": { "type": "string" } },
                    "folder": { "type": "string" },
                    "reason": { "type": "string", "enum": ["duplicate_of", "moved", "superseded", "wrong", "obsolete", "scratch"] },
                    "instead": { "type": "string" },
                    "body": { "type": "string", "description": "In the person's language" },
                    "summary": { "type": "string" },
                    "notes": { "type": "string" }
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
        "description": "Copy files between Tisty and this computer: the only tool for local paths, and only under Downloads, Documents, Pictures, Desktop or temp. `attach` copies a file (<=650 MB) onto a task's journal or a doc's end. `import_doc` makes a doc from a `.md` (title: `title`, else its heading, else the file name; refused if the subject exists unless `anyway`); an exported task page replaces its task's page. `export_doc` writes a doc, its pages and files into a new subfolder of `path`, never over one. Returns what went where. Text you hold: `doc_create`.",
        "inputSchema": shaped(json!({
            "properties": {
                "action": { "type": "string", "enum": ["attach", "import_doc", "export_doc"] },
                "path": { "type": "string", "description": "Absolute file, or folder to export into" },
                "task": { "type": "string" },
                "doc": { "type": "string" },
                "label": { "type": "string" },
                "title": { "type": "string" },
                "folder": { "type": "string" },
                "page_of": { "type": "string", "description": "Parent doc ID" },
                "anyway": { "type": "boolean" }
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
        Items::Named => {
            let mut shown = named_item(&["title"]);
            shown["properties"]["steps"] = json!({ "type": "array", "items": { "type": "string" }, "description": "<=100 chars each" });
            shown["properties"]["tags"] = json!({ "type": "array", "items": { "type": "string" } });
            shown
        }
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
        "properties": {
            "kind": { "type": "string", "enum": ["pr", "issue", "pending"] },
            "stage": { "type": "string", "enum": ["open", "failed", "fixed", "merged", "solved", "discarded"], "description": "failed, fixed, merged: PRs; solved: the rest" },
            "title": { "type": "string" },
            "url": { "type": "string" },
            "ref": { "type": "string", "description": "To update one without `url`" },
            "repo": { "type": "string", "description": "`host/owner/name`, without `url`" },
            "branch": { "type": "string" },
            "commit": { "type": "string", "description": "Full hash" }
        },
        "required": ["stage"]
    }))
}

fn table_ref_field() -> Value {
    json!({
        "anyOf": [{ "type": "integer" }, { "type": "string" }],
        "description": "1-based number or heading above it"
    })
}

fn kept_compaction_field() -> Value {
    json!({ "type": "boolean" })
}

fn on_a_task(fields: Value, also_required: &[&str]) -> Value {
    let mut properties = serde_json::Map::new();
    properties.insert("task".into(), json!({ "type": "string" }));
    if let Value::Object(more) = fields {
        properties.extend(more);
    }
    let mut required = vec!["task"];
    required.extend_from_slice(also_required);
    shaped(json!({ "properties": properties, "required": required }))
}

#[cfg(test)]
#[path = "tool_list_test.rs"]
mod tests;
