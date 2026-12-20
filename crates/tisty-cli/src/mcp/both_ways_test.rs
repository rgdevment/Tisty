use super::*;

const ONE: &str = "01M7NC27JDW2R8VEASK8NYP628";
const TWO: &str = "01M7NC27JDW2R8VEASK8NYP629";

fn back(task: &str, doc: &str, from_task: bool, under: Option<&str>) -> Back {
    Back {
        task: task.parse().unwrap(),
        task_title: format!("Task {task}"),
        doc: doc.into(),
        doc_title: format!("Title {doc}"),
        under: under.map(str::to_string),
        from_task,
    }
}

fn mention(piece: Piece, card: bool) -> Mention {
    Mention {
        node: Node::Doc("a-0001".into()),
        card,
        quoted: false,
        piece,
        after: String::new(),
    }
}

#[test]
fn one_document_with_several_tasks_is_one_entry() {
    let backs = vec![
        back(ONE, "d-1", true, Some("Etapa 1")),
        back(TWO, "d-1", true, None),
    ];

    let listed = listed(&backs);

    assert_eq!(listed.as_array().unwrap().len(), 1);
    assert_eq!(listed[0]["doc"], json!("d-1"));
    assert_eq!(listed[0]["edit"], json!("doc"));
    assert_eq!(listed[0]["tasks"].as_array().unwrap().len(), 2);
    assert_eq!(listed[0]["tasks"][0]["under"], json!("Etapa 1"));
    assert!(listed[0]["tasks"][1].get("under").is_none());
}

#[test]
fn the_two_directions_for_one_document_stay_apart() {
    let backs = vec![back(ONE, "d-1", true, None), back(TWO, "d-1", false, None)];

    assert_eq!(grouped(&backs).len(), 2);
}

#[test]
fn the_sentence_names_three_documents_and_counts_the_rest() {
    let backs: Vec<Back> = (1..=4)
        .map(|n| back(ONE, &format!("d-{n}"), true, None))
        .collect();

    let said = sentence(&backs).unwrap();

    assert!(said.starts_with("Link each both ways, so one finds the other:"));
    assert!(said.contains("Title d-1") && said.contains("Title d-3"));
    assert!(!said.contains("Title d-4"));
    assert!(said.contains(", and 1 more document(s)"), "{said}");
    assert_eq!(listed(&backs).as_array().unwrap().len(), 4);
}

#[test]
fn nothing_owed_says_nothing() {
    assert_eq!(sentence(&[]), None);
}

#[test]
fn the_doc_side_call_is_a_task_note_with_the_card() {
    let one = back(ONE, "d-1", false, None);

    let call = one.call();

    assert_eq!(call["tool"], json!("task_note"));
    assert_eq!(call["arguments"]["action"], json!("add"));
    assert!(
        call["arguments"]["body"]
            .as_str()
            .unwrap()
            .starts_with("![Title d-1](tisty:doc/d-1)")
    );
}

#[test]
fn the_task_side_call_appends_the_card_under_the_heading() {
    let one = back(ONE, "d-1", true, Some("Etapa 1"));

    let call = one.call();

    assert_eq!(call["tool"], json!("doc_edit"));
    assert_eq!(call["arguments"]["mode"], json!("append"));
    assert_eq!(call["arguments"]["under"], json!("Etapa 1"));
    assert_eq!(
        call["arguments"]["content"],
        json!(format!("![Task {ONE}](tisty:task/{ONE})"))
    );
}

#[test]
fn a_heading_matches_exactly_and_never_as_the_start_of_a_longer_word() {
    let body = "# Plan

## Etapa 10

## Etapa 1 · Inventario

## Etapa 1
";

    assert_eq!(
        section_in(body, " § Etapa 1 · Inventario."),
        Some("Etapa 1 · Inventario".into())
    );
    assert_eq!(section_in(body, " § Etapa 1"), Some("Etapa 1".into()));
    assert_eq!(section_in(body, " § Etapa 10"), Some("Etapa 10".into()));
    assert_eq!(section_in(body, " § Etapa 100"), None);
    assert_eq!(section_in(body, " sin signo"), None);
}

#[test]
fn a_closing_quote_before_the_marker_is_skipped() {
    let body = "# Plan

## Etapa 1 · Inventario
";

    for after in [
        "\" § Etapa 1 · Inventario.",
        "» § Etapa 1 · Inventario.",
        "” § Etapa 1 · Inventario.",
    ] {
        assert_eq!(
            section_in(body, after),
            Some("Etapa 1 · Inventario".into()),
            "{after}"
        );
    }
}

#[test]
fn only_a_card_in_notes_counts_but_any_link_in_a_description() {
    let task = Node::Task(ONE.parse().unwrap());
    let doc = Node::Doc("d-1".into());

    assert!(!in_passing(&task, &mention(Piece::Description, false)));
    assert!(in_passing(&task, &mention(Piece::Journal, false)));
    assert!(!in_passing(&task, &mention(Piece::Journal, true)));
    assert!(in_passing(&doc, &mention(Piece::Body, false)));
    assert!(!in_passing(&doc, &mention(Piece::Body, true)));
}

#[test]
fn a_write_aims_only_when_the_field_or_a_nested_one_holds_a_link() {
    let link = "see [x](tisty:doc/a-1)";
    assert!(aims(&json!({ "description": link }), "description"));
    assert!(aims(
        &json!({ "description": "plain" , "parts": [{ "description": link }] }),
        "description"
    ));
    assert!(aims(
        &json!({ "tasks": [{ "parts": [{ "description": link }] }] }),
        "description"
    ));
    assert!(!aims(&json!({ "description": "plain" }), "description"));
    assert!(!aims(&json!({ "body": link }), "description"));
}

#[test]
fn a_heading_shorter_in_bytes_than_a_multibyte_text_does_not_panic() {
    let body = "# Plan

## Historial

### Etapa 1 · Inventario
";

    assert_eq!(
        section_in(body, " § Etapa 1 · Inventario."),
        Some("Etapa 1 · Inventario".into())
    );
}

#[test]
fn an_accented_heading_matches() {
    let body = "# Plan

## Diseño
";

    assert_eq!(section_in(body, " § Diseño"), Some("Diseño".into()));
    assert_eq!(section_in(body, " § Diseñ"), None);
}

struct Home {
    _room: tempfile::TempDir,
    paths: Paths,
}

fn persons(paths: &Paths, ops: Vec<tisty_core::Op>) {
    let config = tisty_core::Config::load_or_init(paths).unwrap();
    tisty_core::Store::open(paths.store(), config.device_id.clone())
        .unwrap()
        .signing_with(tisty_core::signing::mine(paths, &config.device_id))
        .append_batch_tagged(ops, false, false)
        .unwrap();
}

fn home() -> Home {
    let room = tempfile::tempdir().unwrap();
    let paths = Paths::new(room.path().join("data"), room.path().join("config"));
    persons(&paths, tisty_core::model::sown("en"));
    tisty_core::agent::register(&paths).unwrap();
    Home { _room: room, paths }
}

impl Home {
    fn task(&self, title: &str) -> TaskId {
        let id = ulid::Ulid::generate();
        persons(
            &self.paths,
            vec![tisty_core::Op::TaskAdd {
                id,
                d: tisty_core::event::TaskAdd::new(title, "a0"),
            }],
        );
        id
    }

    fn describe(&self, id: TaskId, body: &str) {
        persons(
            &self.paths,
            vec![tisty_core::Op::TaskDescribe {
                id,
                d: tisty_core::event::Body {
                    body: Some(body.to_string()),
                },
            }],
        );
    }

    fn note(&self, id: TaskId, body: &str) {
        persons(
            &self.paths,
            vec![tisty_core::Op::TaskLog {
                id,
                d: tisty_core::event::LogAdd::new(ulid::Ulid::generate(), body.to_string()),
            }],
        );
    }

    fn step(&self, id: TaskId, text: &str) {
        persons(
            &self.paths,
            vec![tisty_core::Op::StepAdd {
                id,
                d: tisty_core::event::StepAdd {
                    step: ulid::Ulid::generate(),
                    text: text.to_string(),
                    order: "a0".into(),
                },
            }],
        );
    }

    fn add_doc(&self, body: &str, task_of: Option<TaskId>) -> String {
        let config = tisty_core::Config::load_or_init(&self.paths).unwrap();
        let made = tisty_core::docs::create(&self.paths.docs(), &config.device_id, body).unwrap();
        persons(
            &self.paths,
            vec![tisty_core::Op::DocAdd {
                id: ulid::Ulid::generate(),
                d: tisty_core::event::DocAdd {
                    file: made.id.clone(),
                    order: "a0".into(),
                    task_of,
                    said: Some(tisty_core::event::Said::of(body).agreed()),
                    ..Default::default()
                },
            }],
        );
        made.id
    }

    fn doc(&self, body: &str) -> String {
        self.add_doc(body, None)
    }

    fn page(&self, task: TaskId, body: &str) -> String {
        self.add_doc(body, Some(task))
    }

    fn rewrite(&self, file: &str, body: &str) {
        tisty_core::docs::write(&self.paths.docs(), file, body).unwrap();
    }

    fn lock(&self, file: &str) {
        let id = self
            .state()
            .docs
            .values()
            .find(|one| one.file == file)
            .unwrap()
            .id;
        persons(&self.paths, vec![tisty_core::Op::DocLock { id }]);
    }

    fn done(&self, id: TaskId) {
        persons(
            &self.paths,
            vec![tisty_core::Op::TaskDone { id, filled: false }],
        );
    }

    fn state(&self) -> State {
        Seen::of(&self.paths).unwrap().state
    }

    fn doc_id(&self, file: &str) -> String {
        self.state()
            .docs
            .values()
            .find(|one| one.file == file)
            .unwrap()
            .id
            .to_string()
    }
}

const DESIGN: &str = "# Despensa: diseño\n\n## Etapas\n\n### Etapa 1 · Inventario\n\nQué hay.\n";

fn card_of_task(id: TaskId, title: &str) -> String {
    format!("![{title}](tisty:task/{id})")
}

fn card_of_doc(file: &str, title: &str) -> String {
    format!("![{title}](tisty:doc/{file})")
}

fn through_task(home: &Home, id: TaskId, field: &str, text: &str) -> Vec<Back> {
    let sent = json!({ "task": id.to_string(), field: text });
    let held = before(&home.paths, "task_update", &sent, field).unwrap();
    home.describe(id, text);
    after(&home.paths, "task_update", &json!({}), held)
}

fn through_doc(home: &Home, doc: &str, card: &str, body: &str) -> Vec<Back> {
    let sent = json!({ "doc": doc, "mode": "append", "content": card });
    let held = before(&home.paths, "doc_edit", &sent, "content").unwrap();
    home.rewrite(doc, body);
    after(&home.paths, "doc_edit", &json!({}), held)
}

#[test]
fn a_task_naming_a_document_by_link_and_section_owes_the_card_under_it() {
    let home = home();
    let doc = home.doc(DESIGN);
    let task = home.task("Build it");
    let text = format!("Sigue [el plan](tisty:doc/{doc}) § Etapa 1 · Inventario.");

    let backs = through_task(&home, task, "description", &text);

    assert_eq!(backs.len(), 1);
    assert_eq!(backs[0].task, task);
    assert_eq!(backs[0].task_title, "Build it");
    assert_eq!(backs[0].doc, doc);
    assert_eq!(backs[0].doc_title, "Despensa: diseño");
    assert_eq!(backs[0].under.as_deref(), Some("Etapa 1 · Inventario"));
    assert!(backs[0].from_task);
}

#[test]
fn a_task_naming_a_document_by_bare_id_or_quoted_title() {
    let home = home();
    let doc = home.doc(DESIGN);
    let by_id = home.task("By id");
    let by_title = home.task("By title");

    let first = through_task(
        &home,
        by_id,
        "description",
        &format!("Mira {doc} y [x](tisty:doc/{doc}) ya."),
    );
    let second = through_task(
        &home,
        by_title,
        "description",
        "Lleva a cabo \"Despensa: diseño\" [y](tisty:doc/nope-0001).",
    );

    assert_eq!(first.len(), 1);
    assert_eq!(second.len(), 1);
    assert_eq!(second[0].under, None);
}

#[test]
fn nothing_is_owed_when_the_write_aims_nowhere() {
    let home = home();
    let task = home.task("Plain");

    let sent = json!({ "task": task.to_string(), "description": "plain" });

    assert!(before(&home.paths, "task_update", &sent, "description").is_none());
}

#[test]
fn a_reverse_link_already_in_the_document_owes_nothing() {
    let home = home();
    let task = home.task("Build it");
    let doc = home.doc(&format!("{DESIGN}\n{}\n", card_of_task(task, "Build it")));

    let backs = through_task(
        &home,
        task,
        "description",
        &format!("[plan](tisty:doc/{doc})"),
    );

    assert!(backs.is_empty());
}

#[test]
fn a_document_already_named_before_the_write_owes_nothing_new() {
    let home = home();
    let doc = home.doc(DESIGN);
    let task = home.task("Build it");
    let text = format!("[plan](tisty:doc/{doc})");
    home.describe(task, &text);

    let backs = through_task(&home, task, "description", &format!("{text} más."));

    assert!(backs.is_empty());
}

#[test]
fn a_locked_document_and_a_task_page_owe_nothing_to_the_task_side() {
    let home = home();
    let locked = home.doc(DESIGN);
    home.lock(&locked);
    let task = home.task("Build it");
    let owner = home.task("Owner");
    let page = home.page(owner, "# Page\n");

    let on_locked = through_task(
        &home,
        task,
        "description",
        &format!("[p](tisty:doc/{locked})"),
    );
    let on_page = through_task(
        &home,
        task,
        "description",
        &format!("[p](tisty:doc/{page})"),
    );

    assert!(on_locked.is_empty());
    assert!(on_page.is_empty());
}

#[test]
fn a_document_citing_an_open_task_with_a_card_owes_the_note_on_the_task() {
    let home = home();
    let task = home.task("Build it");
    let doc = home.doc(DESIGN);
    let card = card_of_task(task, "Build it");

    let backs = through_doc(&home, &doc, &card, &format!("{DESIGN}\n{card}\n"));

    assert_eq!(backs.len(), 1);
    assert!(!backs[0].from_task);
    assert_eq!(backs[0].task, task);
    assert_eq!(backs[0].doc, doc);
    assert_eq!(backs[0].under, None);
}

#[test]
fn a_document_with_a_plain_mention_or_a_closed_task_owes_nothing() {
    let home = home();
    let open = home.task("Open one");
    let closed = home.task("Closed one");
    home.done(closed);
    let doc = home.doc(DESIGN);

    let plain = through_doc(
        &home,
        &doc,
        &card_of_task(open, "x"),
        &format!("{DESIGN}\nvéase {open} aquí.\n"),
    );
    let shut = through_doc(
        &home,
        &doc,
        &card_of_task(closed, "x"),
        &format!("{DESIGN}\n{}\n", card_of_task(closed, "Closed one")),
    );

    assert!(plain.is_empty());
    assert!(shut.is_empty());
}

#[test]
fn a_task_already_cited_before_the_doc_write_is_not_asked_again() {
    let home = home();
    let task = home.task("Build it");
    let card = card_of_task(task, "Build it");
    let doc = home.doc(&format!("{DESIGN}\n{card}\n"));

    let backs = through_doc(&home, &doc, &card, &format!("{DESIGN}\n{card}\n\nmás.\n"));

    assert!(backs.is_empty());
}

#[test]
fn a_task_already_naming_the_document_leaves_the_doc_quiet() {
    let home = home();
    let doc = home.doc(DESIGN);
    let task = home.task("Build it");
    home.note(task, &card_of_doc(&doc, "Despensa"));
    home.step(task, "mira el plan");
    let card = card_of_task(task, "Build it");

    let backs = through_doc(&home, &doc, &card, &format!("{DESIGN}\n{card}\n"));

    assert!(backs.is_empty());
}

#[test]
fn a_task_page_with_the_card_counts_as_the_task_naming_the_document() {
    let home = home();
    let doc = home.doc(DESIGN);
    let task = home.task("Build it");
    home.page(
        task,
        &format!("# Page\n\n{}\n", card_of_doc(&doc, "Despensa")),
    );
    let seen = Seen::of(&home.paths).unwrap();

    let said = seen.said_of(&seen.state.tasks[&task]);
    let written = seen.written(&Node::Task(task));

    assert!(
        said.iter()
            .any(|(text, piece)| text.contains(&doc) && *piece == Piece::Journal)
    );
    assert!(
        written
            .iter()
            .any(|one| one.node == Node::Doc(doc.clone()) && one.card)
    );
}

#[test]
fn a_task_that_does_not_exist_names_nothing() {
    let home = home();
    let seen = Seen::of(&home.paths).unwrap();

    assert!(seen.written(&Node::Task(ulid::Ulid::generate())).is_empty());
    assert!(seen.written(&Node::Doc("nope-0001".into())).is_empty());
}

#[test]
fn the_ties_are_kept_once_and_quoted_titles_are_no_tie() {
    let home = home();
    let doc = home.doc(DESIGN);
    let task = home.task("Build it");
    home.describe(
        task,
        &format!("[a](tisty:doc/{doc}) y \"Despensa: diseño\""),
    );
    let seen = Seen::of(&home.paths).unwrap();

    let first = seen.ties_of(&Node::Task(task));
    let again = seen.ties_of(&Node::Task(task));

    assert_eq!(first, again);
    assert_eq!(first, BTreeSet::from([Node::Doc(doc.clone())]));
    assert_eq!(seen.ties.borrow().len(), 1);
    assert!(seen.names(&Node::Task(task)).contains(&Node::Doc(doc)));
}

#[test]
fn a_task_creation_names_what_the_new_tasks_write() {
    let home = home();
    let doc = home.doc(DESIGN);
    let sent = json!({ "title": "x", "description": format!("[a](tisty:doc/{doc})") });
    let held = before(&home.paths, "task_create", &sent, "description").unwrap();
    assert!(held.holder.is_none());
    let one = home.task("One");
    let part = home.task("Part");
    let two = home.task("Two");
    for id in [one, part, two] {
        home.describe(id, &format!("[a](tisty:doc/{doc})"));
    }
    let answer = json!({ "structuredContent": {
        "proposed": true,
        "id": one.to_string(),
        "parts": [{ "id": part.to_string() }, { "id": "nope" }],
        "tasks": [{ "proposed": true, "id": two.to_string() }, { "proposed": false, "id": "zzz" }],
    }});

    let backs = after(&home.paths, "task_create", &answer, held);

    assert_eq!(backs.len(), 3);
    assert!(backs.iter().all(|one| one.doc == doc && one.from_task));
    assert_eq!(listed(&backs)[0]["tasks"].as_array().unwrap().len(), 3);
}

#[test]
fn a_created_document_citing_an_open_task_by_card_owes_the_note() {
    let home = home();
    let task = home.task("Build it");
    let card = card_of_task(task, "Build it");
    let sent = json!({ "name": "x", "content": card });
    let held = before(&home.paths, "doc_create", &sent, "content").unwrap();
    let doc = home.doc(&format!("{DESIGN}\n{card}\n"));

    let backs = after(
        &home.paths,
        "doc_create",
        &json!({ "structuredContent": { "doc": doc } }),
        held,
    );

    assert_eq!(backs.len(), 1);
    assert!(!backs[0].from_task);
}

#[test]
fn a_tool_that_creates_nothing_owes_nothing() {
    let home = home();
    let held = Before {
        holder: None,
        named: BTreeSet::new(),
    };

    assert!(
        after(
            &home.paths,
            "doc_create",
            &json!({ "structuredContent": {} }),
            held
        )
        .is_empty()
    );
    assert!(made("other", &json!({})).is_empty());
    assert!(
        made(
            "task_create",
            &json!({ "structuredContent": { "proposed": false, "id": "x" } })
        )
        .is_empty()
    );
}

#[test]
fn the_holder_is_the_task_its_page_or_the_document_the_write_names() {
    let home = home();
    let task = home.task("Build it");
    let doc = home.doc(DESIGN);
    let page = home.page(task, "# Page\n");
    let state = home.state();
    let by = |tool: &str, sent: Value| holder_of(&state, tool, &sent);

    assert_eq!(by("task_create", json!({ "task": task.to_string() })), None);
    assert_eq!(by("doc_create", json!({ "doc": doc })), None);
    assert_eq!(
        by("task_note", json!({ "task": task.to_string() })),
        Some(Node::Task(task))
    );
    assert_eq!(by("task_note", json!({ "task": "zzz" })), None);
    assert_eq!(
        by("doc_edit", json!({ "doc": format!(" {task} ") })),
        Some(Node::Task(task))
    );
    assert_eq!(
        by("doc_edit", json!({ "doc": page })),
        Some(Node::Task(task))
    );
    assert_eq!(
        by(
            "doc_edit",
            json!({ "doc": tisty_core::task_docs::file_at(task, 1) })
        ),
        Some(Node::Task(task))
    );
    assert_eq!(
        by("doc_edit", json!({ "doc": doc })),
        Some(Node::Doc(doc.clone()))
    );
    assert_eq!(by("doc_edit", json!({ "doc": "nope-0001" })), None);
    assert_eq!(by("doc_edit", json!({})), None);
}

#[test]
fn a_link_aims_at_a_task_a_task_page_or_a_document_by_file_or_id() {
    let home = home();
    let task = home.task("Build it");
    let doc = home.doc(DESIGN);
    let page = home.page(task, "# Page\n");
    let state = home.state();
    let doc_id = home.doc_id(&doc);

    assert_eq!(
        aimed(&state, &format!("tisty:task/{task}#x")),
        Some(Node::Task(task))
    );
    assert_eq!(aimed(&state, "tisty:task/zzz"), None);
    assert_eq!(aimed(&state, "https://example.com"), None);
    assert_eq!(
        aimed(&state, &format!("tisty:doc/{doc}#h")),
        Some(Node::Doc(doc.clone()))
    );
    assert_eq!(
        aimed(&state, &format!("tisty:doc/{doc_id}")),
        Some(Node::Doc(doc.clone()))
    );
    assert_eq!(
        aimed(
            &state,
            &format!("tisty:doc/{}", tisty_core::task_docs::file_at(task, 1))
        ),
        Some(Node::Task(task))
    );
    assert_eq!(
        aimed(&state, &format!("tisty:doc/{page}")),
        Some(Node::Task(task))
    );
    assert_eq!(aimed(&state, "tisty:doc/nope-0001"), None);
}

#[test]
fn the_writable_document_is_a_plain_unlocked_one() {
    let home = home();
    let doc = home.doc(DESIGN);
    let locked = home.doc(DESIGN);
    home.lock(&locked);
    let task = home.task("Owner");
    let page = home.page(task, "# Page\n");
    let state = home.state();

    assert!(writable(&home.paths, &state, &doc).is_some());
    assert!(writable(&home.paths, &state, &locked).is_none());
    assert!(writable(&home.paths, &state, &page).is_none());
    assert!(writable(&home.paths, &state, "nope-0001").is_none());
    assert_eq!(
        title_of(writable(&home.paths, &state, &doc).unwrap()),
        "Despensa: diseño"
    );
}

#[test]
fn text_is_read_for_bare_ids_titles_and_links() {
    let home = home();
    let doc = home.doc(DESIGN);
    let task = home.task("Build it");
    let other = home.task("Other one");
    let seen = Seen::of(&home.paths).unwrap();
    let text = format!(
        "Ve {task} y {doc} y \"Despensa: diseño\" y [[wiki]] y \"Build it\" y {} y [x](tisty:doc/nope-0001) y {other}\nlinea 2",
        card_of_task(other, "Other one"),
    );
    let mut found = Vec::new();

    seen.read_in(&text, Piece::Body, &Node::Task(other), &mut found);

    let nodes: Vec<&Node> = found.iter().map(|one| &one.node).collect();
    assert!(nodes.contains(&&Node::Task(task)));
    assert!(nodes.contains(&&Node::Doc(doc.clone())));
    assert!(!nodes.contains(&&Node::Task(other)));
    assert!(found.iter().any(|one| one.quoted));
    assert_eq!(seen.by_id("zzz"), None);
    assert_eq!(seen.by_title("no such"), None);
    assert_eq!(seen.by_title("Build it"), Some(Node::Task(task)));
    assert_eq!(seen.by_title("Despensa: diseño"), Some(Node::Doc(doc)));
}

#[test]
fn the_rest_of_a_line_stops_at_the_break_or_the_end() {
    assert_eq!(rest_of_line("ab cd\nef", 2), " cd");
    assert_eq!(rest_of_line("ab cd", 2), " cd");
}

#[test]
fn every_way_of_saying_what_is_owed_reads_differently() {
    let one_task = [back(ONE, "d-1", true, Some("Etapa 1"))];
    let one_task_free = [back(ONE, "d-1", true, None)];
    let several = [back(ONE, "d-1", true, None), back(TWO, "d-1", true, None)];
    let one_doc = [back(ONE, "d-1", false, None)];
    let many_docs = [back(ONE, "d-1", false, None), back(TWO, "d-1", false, None)];
    let pick = |backs: &[Back]| said(&grouped(backs)[0]);

    assert!(pick(&one_task).contains("put its card under \"Etapa 1\""));
    assert!(pick(&one_task_free).contains("and `under` that heading"));
    assert!(pick(&several).contains("does not cite 2 of these tasks"));
    assert!(pick(&one_doc).contains("does not name the document"));
    assert!(pick(&many_docs).contains("2 tasks the document"));
}

#[test]
fn a_group_of_more_than_ten_tasks_counts_the_rest_and_ten_groups_are_shown() {
    let tasks: Vec<Back> = (0..12).map(|_| back(ONE, "d-1", true, None)).collect();
    let docs: Vec<Back> = (0..12)
        .map(|n| back(ONE, &format!("d-{n}"), false, None))
        .collect();

    let big = listed(&tasks);
    let wide = listed(&docs);

    assert_eq!(big[0]["tasks"].as_array().unwrap().len(), 10);
    assert_eq!(big[0]["tasks_more"], json!(2));
    assert_eq!(wide.as_array().unwrap().len(), 10);
    assert_eq!(wide[0]["edit"], json!("task"));
    assert!(wide[0].get("tasks_more").is_none());
}
