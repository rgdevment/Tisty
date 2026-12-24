use serde_json::json;

use super::*;

fn sheet_with_a_mark(room: &Room, who: &Installed) -> (Doc, Idea) {
    let doc = ideas_sheet(room, who);
    let idea = brainstorm::ideas_on(&room.body(&doc)).remove(0);
    crate::held(&room.session)
        .commit(Op::IdeaFlag {
            id: doc.id,
            idea: idea.clone(),
            d: Flag::new("Is this still so?"),
        })
        .unwrap();
    (doc, idea)
}

#[test]
fn a_field_the_method_does_not_know_is_invalid_and_writes_nothing() {
    let room = room();
    let who = official("ideas", Reach::Everything);
    let doc = room.doc(OLD);
    let print = room.print(&who, &doc);
    let (sheet, idea) = sheet_with_a_mark(&room, &who);
    let ideas = room.body(&sheet);
    let calls = [
        (
            Method::DocsUpdate,
            json!({"id": doc.file, "print": print, "text": "new"}),
        ),
        (Method::DocsAppend, json!({"id": doc.file, "text": "more"})),
        (
            Method::DocsAddEntry,
            json!({"kind": "ideas", "title": "Ideas", "text": "another"}),
        ),
        (Method::DocsCreate, json!({"text": "made"})),
        (
            Method::DocsUnflag,
            json!({"doc": sheet.file, "heading": idea.heading, "text": idea.text}),
        ),
    ];

    for (method, args) in &calls {
        for extra in [json!("x"), Value::Null] {
            let mut more = args.clone();
            more["extra"] = extra;
            let refused = room.run(&who, *method, more).unwrap_err();
            assert_eq!(refused, Refused::Invalid, "{method:?}");
        }
    }

    assert_eq!(room.body(&doc), OLD);
    assert_eq!(room.body(&sheet), ideas);
    assert_eq!(room.count(), 2);
    assert_ne!(room.read(&who, &sheet)["ideasFlagged"], json!([]));
    for (method, args) in calls {
        assert!(room.run(&who, method, args).is_ok(), "{method:?}");
    }
}

#[test]
fn args_that_are_not_an_object_are_invalid() {
    let room = room();

    for args in [Value::Null, json!("text"), json!(["text"])] {
        let refused = room.run(&scribe(), Method::DocsCreate, args.clone());

        assert_eq!(refused.unwrap_err(), Refused::Invalid, "{args}");
    }
    assert_eq!(room.count(), 0);
}

#[test]
fn append_takes_neither_a_kind_nor_a_type() {
    let room = room();
    let doc = room.doc(OLD);

    for field in ["kind", "type"] {
        let mut alone = json!({"text": "x"});
        alone[field] = json!("diary");
        let mut beside = alone.clone();
        beside["id"] = json!(doc.file);

        for args in [alone, beside] {
            let refused = room.run(&diary_only(), Method::DocsAppend, args.clone());

            assert_eq!(refused.unwrap_err(), Refused::Invalid, "{args}");
        }
    }
    assert_eq!(room.body(&doc), OLD);
    assert_eq!(room.count(), 1);
}

#[test]
fn an_entry_takes_neither_the_old_fields_nor_an_id() {
    let room = room();

    for field in ["kind", "as", "id"] {
        let mut args = json!({"kind": "diary", "text": "x"});
        args[field] = json!("note");

        let refused = room.run(&diary_only(), Method::DocsAddEntry, args);

        assert_eq!(refused.unwrap_err(), Refused::Invalid, "{field}");
    }
    assert_eq!(room.count(), 0);
}

#[test]
fn a_note_that_is_not_a_boolean_is_invalid() {
    let room = room();

    for note in [json!("note"), json!("true"), json!(1), json!([true])] {
        let args = json!({"kind": "diary", "note": note, "text": "x"});

        let refused = room.run(&diary_only(), Method::DocsAddEntry, args);

        assert_eq!(refused.unwrap_err(), Refused::Invalid, "{note}");
    }
    assert_eq!(room.count(), 0);
}

#[test]
fn a_note_said_false_is_the_same_as_not_sent() {
    let room = room();
    let day = json!({"kind": "diary", "note": false, "text": "a plain entry"});
    let ideas = json!({"kind": "ideas", "note": false, "title": "Ideas", "text": "an idea"});

    let page = room
        .run(&diary_only(), Method::DocsAddEntry, day)
        .unwrap()
        .said;
    let sheet = room
        .run(&scribe(), Method::DocsAddEntry, ideas)
        .unwrap()
        .said;

    let body = room.text_of(&page);
    assert!(body.contains("a plain entry"), "{body}");
    assert_eq!(brainstorm::ideas(&body), 0);
    assert!(room.text_of(&sheet).contains("an idea"));
}

#[test]
fn an_entry_with_a_text_over_the_most_a_document_holds_is_invalid_not_too_big() {
    let room = room();
    let huge = "a".repeat(BODY_AT_MOST as usize + 1);

    assert_eq!(
        room.diary(&diary_only(), &huge).unwrap_err(),
        Refused::Invalid
    );
    assert_eq!(
        room.jot(&scribe(), "Ideas", &huge).unwrap_err(),
        Refused::Invalid
    );
    assert_eq!(room.count(), 0);
}

#[test]
fn an_entry_on_a_page_that_takes_no_more_is_unfit_not_too_big() {
    let room = room();
    let who = diary_only();
    let said = room.diary(&who, "first").unwrap().said;
    let page = room.doc_of(&said["id"]);
    let was = room.body(&page);
    let filler = "a".repeat(BODY_AT_MOST as usize - was.len() - 20);
    room.person_writes(&page, &format!("{was}\n{filler}\n"));
    let full = room.body(&page);

    let refused = room.diary(&who, &"b".repeat(100));

    assert_eq!(refused.unwrap_err(), Refused::Unfit);
    assert_eq!(room.body(&page), full);
}

#[test]
fn a_document_whose_file_cannot_be_read_is_failed_not_missing() {
    let room = room();
    let who = scribe();
    let doc = room.doc(OLD);
    let print = room.print(&who, &doc);
    let at = room.paths().docs().join(format!("{}.md", doc.file));
    std::fs::write(&at, [0xff, 0xfe, 0xfd]).unwrap();
    let args = json!({"id": doc.file, "print": print, "text": "x"});

    let whole = room.run(&who, Method::DocsUpdate, args).unwrap_err();
    let more = room.append(&who, &doc, "x").unwrap_err();

    assert_eq!((whole, more), (Refused::Failed, Refused::Failed));
    assert_eq!(std::fs::read(&at).unwrap(), [0xff, 0xfe, 0xfd]);
}

fn lift(doc: &Doc, idea: &Idea) -> Value {
    json!({"doc": doc.file, "heading": idea.heading, "text": idea.text})
}

#[test]
fn lifting_a_mark_that_is_not_there_is_missing_and_writes_nothing() {
    let room = room();
    let who = scribe();
    let (sheet, idea) = sheet_with_a_mark(&room, &who);
    let other = Idea {
        heading: idea.heading.clone(),
        text: "Never marked".into(),
    };
    let before = room.log().len();

    let refused = room.run(&who, Method::DocsUnflag, lift(&sheet, &other));
    assert_eq!(refused.unwrap_err(), Refused::Missing);
    assert_eq!(room.log().len(), before);

    let lifted = room.run(&who, Method::DocsUnflag, lift(&sheet, &idea));
    assert!(lifted.unwrap().told);
    let again = room.run(&who, Method::DocsUnflag, lift(&sheet, &idea));
    assert_eq!(again.unwrap_err(), Refused::Missing);
}

#[test]
fn a_locked_sheet_keeps_its_marks_even_from_who_may_read_locked_documents() {
    let room = room();
    let who = plugin(
        WRITER,
        Provenance::Loose,
        Reach::Everything,
        &["docs.locked"],
    );
    let (sheet, idea) = sheet_with_a_mark(&room, &who);
    room.lock(sheet.id);
    let before = room.log().len();

    let refused = room.run(&who, Method::DocsUnflag, lift(&sheet, &idea));

    assert_eq!(refused.unwrap_err(), Refused::Locked);
    assert_eq!(room.log().len(), before);
}

#[test]
fn the_print_comes_only_with_the_whole_document_and_never_with_a_part_of_it() {
    let room = room();
    let who = scribe();
    let short = room.doc(OLD);
    let long = room.doc(&format!(
        "# Long\n\n{}",
        "word ".repeat(crate::plugin_bridge::LONGEST_BODY / 4)
    ));
    let read = |doc: &Doc, after: Option<&Value>| {
        let mut args = json!({"id": doc.file});
        if let Some(after) = after {
            args["after"] = after.clone();
        }
        let never = || false;
        crate::plugin_bridge::call_until(&room.session, &who, Method::DocsGet, &args, &never)
            .unwrap()
    };

    let whole = read(&short, None);
    assert_eq!(
        (&whole["body"]["cut"], &whole["next"]),
        (&json!(false), &Value::Null)
    );
    assert_eq!(whole["print"], json!(room.print(&who, &short)));

    let first = read(&long, None);
    assert_eq!(first["body"]["cut"], json!(true));
    assert_eq!(first["print"], Value::Null);

    let last = read(&long, Some(&first["next"]));
    assert_eq!(
        (&last["body"]["cut"], &last["next"]),
        (&json!(false), &Value::Null)
    );
    assert_eq!(last["print"], Value::Null);
}

#[test]
fn a_mark_on_an_idea_names_who_left_it_as_the_person_reads_it() {
    let named = [
        (Some("codex-mcp-client"), json!("Codex")),
        (Some("some-new-hand"), json!("Some New Hand")),
        (Some("plugin:kanban-board"), json!("kanban-board")),
        (None, Value::Null),
    ];
    for (via, said) in named {
        let room = room();
        let who = official("ideas", Reach::Everything);
        let doc = ideas_sheet(&room, &who);
        let idea = brainstorm::ideas_on(&room.body(&doc)).remove(0);
        let d = Flag {
            via: via.map(str::to_owned),
            ..Flag::new("Is this still so?")
        };
        crate::held(&room.session)
            .commit(Op::IdeaFlag {
                id: doc.id,
                idea,
                d,
            })
            .unwrap();

        let read = room.read(&who, &doc);

        assert_eq!(read["ideasFlagged"][0]["mark"]["via"], said, "{via:?}");
    }
}

#[test]
fn an_update_with_an_old_print_tells_the_current_one_and_writes_when_sent_again_with_it() {
    let room = room();
    let who = scribe();
    let doc = room.doc(OLD);
    let old = room.print(&who, &doc);
    room.person_writes(&doc, "# Notes\n\ntheirs\n");
    let current = room.print(&who, &doc);
    let args = json!({"id": doc.file, "print": old, "text": "# Notes\n\nmine\n"});

    let fault = room.fault(&who, Method::DocsUpdate, args.clone());

    assert_eq!((fault.why, fault.why.number()), (Refused::Changed, 11));
    assert_eq!(fault.data, Some(json!({ "print": current })));
    assert_eq!(room.body(&doc), "# Notes\n\ntheirs\n");
    let mut again = args;
    again["print"] = fault.data.unwrap()["print"].clone();
    room.run(&who, Method::DocsUpdate, again).unwrap();
    assert_eq!(room.body(&doc), "# Notes\n\nmine\n");
}

#[test]
fn an_append_keeps_the_leading_indentation_of_the_text() {
    let room = room();
    let doc = room.doc(OLD);

    room.append(&scribe(), &doc, "    indented code").unwrap();

    let body = room.body(&doc);
    assert!(body.ends_with("old\n\n    indented code\n"), "{body:?}");
}

#[test]
fn a_write_over_the_most_a_document_holds_is_too_big_and_names_no_argument() {
    let room = room();
    let who = scribe();
    let doc = room.doc(OLD);
    let huge = "a".repeat(BODY_AT_MOST as usize + 1);
    let print = room.print(&who, &doc);

    for (method, args) in [
        (
            Method::DocsUpdate,
            json!({"id": doc.file, "print": print, "text": huge}),
        ),
        (Method::DocsAppend, json!({"id": doc.file, "text": huge})),
        (Method::DocsCreate, json!({"text": huge})),
    ] {
        let fault = room.fault(&who, method, args);

        assert_eq!(fault, Fault::from(Refused::TooBig), "{method:?}");
    }
}

#[test]
fn an_entry_that_is_invalid_names_the_argument() {
    let room = room();
    let who = scribe();

    for (args, field) in [
        (json!({"kind": "letters", "text": "x"}), "kind"),
        (
            json!({"kind": "ideas", "title": "Ideas", "note": true, "text": "x"}),
            "note",
        ),
        (json!({"kind": "ideas", "text": "x"}), "title"),
        (
            json!({"kind": "ideas", "title": "Ide\u{7}as", "text": "x"}),
            "title",
        ),
        (
            json!({"kind": "ideas", "title": "Ide\nas", "text": "x"}),
            "title",
        ),
    ] {
        let fault = room.fault(&who, Method::DocsAddEntry, args.clone());

        assert_eq!(fault, Fault::invalid(field), "{args}");
    }
    assert_eq!(room.count(), 0);
}

#[test]
fn a_create_in_a_folder_that_is_not_an_id_names_the_folder() {
    let room = room();

    let fault = room.fault(
        &scribe(),
        Method::DocsCreate,
        json!({"text": "made", "folder": "work"}),
    );

    assert_eq!(fault, Fault::invalid("folder"));
    assert_eq!(room.count(), 0);
}

#[test]
fn a_list_that_goes_on_from_what_it_never_said_and_folders_asked_with_more_are_invalid() {
    let room = room();
    let who = scribe();
    let ask = |method: Method, args: Value| {
        crate::plugin_bridge::call_until(&room.session, &who, method, &args, &|| false).unwrap_err()
    };

    let after = ask(Method::DocsList, json!({"after": "work"}));
    let more = ask(Method::DocsListFolders, json!({"folder": "work"}));

    assert_eq!(after, Fault::invalid("after"));
    assert_eq!(more, Fault::invalid("folder"));
}

#[test]
fn the_most_bytes_the_contract_tells_is_the_most_a_document_holds() {
    assert_eq!(tisty_plugin::calls::docs::MOST_BYTES, BODY_AT_MOST);
}
