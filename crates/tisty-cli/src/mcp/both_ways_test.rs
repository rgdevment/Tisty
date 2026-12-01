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
