use super::tests::{A, B, Doc, Room, asking, grant, plugin, removes, room, ticket, writes};
use super::*;
use serde_json::json;
use tisty_core::Op;
use tisty_plugin::calls::linked::LinkedState as Said;

fn takes(path: &str) -> Value {
    json!({"path": path, "keep": "file"})
}

fn restores(path: &str, n: u64) -> Value {
    json!({"path": path, "keep": "copy", "copy": n})
}

fn loose(path: &str) -> Value {
    json!({"path": path, "keep": "neither"})
}

fn resolver(id: &str) -> Installed {
    let mut who = plugin(id);
    who.granted.push(grant("linked.resolve"));
    who.granted.push(grant("docs.write"));
    who
}

// The plugin wrote a.md from a document whose words are "words", with a title.
fn written(room: &Room, who: &Installed) -> (Doc, PathBuf) {
    let doc = room.doc("# Voice\n\nfirst");
    room.rewrite(&doc, "# Voice\n\nwords");
    let looked = room.look(who, &writes(&doc, A));
    room.write(who, &ticket(looked)).unwrap();
    (doc, room.at("a.md"))
}

fn body_of(room: &Room, doc: &Doc) -> String {
    let docs = crate::held(&room.session).paths.docs();
    tisty_core::docs::read(&docs, &doc.file).unwrap()
}

fn standing(room: &Room, who: &Installed, path: &str) -> Said {
    let words = Words::of(&room.session, who);
    let env = |_: &str| None;
    let bases = room.bases(&env);
    let want = |doc: &str, at: &Path| words.wanted(doc, at).ok();
    let asked = led::Asked {
        approved: &who.linked,
        said: Some(path),
        want: &want,
        doors: &crate::plugin_bridge::lacks::testing::open(),
    };
    let book = room.book(who);
    let told = led::status(&room.folder(who), &book, &asked, &bases, &|| false).unwrap();
    told.into_iter().next().unwrap().state
}

#[test]
fn a_resolution_names_a_path_and_what_to_do() {
    let said = |wish| {
        Ok(Asked {
            path: A.to_owned(),
            wish,
        })
    };

    assert_eq!(resolving(&takes(A)), said(Wish::Take));
    assert_eq!(resolving(&loose(A)), said(Wish::Loose));
    assert_eq!(resolving(&restores(A, 2)), said(Wish::Restore { n: 2 }));
}

#[test]
fn a_resolution_with_anything_else_is_invalid() {
    for args in [
        json!({}),
        json!(null),
        json!({"path": A}),
        json!({"keep": "file"}),
        json!({"path": A, "keep": "write"}),
        json!({"path": A, "keep": "take"}),
        json!({"path": A, "keep": 3}),
        json!({"path": 3, "keep": "file"}),
        json!({"path": A, "do": "take"}),
        json!({"path": A, "keep": "file", "copy": 1}),
        json!({"path": A, "keep": "neither", "copy": 1}),
        json!({"path": A, "keep": "copy"}),
        json!({"path": A, "keep": "copy", "copy": null}),
        json!({"path": A, "keep": "copy", "copy": "1"}),
        json!({"path": A, "keep": "copy", "copy": -1}),
        json!({"path": A, "keep": "copy", "copy": 1.5}),
        json!({"path": A, "keep": "copy", "n": 1}),
        json!({"path": A, "keep": "copy", "copy": 1, "n": 1}),
        json!({"path": A, "keep": "file", "doc": "d1"}),
        json!({"path": A, "keep": "neither", "do": "delete"}),
    ] {
        assert_eq!(resolving(&args), Err(Refused::Invalid), "{args}");
    }
}

#[test]
fn a_resolution_needs_the_permission_to_resolve_and_the_one_to_write_is_not_it() {
    let room = room();
    let who = resolver("r-permission");
    let (_, at) = written(&room, &who);
    let mut only_write = who.clone();
    only_write.granted.retain(|one| one.id != "linked.resolve");

    for args in [takes(A), restores(A, 1), loose(A)] {
        assert_eq!(
            room.resolve(&only_write, &args),
            Err(lacking("linked.resolve", tisty_plugin::calls::Ask::Never))
        );
    }
    assert!(at.exists());
    assert!(room.book(&who).doc(&at).is_some());
}

#[test]
fn the_permission_to_resolve_does_not_let_a_plugin_write() {
    let room = room();
    let doc = room.doc("# Voice\n\nwords");
    let mut who = resolver("r-only-resolve");
    who.granted.retain(|one| one.id != "linked.write");

    assert_eq!(
        room.look(&who, &writes(&doc, A)),
        Err(lacking("linked.write", tisty_plugin::calls::Ask::Settings))
    );
    assert_eq!(
        room.look(&who, &removes(A)),
        Err(lacking("linked.write", tisty_plugin::calls::Ask::Settings))
    );
}

#[test]
fn a_path_the_person_did_not_approve_is_unapproved_to_resolve() {
    let room = room();
    let who = resolver("r-unapproved");

    assert_eq!(
        room.resolve(&who, &loose("{home}/.claude/agents/a.md")),
        Err(Refused::Unapproved)
    );
}

#[test]
fn a_file_the_plugin_did_not_write_is_unfit_for_all_three() {
    let room = room();
    let who = resolver("r-not-mine");
    let at = room.put("a.md", b"the person's own\n");

    for args in [takes(A), restores(A, 1), loose(A)] {
        assert_eq!(room.resolve(&who, &args), Err(Refused::Unfit), "{args}");
    }
    assert_eq!(std::fs::read(&at).unwrap(), b"the person's own\n");
}

#[test]
fn taking_a_file_puts_its_text_in_the_document_and_leaves_the_file() {
    let room = room();
    let who = resolver("r-takes");
    let (doc, at) = written(&room, &who);
    std::fs::write(&at, b"# Voice\n\nfile words\n").unwrap();

    let Ok(Looked::Ask {
        does,
        title,
        lines,
        at: shown,
        ..
    }) = room.resolve(&who, &takes(A))
    else {
        panic!("not asked");
    };
    assert_eq!(does, "takes");
    assert_eq!(title.as_deref(), Some("Voice"));
    assert_eq!(Path::new(&shown), at);
    assert!(lines.iter().any(|one| one.text == "words"));
    assert!(lines.iter().any(|one| one.text == "file words"));
    assert_eq!(body_of(&room, &doc), "# Voice\n\nwords\n");

    let looked = room.resolve(&who, &takes(A));
    assert_eq!(room.write(&who, &ticket(looked)), Ok(true));

    assert_eq!(body_of(&room, &doc), "# Voice\n\nfile words\n");
    assert_eq!(std::fs::read(&at).unwrap(), b"# Voice\n\nfile words\n");
    assert_eq!(standing(&room, &who, A), Said::Synced);
    assert_eq!(room.book(&who).doc(&at), Some(doc.file.as_str()));
}

#[test]
fn the_words_a_take_covers_stay_in_the_history_of_the_document() {
    let room = room();
    let who = resolver("r-history");
    let (doc, at) = written(&room, &who);
    let before = body_of(&room, &doc);
    std::fs::write(&at, b"# Voice\n\nfile words\n").unwrap();

    let looked = room.resolve(&who, &takes(A));
    room.write(&who, &ticket(looked)).unwrap();

    let data = crate::held(&room.session).paths.data().to_path_buf();
    let kept: Vec<String> = tisty_core::history::versions(&data, &doc.file)
        .iter()
        .filter_map(|one| tisty_core::history::read(&data, &doc.file, &one.print))
        .collect();
    assert!(kept.contains(&before), "{kept:?}");
}

#[test]
fn a_take_reads_the_file_without_its_bom_and_with_plain_line_endings() {
    let room = room();
    let who = resolver("r-bom");
    let (doc, at) = written(&room, &who);
    let said = "\u{feff}# Voice\r\n\r\nfile words\r\n";
    std::fs::write(&at, said.as_bytes()).unwrap();

    let looked = room.resolve(&who, &takes(A));
    assert_eq!(room.write(&who, &ticket(looked)), Ok(true));

    assert_eq!(body_of(&room, &doc), "# Voice\n\nfile words\n");
    assert_eq!(std::fs::read(&at).unwrap(), said.as_bytes());
    assert_eq!(standing(&room, &who, A), Said::Synced);
    assert_eq!(room.resolve(&who, &takes(A)), Ok(Looked::Settled));
    let session = &room.session;
    let body = "# Voice\n\nother words".to_owned();
    // An editor still holding the old text is told the document moved, so this one writes over it knowingly.
    let held =
        crate::answers::laying::saved(session, doc.file.clone(), body.clone(), None, None, None);
    assert!(held.is_err());
    let over =
        crate::answers::laying::saved(session, doc.file.clone(), body, Some(true), None, None);
    assert!(over.is_ok());
    assert_eq!(standing(&room, &who, A), Said::Pending);
}

#[test]
fn a_take_needs_the_right_to_write_that_document() {
    let room = room();
    let who = resolver("r-docs-write");
    let (doc, at) = written(&room, &who);
    std::fs::write(&at, b"# Voice\n\nfile words\n").unwrap();
    let mut reads = who.clone();
    reads.granted.retain(|one| one.id != "docs.write");

    assert_eq!(room.resolve(&reads, &takes(A)), Err(Refused::Missing));
    let waiting = ticket(room.resolve(&who, &takes(A)));
    assert_eq!(room.write(&reads, &waiting), Err(Refused::Missing));

    assert_eq!(body_of(&room, &doc), "# Voice\n\nwords\n");
    assert!(matches!(
        room.resolve(&reads, &restores(A, 9)),
        Err(Refused::Missing)
    ));
}

#[test]
fn an_archived_document_cannot_be_taken_into() {
    let room = room();
    let mut who = resolver("r-archived");
    who.granted.push(grant("docs.locked"));
    let (doc, at) = written(&room, &who);
    std::fs::write(&at, b"# Voice\n\nfile words\n").unwrap();
    let id = doc.id.parse().unwrap();
    let shelved = Op::DocArchive { id };
    room.session.lock().unwrap().commit(shelved).unwrap();

    assert_eq!(room.resolve(&who, &takes(A)), Err(Refused::Unfit));
}

// Typed a moment before, so the rule for the person's own writing would keep no version of it.
#[test]
fn two_takes_in_a_row_keep_both_texts_they_cover() {
    let room = room();
    let who = resolver("r-history-twice");
    let (doc, at) = written(&room, &who);
    room.rewrite(&doc, "# Voice\n\ntyped just now");
    for said in ["first", "second"] {
        std::fs::write(&at, format!("# Voice\n\n{said} from the file\n")).unwrap();
        let looked = room.resolve(&who, &takes(A));
        assert_eq!(room.write(&who, &ticket(looked)), Ok(true));
    }

    let now = crate::held(&room.session);
    let data = now.paths.data().to_path_buf();
    let versions = tisty_core::history::versions(&data, &doc.file);
    let kept: Vec<String> = versions
        .iter()
        .filter(|one| !one.spare)
        .filter_map(|one| tisty_core::history::read(&data, &doc.file, &one.print))
        .collect();
    for text in ["typed just now", "first from the file"] {
        let whole = format!("# Voice\n\n{text}\n");
        assert!(kept.contains(&whole), "{text}: {kept:?}");
    }
}

#[test]
fn a_file_that_cannot_be_taken_is_refused_and_nothing_changes() {
    let room = room();
    let who = resolver("r-refused");
    let (doc, at) = written(&room, &who);
    let before = body_of(&room, &doc);
    let cases: [(&[u8], Refused); 4] = [
        (b"---\nagent: rule\n---\nSpeak.\n", Refused::Unfit),
        (b"\xff\xfeabc", Refused::Unfit),
        (b"  \n\n", Refused::Unfit),
        (b"-----BEGIN PRIVATE KEY-----\nMIIEow\n", Refused::Unfit),
    ];

    for (bytes, why) in cases {
        std::fs::write(&at, bytes).unwrap();
        assert_eq!(room.resolve(&who, &takes(A)), Err(why), "{bytes:?}");
    }

    assert_eq!(body_of(&room, &doc), before);
}

#[test]
fn a_file_that_is_gone_cannot_be_taken() {
    let room = room();
    let who = resolver("r-gone");
    let (_, at) = written(&room, &who);
    std::fs::remove_file(&at).unwrap();

    assert_eq!(room.resolve(&who, &takes(A)), Err(Refused::Unfit));
}

#[test]
fn a_document_of_agents_cannot_be_taken_into() {
    let room = room();
    let who = resolver("r-agents-doc");
    let (doc, at) = written(&room, &who);
    room.rewrite(
        &doc,
        "---\nagent: rule\nname: voice\n---\n\nSpeak softly.\n",
    );
    std::fs::write(&at, b"# Voice\n\nfile words\n").unwrap();

    assert_eq!(room.resolve(&who, &takes(A)), Err(Refused::Unfit));
}

// Each line that says what a document is: put by the file, or taken away by it.
#[test]
fn a_take_that_would_change_what_the_document_is_is_unfit_and_nothing_changes() {
    let marks = [
        "---\ndiary: on\n---\n",
        "---\nbrainstorm: on\n---\n",
        "---\nkind: notes-sample/recipe\n---\n",
        "---\nKIND: other/type\n---\n",
    ];
    for (n, mark) in marks.iter().enumerate() {
        let room = room();
        let who = resolver(&format!("r-class-{n}"));
        let (doc, at) = written(&room, &who);
        let before = body_of(&room, &doc);
        std::fs::write(&at, format!("{mark}# Voice\n\nfile words\n")).unwrap();
        assert_eq!(
            room.resolve(&who, &takes(A)),
            Err(Refused::Unfit),
            "puts {mark}"
        );
        assert_eq!(body_of(&room, &doc), before);

        room.rewrite(&doc, &format!("{mark}# Voice\n\nwords"));
        let marked = body_of(&room, &doc);
        std::fs::write(&at, b"# Voice\n\nfile words\n").unwrap();
        // A document the diary holds is out of a wider reach altogether, before any mark is weighed.
        let refused = room.resolve(&who, &takes(A));
        let why = match n {
            0 => Refused::Missing,
            _ => Refused::Unfit,
        };
        assert_eq!(refused, Err(why), "takes away {mark}");
        assert_eq!(body_of(&room, &doc), marked);
    }
}

#[test]
fn a_take_that_would_bring_ideas_or_take_them_away_is_unfit() {
    let room = room();
    let who = resolver("r-ideas");
    let (doc, at) = written(&room, &who);
    std::fs::write(&at, b"# Voice\n\n> [!idea] A thought\n").unwrap();
    assert_eq!(room.resolve(&who, &takes(A)), Err(Refused::Unfit));

    room.rewrite(&doc, "# Voice\n\n> [!idea] Mine\n");
    std::fs::write(&at, b"# Voice\n\nfile words\n").unwrap();
    assert_eq!(room.resolve(&who, &takes(A)), Err(Refused::Unfit));
}

#[test]
fn a_take_that_keeps_the_same_marks_writes() {
    let room = room();
    let who = resolver("r-same-marks");
    let (doc, at) = written(&room, &who);
    room.rewrite(
        &doc,
        "---\nkind: notes-sample/recipe\n---\n# Voice\n\nwords",
    );
    std::fs::write(
        &at,
        b"---\nkind: Notes-Sample/Recipe\n---\n# Voice\n\nfile words\n",
    )
    .unwrap();
    let looked = room.resolve(&who, &takes(A));
    assert!(matches!(looked, Ok(Looked::Ask { .. })), "{looked:?}");
    assert_eq!(room.write(&who, &ticket(looked)), Ok(true));
    assert!(body_of(&room, &doc).ends_with("file words\n"));
}

#[test]
fn a_locked_document_cannot_be_taken_into() {
    let room = room();
    let who = resolver("r-locked");
    let (doc, at) = written(&room, &who);
    std::fs::write(&at, b"# Voice\n\nfile words\n").unwrap();
    let before = body_of(&room, &doc);
    let id = doc.id.parse().unwrap();
    room.session
        .lock()
        .unwrap()
        .commit(Op::DocLock { id })
        .unwrap();

    assert_eq!(room.resolve(&who, &takes(A)), Err(Refused::Missing));
    let mut opened = who.clone();
    opened.granted.push(grant("docs.locked"));
    assert_eq!(room.resolve(&opened, &takes(A)), Err(Refused::Unfit));
    assert_eq!(body_of(&room, &doc), before);
}

#[test]
fn a_document_changed_between_the_look_and_the_write_is_changed_and_intact() {
    let room = room();
    let who = resolver("r-take-doc-moved");
    let (doc, at) = written(&room, &who);
    std::fs::write(&at, b"# Voice\n\nfile words\n").unwrap();
    let waiting = ticket(room.resolve(&who, &takes(A)));
    room.rewrite(&doc, "# Voice\n\nedited meanwhile");

    assert_eq!(room.write(&who, &waiting), Err(Refused::Changed));

    assert_eq!(body_of(&room, &doc), "# Voice\n\nedited meanwhile\n");
    assert_eq!(std::fs::read(&at).unwrap(), b"# Voice\n\nfile words\n");
}

#[test]
fn a_file_changed_between_the_look_and_the_write_of_a_take_is_changed_and_intact() {
    let room = room();
    let who = resolver("r-take-file-moved");
    let (doc, at) = written(&room, &who);
    std::fs::write(&at, b"# Voice\n\nfile words\n").unwrap();
    let waiting = ticket(room.resolve(&who, &takes(A)));
    std::fs::write(&at, b"# Voice\n\nmoved again\n").unwrap();

    assert_eq!(room.write(&who, &waiting), Err(Refused::Changed));

    assert_eq!(body_of(&room, &doc), "# Voice\n\nwords\n");
}

#[test]
fn restoring_puts_a_copy_back_keeps_what_it_covered_and_leaves_the_book() {
    let room = room();
    let who = resolver("r-restores");
    let (doc, at) = written(&room, &who);
    let first = std::fs::read(&at).unwrap();
    room.rewrite(&doc, "# Voice\n\nwords two");
    let looked = room.look(&who, &writes(&doc, A));
    room.write(&who, &ticket(looked)).unwrap();
    let second = std::fs::read(&at).unwrap();
    let book = room.book(&who);

    let (lines, does, _, _) = asking(room.resolve(&who, &restores(A, 1)));
    assert_eq!(does, "restores");
    assert!(lines.iter().any(|one| one.text == "words two"));
    assert!(lines.iter().any(|one| one.text == "words"));
    assert_eq!(std::fs::read(&at).unwrap(), second);
    let looked = room.resolve(&who, &restores(A, 1));
    assert_eq!(room.write(&who, &ticket(looked)), Ok(false));

    assert_eq!(std::fs::read(&at).unwrap(), first);
    let folder = room.folder(&who);
    let copies = files::kept(&folder, &at);
    assert_eq!(copies.len(), 2);
    assert_eq!(files::read_kept(&folder, &at, 2).unwrap(), second);
    assert_eq!(room.book(&who), book);
}

#[test]
fn restoring_a_copy_that_was_never_kept_is_missing() {
    let room = room();
    let who = resolver("r-restore-unknown");
    let (_, at) = written(&room, &who);

    assert_eq!(room.resolve(&who, &restores(A, 9)), Err(Refused::Missing));
    assert_eq!(room.resolve(&who, &restores(A, 0)), Err(Refused::Missing));
    assert_eq!(std::fs::read(&at).unwrap(), b"# Voice\n\nwords\n");
}

#[test]
fn letting_go_settles_with_no_ticket_leaves_the_file_and_forgets_it() {
    let room = room();
    let who = resolver("r-loose");
    let (_, at) = written(&room, &who);

    assert_eq!(room.resolve(&who, &loose(A)), Ok(Looked::Settled));

    assert_eq!(std::fs::read(&at).unwrap(), b"# Voice\n\nwords\n");
    assert_eq!(room.book(&who).doc(&at), None);
    assert_eq!(room.write(&who, "any"), Err(Refused::Missing));
    assert_eq!(room.resolve(&who, &loose(A)), Err(Refused::Unfit));
    assert_eq!(room.look(&who, &removes(A)), Err(Refused::Unfit));
}

#[test]
fn letting_go_works_on_a_file_now_larger_than_the_limit() {
    let room = room();
    let who = resolver("r-loose-big");
    let (_, at) = written(&room, &who);
    let file = std::fs::OpenOptions::new().write(true).open(&at).unwrap();
    file.set_len(tisty_core::docs::READ_AT_MOST + 1).unwrap();
    drop(file);
    assert_eq!(room.resolve(&who, &takes(A)), Err(Refused::Unfit));

    assert_eq!(room.resolve(&who, &loose(A)), Ok(Looked::Settled));

    assert_eq!(room.book(&who).doc(&at), None);
}

#[test]
fn letting_go_of_one_file_keeps_the_others() {
    let room = room();
    let who = resolver("r-loose-one");
    let doc = room.doc("# Voice\n\nwords");
    for path in [A, B] {
        let looked = room.look(&who, &writes(&doc, path));
        room.write(&who, &ticket(looked)).unwrap();
    }

    assert_eq!(room.resolve(&who, &loose(A)), Ok(Looked::Settled));

    assert_eq!(room.book(&who).doc(&room.at("a.md")), None);
    assert!(room.book(&who).doc(&room.at("b.md")).is_some());
}

fn lacking(permission: &'static str, ask: tisty_plugin::calls::Ask) -> Refused {
    Refused::Lacks(tisty_plugin::calls::Lacks {
        by: tisty_plugin::calls::By::Person,
        permission,
        ask,
    })
}
