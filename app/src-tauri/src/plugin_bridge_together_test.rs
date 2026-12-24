use super::tests::{A, B, Doc, Room, grant, plugin, removes, room, ticket, writes};
use super::*;
use serde_json::json;
use std::cell::Cell;

const C: &str = "{home}/.claude/skills/c.md";

fn resolver(id: &str) -> Installed {
    let mut who = plugin(id);
    who.granted.push(grant("linked.resolve"));
    who.granted.push(grant("docs.write"));
    who
}

fn changes(list: Vec<Value>) -> Value {
    json!({ "changes": list })
}

fn takes(path: &str) -> Value {
    json!({"path": path, "keep": "file"})
}

fn restores(path: &str, n: u64) -> Value {
    json!({"path": path, "keep": "copy", "copy": n})
}

fn loose(path: &str) -> Value {
    json!({"path": path, "keep": "neither"})
}

fn look_all(
    room: &Room,
    who: &Installed,
    args: &Value,
    one: fn(&Value) -> Result<Asked, Refused>,
    stopped: &dyn Fn() -> bool,
) -> Result<Vec<Among>, Refused> {
    let all = super::changes(args, one)?;
    let words = Words::of(&room.session, who);
    let env = |_: &str| None;
    let bases = room.bases(&env);
    look_together_in(&words, all, &bases, stopped)
}

fn propose(room: &Room, who: &Installed, args: &Value) -> Result<Vec<Among>, Refused> {
    look_all(room, who, args, asked, &|| false)
}

fn resolve(room: &Room, who: &Installed, args: &Value) -> Result<Vec<Among>, Refused> {
    look_all(room, who, args, resolving, &|| false)
}

fn tickets(told: &[Among]) -> Vec<String> {
    told.iter()
        .filter_map(|one| match &one.looked {
            Told::Looked(Looked::Ask { ticket, .. }) => Some(ticket.clone()),
            _ => None,
        })
        .collect()
}

fn waiting_of(who: &Installed) -> Vec<String> {
    WAITING
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .get(&who.id)
        .map(|all| all.iter().map(|(ticket, _)| ticket.clone()).collect())
        .unwrap_or_default()
}

fn does_of(one: &Among) -> &'static str {
    match &one.looked {
        Told::Looked(Looked::Ask { does, .. }) => does,
        other => panic!("not asked: {other:?}"),
    }
}

fn in_skills(name: &str) -> String {
    format!("{{home}}/.claude/skills/{name}")
}

fn three(room: &Room, who: &Installed) -> Vec<String> {
    let docs: Vec<Doc> = ["one", "two", "three"]
        .iter()
        .map(|word| room.doc(&format!("# {word}\n\n{word}")))
        .collect();
    let args = changes(vec![
        writes(&docs[0], A),
        writes(&docs[1], B),
        writes(&docs[2], C),
    ]);
    tickets(&propose(room, who, &args).unwrap())
}

fn body_of(room: &Room, doc: &Doc) -> String {
    let docs = crate::held(&room.session).paths.docs();
    tisty_core::docs::read(&docs, &doc.file).unwrap()
}

fn wrote(room: &Room, who: &Installed, doc: &Doc, path: &str) {
    let looked = room.look(who, &writes(doc, path));
    room.write(who, &ticket(looked)).unwrap();
}

fn write_of(path: &str) -> Value {
    json!({"path": path, "do": "write", "doc": "d1"})
}

fn many(count: usize) -> Vec<Value> {
    (0..count)
        .map(|n| write_of(&in_skills(&format!("f{n}.md"))))
        .collect()
}

#[test]
fn a_call_without_changes_is_invalid() {
    assert_eq!(super::changes(&write_of(A), asked), Err(Refused::Invalid));
    assert_eq!(super::changes(&takes(A), resolving), Err(Refused::Invalid));
}

#[test]
fn changes_that_are_not_one_list_of_distinct_well_formed_files_are_invalid() {
    let one = write_of(A);
    let other = write_of(B);
    for args in [
        json!(null),
        json!({}),
        json!({"changes": []}),
        changes(many(51)),
        json!({"changes": "a.md"}),
        json!({"changes": write_of(A)}),
        json!({"changes": null}),
        json!({"changes": [one.clone()], "path": A}),
        json!({"changes": [one.clone()], "doc": "d1"}),
        json!({"changes": [one.clone()], "extra": null}),
        changes(vec![one.clone(), one.clone()]),
        changes(vec![
            one.clone(),
            other.clone(),
            json!({"path": A, "do": "delete"}),
        ]),
        changes(vec![one.clone(), json!({"path": B})]),
        changes(vec![
            one.clone(),
            json!({"path": B, "do": "delete", "doc": "d1"}),
        ]),
        changes(vec![
            one.clone(),
            json!({"path": B, "do": "delete", "extra": 1}),
        ]),
        changes(vec![one.clone(), json!("b.md")]),
    ] {
        assert_eq!(
            super::changes(&args, asked),
            Err(Refused::Invalid),
            "{args}"
        );
    }
}

#[test]
fn resolutions_that_are_not_one_list_of_distinct_well_formed_files_are_invalid() {
    let fifty_one = (0..51)
        .map(|n| takes(&in_skills(&format!("f{n}.md"))))
        .collect();
    for args in [
        changes(Vec::new()),
        changes(fifty_one),
        json!({"changes": [takes(A)], "keep": "file"}),
        changes(vec![takes(A), loose(A)]),
        changes(vec![
            takes(A),
            json!({"path": B, "keep": "neither", "extra": 1}),
        ]),
    ] {
        assert_eq!(
            super::changes(&args, resolving),
            Err(Refused::Invalid),
            "{args}"
        );
    }
}

#[test]
fn fifty_files_pass_and_each_is_read_as_it_would_be_alone() {
    let all = super::changes(&changes(many(50)), asked).unwrap();

    assert_eq!(all.len(), 50);
    assert_eq!(all[7].path, in_skills("f7.md"));
    assert_eq!(all[7].wish, Wish::Write { doc: "d1".into() });
}

#[test]
fn several_resolutions_are_read_as_each_would_be_alone() {
    let args = changes(vec![takes(A), restores(B, 2), loose(C)]);

    let all = super::changes(&args, resolving).unwrap();

    let wishes: Vec<Wish> = all.into_iter().map(|one| one.wish).collect();
    assert_eq!(
        wishes,
        vec![Wish::Take, Wish::Restore { n: 2 }, Wish::Loose]
    );
    assert_eq!(
        super::changes(
            &changes(vec![takes(A), json!({"path": B, "keep": "write"})]),
            resolving
        ),
        Err(Refused::Invalid)
    );
}

#[test]
fn one_change_is_planned_the_way_of_a_lone_file_and_two_as_a_group() {
    use super::super::{Method, Planned, State, plan};
    let state = State::default();
    let who = resolver("t-planned");
    for (method, first, second) in [
        (Method::LinkedPropose, write_of(A), write_of(B)),
        (Method::LinkedResolve, takes(A), loose(B)),
    ] {
        assert!(matches!(
            plan(&state, &who, method, &changes(vec![first.clone()])),
            Ok(Planned::LinkedPropose(one)) if one.path == A
        ));
        assert!(matches!(
            plan(&state, &who, method, &changes(vec![first.clone(), second])),
            Ok(Planned::LinkedTogether(all)) if all.len() == 2
        ));
        assert!(matches!(
            plan(&state, &who, method, &first),
            Err(Refused::Invalid)
        ));
    }
}

#[test]
fn a_file_past_256_kb_asked_alone_is_not_held_to_the_limit_of_a_group() {
    let room = room();
    let who = plugin("t-alone-big");
    room.put("a.md", lines_of("y", 1_400).as_bytes());
    let doc = room.doc("# Big\n\nnew");

    let looked = room.look(&who, &writes(&doc, A));

    assert!(matches!(looked, Ok(Looked::Ask { .. })), "{looked:?}");
}

#[test]
fn the_check_opens_to_each_linked_permission_alone_and_to_no_other() {
    use super::super::{Method, Planned, State, plan};
    let state = State::default();
    let mut who = plugin("t-check");
    for id in [
        "linked.status",
        "linked.read",
        "linked.write",
        "linked.resolve",
    ] {
        who.granted = vec![grant(id)];
        assert!(
            matches!(
                plan(&state, &who, Method::LinkedCheck, &json!({})),
                Ok(Planned::LinkedCheck(..))
            ),
            "{id}"
        );
    }
    for granted in [Vec::new(), vec![grant("docs.read")]] {
        who.granted = granted;
        assert!(matches!(
            plan(&state, &who, Method::LinkedCheck, &json!({})),
            Err(Refused::Lacks(_))
        ));
    }
}

#[test]
fn the_check_answers_its_items_with_no_next_page() {
    let room = room();
    let who = plugin("t-check-empty");
    let paths = crate::held(&room.session).paths.clone();
    let words = Words::of(&room.session, &who);

    let said = super::super::finish_until(
        super::super::Planned::LinkedCheck(who.id.clone(), who.linked.clone(), None),
        &paths,
        Some(&words),
        &|| false,
    )
    .unwrap();

    assert_eq!(said, json!({"items": [], "next": null}));
}

#[test]
fn three_files_are_asked_and_settled_each_under_its_own_ticket_and_path() {
    let room = room();
    let who = plugin("t-three");
    let kept = room.doc("# Kept\n\nsame");
    wrote(&room, &who, &kept, C);
    room.put("b.md", b"the person's own\n");
    let made = room.doc("# Made\n\nfirst");
    room.rewrite(&made, "# Made\n\nnew");
    let changed = room.doc("# Changed\n\nnow");
    let args = changes(vec![
        writes(&made, A),
        writes(&changed, B),
        writes(&kept, C),
    ]);

    let told = propose(&room, &who, &args).unwrap();

    let paths: Vec<&str> = told.iter().map(|one| one.path.as_str()).collect();
    assert_eq!(paths, [A, B, C]);
    assert_eq!(does_of(&told[0]), "makes");
    assert_eq!(does_of(&told[1]), "changes");
    assert_eq!(told[2].looked, Told::Looked(Looked::Settled));
    let ask = tickets(&told);
    assert_eq!(ask.len(), 2);
    assert_ne!(ask[0], ask[1]);
    assert_eq!(waiting_of(&who), ask);
    let Told::Looked(Looked::Ask { at, title, .. }) = &told[0].looked else {
        panic!("not asked");
    };
    assert_eq!(Path::new(at), room.at("a.md"));
    assert_eq!(title.as_deref(), Some("Made"));
    assert!(!room.at("a.md").exists());
}

#[test]
fn a_file_that_is_unfit_is_refused_with_its_code_and_the_others_are_still_asked() {
    let room = room();
    let who = plugin("t-unfit");
    let kept = room.doc("# Kept\n\nsame");
    wrote(&room, &who, &kept, C);
    let made = room.doc("# Made\n\nnew");
    let args = changes(vec![writes(&made, A), removes(B), writes(&kept, C)]);

    let told = propose(&room, &who, &args).unwrap();

    assert_eq!(
        told[1].looked,
        Told::Refused {
            kind: "refused",
            why: "unfit".to_owned()
        }
    );
    assert_eq!(does_of(&told[0]), "makes");
    assert_eq!(told[2].looked, Told::Looked(Looked::Settled));
    assert_eq!(waiting_of(&who), tickets(&told));
    assert_eq!(waiting_of(&who).len(), 1);

    let said = serde_json::to_value(&told).unwrap();
    assert_eq!(said[0]["path"], A);
    assert_eq!(said[0]["kind"], "ask");
    assert_eq!(said[0]["ticket"], tickets(&told)[0]);
    assert_eq!(
        said[1],
        json!({"path": B, "kind": "refused", "why": "unfit"})
    );
    assert_eq!(said[2], json!({"path": C, "kind": "settled"}));
}

#[test]
fn a_document_that_is_not_there_is_refused_and_the_others_are_still_asked() {
    let room = room();
    let who = plugin("t-no-doc");
    let made = room.doc("# Made\n\nnew");
    let args = changes(vec![
        writes(&made, A),
        json!({"path": B, "do": "write", "doc": "no-such"}),
    ]);

    let told = propose(&room, &who, &args).unwrap();

    assert_eq!(does_of(&told[0]), "makes");
    assert!(matches!(
        &told[1].looked,
        Told::Refused {
            kind: "refused",
            ..
        }
    ));
    assert_eq!(waiting_of(&who), tickets(&told));
}

#[test]
fn one_path_the_person_did_not_approve_refuses_the_whole_call_with_nothing_waiting() {
    let room = room();
    let who = plugin("t-unapproved");
    let made = room.doc("# Made\n\nnew");
    let args = changes(vec![
        writes(&made, A),
        writes(&made, "{home}/.claude/agents/x.md"),
    ]);

    assert_eq!(propose(&room, &who, &args), Err(Refused::Unapproved));

    assert!(waiting_of(&who).is_empty());
    assert!(!room.at("a.md").exists());
}

#[test]
fn a_refused_call_leaves_the_question_already_waiting_as_it_was() {
    let room = room();
    let who = plugin("t-refused-keeps");
    let made = room.doc("# Made\n\nnew");
    let waiting = ticket(room.look(&who, &writes(&made, A)));
    let args = changes(vec![
        writes(&made, B),
        writes(&made, "{home}/.claude/agents/x.md"),
    ]);

    assert_eq!(propose(&room, &who, &args), Err(Refused::Unapproved));

    assert_eq!(room.write(&who, &waiting), Ok(false));
}

#[test]
fn a_plugin_without_the_permission_of_one_file_is_denied_for_all_of_them() {
    let room = room();
    let who = plugin("t-denied");
    let made = room.doc("# Made\n\nnew");
    wrote(&room, &who, &made, A);

    let args = changes(vec![takes(A), loose(B)]);

    assert_eq!(
        resolve(&room, &who, &args),
        Err(lacking("linked.resolve", tisty_plugin::calls::Ask::Never))
    );
    assert!(waiting_of(&who).is_empty());
    assert!(room.book(&who).doc(&room.at("a.md")).is_some());
}

#[test]
fn a_call_that_stopped_is_cancelled_with_nothing_waiting() {
    let room = room();
    let who = plugin("t-stopped");
    let made = room.doc("# Made\n\nnew");
    let args = changes(vec![writes(&made, A), writes(&made, B)]);

    let at_once = look_all(&room, &who, &args, asked, &|| true);
    assert_eq!(at_once, Err(Refused::Cancelled));
    assert!(waiting_of(&who).is_empty());

    let looks = Cell::new(0);
    let later = look_all(&room, &who, &args, asked, &|| {
        looks.set(looks.get() + 1);
        looks.get() > 1
    });
    assert_eq!(later, Err(Refused::Cancelled));
    assert!(waiting_of(&who).is_empty());
}

fn heavy(word: &str) -> String {
    format!("# T\n\n{}", format!("{}\n", word.repeat(199)).repeat(1_900))
}

fn lines_of(word: &str, size: usize) -> String {
    format!("{}\n", word.repeat(199)).repeat(size)
}

fn too_big() -> Told {
    Told::Refused {
        kind: "refused",
        why: "too-big".to_owned(),
    }
}

fn unfit() -> Told {
    Told::Refused {
        kind: "refused",
        why: "unfit".to_owned(),
    }
}

fn budget(room: &Room, who: &Installed, on_disk: Option<&str>) -> Vec<Among> {
    let mut list = Vec::new();
    for n in 0..12 {
        let doc = room.doc(&heavy("x"));
        if let Some(text) = on_disk {
            room.put(&format!("h{n}.md"), text.as_bytes());
        }
        list.push(writes(&doc, &in_skills(&format!("h{n}.md"))));
    }
    let small = room.doc("# Small\n\nsmall");
    list.push(writes(&small, &in_skills("small.md")));
    propose(room, who, &changes(list)).unwrap()
}

#[test]
fn past_four_mebibytes_of_its_own_words_the_next_file_is_too_big_and_a_smaller_one_after_it_is_asked()
 {
    let room = room();
    let who = plugin("t-total");

    let told = budget(&room, &who, None);

    for one in &told[..11] {
        assert_eq!(does_of(one), "makes");
    }
    assert_eq!(told[11].looked, too_big());
    assert_eq!(does_of(&told[12]), "makes");
    assert_eq!(waiting_of(&who).len(), 12);
}

#[test]
fn the_same_words_answer_the_same_whatever_the_size_of_the_file_under_them() {
    let room = room();
    let with_none = budget(&room, &plugin("t-size-none"), None);
    let tiny = budget(&room, &plugin("t-size-tiny"), Some("old\n"));
    let large = budget(&room, &plugin("t-size-large"), Some(&lines_of("y", 1_200)));

    let shape = |told: &[Among]| -> Vec<String> {
        told.iter()
            .map(|one| match &one.looked {
                Told::Looked(Looked::Ask { .. }) => "ask".to_owned(),
                Told::Looked(Looked::Settled) => "settled".to_owned(),
                Told::Refused { why, .. } => why.clone(),
            })
            .collect()
    };
    assert_eq!(shape(&tiny), shape(&large));
    assert_eq!(shape(&tiny)[11], "too-big");
    assert_eq!(shape(&tiny)[12], "ask");
    assert_eq!(shape(&with_none)[11], "too-big");
}

#[test]
fn a_file_past_256_kb_is_unfit_and_is_never_added_to_the_others() {
    let room = room();
    let who = plugin("t-there");
    let big = room.put("big.md", lines_of("y", 1_400).as_bytes());
    let mut list = vec![];
    let doc = room.doc("# Big\n\nnew");
    list.push(writes(&doc, &in_skills("big.md")));
    for n in 0..11 {
        let own = room.doc(&heavy("x"));
        list.push(writes(&own, &in_skills(&format!("h{n}.md"))));
    }

    let told = propose(&room, &who, &changes(list)).unwrap();

    assert!(big.metadata().unwrap().len() > 256 * 1024);
    assert_eq!(told[0].looked, unfit());
    for one in &told[1..] {
        assert_eq!(does_of(one), "makes");
    }
    assert_eq!(waiting_of(&who).len(), 11);
}

#[test]
fn a_file_just_under_256_kb_is_still_asked() {
    let room = room();
    let who = plugin("t-under");
    room.put("a.md", lines_of("y", 1_300).as_bytes());
    let doc = room.doc("# Doc\n\nnew");

    let told = propose(&room, &who, &changes(vec![writes(&doc, A)])).unwrap();

    assert_eq!(does_of(&told[0]), "changes");
}

#[test]
fn a_take_of_a_file_past_256_kb_is_unfit() {
    let room = room();
    let who = resolver("t-take-big");
    let doc = room.doc("# Voice\n\nfirst");
    wrote(&room, &who, &doc, A);
    std::fs::write(room.at("a.md"), lines_of("y", 1_400)).unwrap();
    let other = room.doc("# Other\n\nfirst");
    wrote(&room, &who, &other, B);
    std::fs::write(room.at("b.md"), b"# Other\n\nfile words\n").unwrap();

    let told = resolve(&room, &who, &changes(vec![takes(A), takes(B)])).unwrap();

    assert_eq!(told[0].looked, unfit());
    assert_eq!(does_of(&told[1]), "takes");
}

#[test]
fn the_answer_of_a_call_for_several_files_is_a_together_with_its_files() {
    let room = room();
    let who = plugin("t-finished");
    let made = room.doc("# Made\n\nnew");
    let args = changes(vec![writes(&made, A), removes(B)]);
    let all = super::changes(&args, asked).unwrap();
    let paths = crate::held(&room.session).paths.clone();
    let words = Words::of(&room.session, &who);

    let said = super::super::finish_until(
        super::super::Planned::LinkedTogether(all),
        &paths,
        Some(&words),
        &|| false,
    )
    .unwrap();

    assert_eq!(said["kind"], "together");
    let files = said["files"].as_array().unwrap();
    assert_eq!(files.len(), 2);
    assert_eq!(files[0]["path"], A);
    assert_eq!(files[0]["kind"], "ask");
    assert_eq!(
        files[1],
        json!({"path": B, "kind": "refused", "why": "unfit"})
    );
}

#[test]
fn a_ticket_writes_only_its_file_and_in_any_order() {
    let room = room();
    let who = plugin("t-order");
    let ask = three(&room, &who);

    assert_eq!(room.write(&who, &ask[2]), Ok(false));
    assert!(room.at("c.md").exists());
    assert!(!room.at("a.md").exists());
    assert!(!room.at("b.md").exists());

    assert_eq!(room.write(&who, &ask[0]), Ok(false));
    assert!(room.at("a.md").exists());
    assert!(!room.at("b.md").exists());

    assert_eq!(room.write(&who, &ask[1]), Ok(false));
    assert_eq!(std::fs::read(room.at("b.md")).unwrap(), b"# two\n\ntwo\n");
}

#[test]
fn the_same_ticket_twice_is_missing_the_second_time() {
    let room = room();
    let who = plugin("t-twice");
    let ask = three(&room, &who);

    assert_eq!(room.write(&who, &ask[1]), Ok(false));
    assert_eq!(room.write(&who, &ask[1]), Err(Refused::Missing));

    assert_eq!(room.write(&who, &ask[0]), Ok(false));
    assert_eq!(room.write(&who, "not-a-ticket"), Err(Refused::Missing));
}

#[test]
fn a_file_that_moved_is_changed_and_the_others_are_still_written() {
    let room = room();
    let who = plugin("t-moved");
    for name in ["a", "b", "c"] {
        room.put(&format!("{name}.md"), b"old\n");
    }
    let docs: Vec<Doc> = (0..3)
        .map(|n| room.doc(&format!("# T\n\nnew {n}")))
        .collect();
    let args = changes(vec![
        writes(&docs[0], A),
        writes(&docs[1], B),
        writes(&docs[2], C),
    ]);
    let ask = tickets(&propose(&room, &who, &args).unwrap());
    std::fs::write(room.at("b.md"), b"moved by someone\n").unwrap();

    assert_eq!(room.write(&who, &ask[0]), Ok(false));
    assert_eq!(room.write(&who, &ask[1]), Err(Refused::Changed));
    assert_eq!(room.write(&who, &ask[2]), Ok(false));

    assert_eq!(std::fs::read(room.at("a.md")).unwrap(), b"# T\n\nnew 0\n");
    assert_eq!(
        std::fs::read(room.at("b.md")).unwrap(),
        b"moved by someone\n"
    );
    assert_eq!(std::fs::read(room.at("c.md")).unwrap(), b"# T\n\nnew 2\n");
    assert_eq!(room.write(&who, &ask[1]), Err(Refused::Missing));
}

#[test]
fn a_newer_question_of_the_same_plugin_makes_the_old_tickets_missing() {
    let room = room();
    let who = plugin("t-newer");
    let old = three(&room, &who);
    let newer = three(&room, &who);

    for ticket in &old {
        assert_eq!(room.write(&who, ticket), Err(Refused::Missing));
    }
    assert_eq!(room.write(&who, &newer[0]), Ok(false));

    let again = three(&room, &who);
    let made = room.doc("# Alone\n\nalone");
    let alone = ticket(room.look(&who, &writes(&made, A)));
    assert_eq!(room.write(&who, &again[0]), Err(Refused::Missing));
    assert_eq!(room.write(&who, &alone), Ok(false));
}

#[test]
fn another_plugin_asking_leaves_the_tickets_of_this_one() {
    let room = room();
    let who = plugin("t-mine");
    let ask = three(&room, &who);
    let other = plugin("t-other");
    let doc = room.doc("# Other\n\nother");
    let _ = room.look(&other, &writes(&doc, "{home}/.claude/skills/other.md"));

    assert_eq!(room.write(&who, &ask[1]), Ok(false));
}

#[test]
fn disowning_a_plugin_makes_every_ticket_of_its_question_missing() {
    let room = room();
    let who = plugin("t-disowned");
    let ask = three(&room, &who);
    let private = crate::held(&room.session).paths.private();

    disown(&private, &who.id);

    for ticket in &ask {
        assert_eq!(room.write(&who, ticket), Err(Refused::Missing));
    }
    assert!(!room.at("a.md").exists());
}

#[test]
fn a_file_that_fails_may_be_tried_again_and_the_others_are_not_held_back() {
    let room = room();
    let who = plugin("t-failed");
    let at = room.put("a.md", b"old\n");
    let old = room.doc("# T\n\nnew");
    let made = room.doc("# Made\n\nmade");
    let args = changes(vec![writes(&old, A), writes(&made, B)]);
    let ask = tickets(&propose(&room, &who, &args).unwrap());
    let shelf = room.folder(&who).join("kept");
    std::fs::create_dir_all(room.folder(&who)).unwrap();
    std::fs::write(&shelf, b"in the way").unwrap();

    assert_eq!(room.write(&who, &ask[0]), Err(Refused::Failed));
    assert_eq!(room.write(&who, &ask[1]), Ok(false));
    assert_eq!(std::fs::read(&at).unwrap(), b"old\n");

    std::fs::remove_file(&shelf).unwrap();
    assert_eq!(room.write(&who, &ask[0]), Ok(false));
    assert_eq!(std::fs::read(&at).unwrap(), b"# T\n\nnew\n");
    assert_eq!(room.write(&who, &ask[0]), Err(Refused::Missing));
    assert_eq!(room.write(&who, &ask[1]), Err(Refused::Missing));
}

#[test]
fn a_take_a_restore_and_a_loose_go_in_one_call() {
    let room = room();
    let who = resolver("t-mixed");
    let took = room.doc("# Voice\n\nfirst");
    wrote(&room, &who, &took, A);
    let put_back = room.doc("# Back\n\nfirst");
    wrote(&room, &who, &put_back, B);
    let first = std::fs::read(room.at("b.md")).unwrap();
    room.rewrite(&put_back, "# Back\n\nsecond");
    wrote(&room, &who, &put_back, B);
    let freed = room.doc("# Free\n\nfirst");
    wrote(&room, &who, &freed, C);
    std::fs::write(room.at("a.md"), b"# Voice\n\nfile words\n").unwrap();
    let args = changes(vec![takes(A), restores(B, 1), loose(C)]);

    let told = resolve(&room, &who, &args).unwrap();

    assert_eq!(does_of(&told[0]), "takes");
    assert_eq!(does_of(&told[1]), "restores");
    assert_eq!(told[2].looked, Told::Looked(Looked::Settled));
    assert_eq!(room.book(&who).doc(&room.at("c.md")), None);
    let ask = tickets(&told);
    assert_eq!(room.write(&who, &ask[0]), Ok(true));
    assert_eq!(room.write(&who, &ask[1]), Ok(false));
    assert_eq!(body_of(&room, &took), "# Voice\n\nfile words\n");
    assert_eq!(std::fs::read(room.at("b.md")).unwrap(), first);
}

#[test]
fn two_takes_into_the_same_document_leave_the_second_changed() {
    let room = room();
    let who = resolver("t-two-takes");
    let doc = room.doc("# Voice\n\nfirst");
    wrote(&room, &who, &doc, A);
    wrote(&room, &who, &doc, B);
    std::fs::write(room.at("a.md"), b"# Voice\n\nfrom a\n").unwrap();
    std::fs::write(room.at("b.md"), b"# Voice\n\nfrom b\n").unwrap();

    let told = resolve(&room, &who, &changes(vec![takes(A), takes(B)])).unwrap();
    let ask = tickets(&told);

    assert_eq!(ask.len(), 2);
    assert_eq!(room.write(&who, &ask[0]), Ok(true));
    assert_eq!(room.write(&who, &ask[1]), Err(Refused::Changed));
    assert_eq!(body_of(&room, &doc), "# Voice\n\nfrom a\n");
    assert_eq!(
        std::fs::read(room.at("b.md")).unwrap(),
        b"# Voice\n\nfrom b\n"
    );
}

#[test]
fn withdrawing_any_linked_grant_ends_a_check_under_way_and_withdrawing_another_does_not() {
    use super::super::{Approved, Method};
    let linked = [
        "linked.status",
        "linked.read",
        "linked.write",
        "linked.resolve",
    ];
    let mut record = plugin("t-stands");
    record.granted = linked.iter().map(|id| grant(id)).collect();
    record.granted.push(grant("docs.read"));
    let approved = Approved::default();
    assert!(approved.open(record.clone()));
    let without = |gone: &str| {
        let mut now = record.clone();
        now.granted.retain(|one| one.id != gone);
        now
    };

    for method in [Method::LinkedCheck, Method::LinkedAsk] {
        for id in linked {
            approved.renew(record.clone());
            assert!(approved.stands(&record, method), "{id}");
            approved.renew(without(id));
            assert!(!approved.stands(&record, method), "{id}");
        }
        approved.renew(without("docs.read"));
        assert!(approved.stands(&record, method));
    }
}

// The arguments are declared for the plugins in one place and read here in another: both must take the same.
#[test]
fn what_the_contract_says_of_a_change_is_what_is_taken() {
    use tisty_plugin::calls::linked::{LinkedPropose, LinkedResolve};
    use tisty_plugin::calls::read;

    let write = |one: Value| {
        let args = changes(vec![one]);
        (
            read::<LinkedPropose>(&args).is_ok(),
            super::changes(&args, asked).is_ok(),
        )
    };
    let settle = |one: Value| {
        let args = changes(vec![one]);
        (
            read::<LinkedResolve>(&args).is_ok(),
            super::changes(&args, resolving).is_ok(),
        )
    };

    for one in [
        json!({"path": A, "do": "write", "doc": "x"}),
        json!({"path": A, "do": "delete"}),
    ] {
        assert_eq!(write(one.clone()), (true, true), "{one}");
    }
    for one in [
        json!({"path": A, "do": "remove"}),
        json!({"path": A, "do": "write", "doc": 7}),
        json!({"path": A, "do": "delete", "bytes": "x"}),
        json!({"do": "delete"}),
        json!({"path": A}),
    ] {
        assert_eq!(write(one.clone()), (false, false), "{one}");
    }
    for one in [
        json!({"path": A, "keep": "file"}),
        json!({"path": A, "keep": "neither"}),
        json!({"path": A, "keep": "copy", "copy": 2}),
    ] {
        assert_eq!(settle(one.clone()), (true, true), "{one}");
    }
    for one in [
        json!({"path": A, "keep": "mine"}),
        json!({"path": A, "keep": "copy", "copy": -1}),
        json!({"path": A, "keep": "file", "do": "write"}),
        json!({"keep": "file"}),
        json!({"path": A}),
    ] {
        assert_eq!(settle(one.clone()), (false, false), "{one}");
    }
}

fn lacking(permission: &'static str, ask: tisty_plugin::calls::Ask) -> Refused {
    Refused::Lacks(tisty_plugin::calls::Lacks {
        by: tisty_plugin::calls::By::Person,
        permission,
        ask,
    })
}
