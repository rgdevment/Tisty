use serde_json::json;
use tisty_core::event::ListAdd;

use super::*;

fn mover() -> Installed {
    plugin(
        "ideas",
        Provenance::Reviewed,
        Reach::Everything,
        &["tasks.read", "tasks.write"],
    )
}

struct Sheet {
    doc: Doc,
    print: String,
    heading: String,
}

fn sheet(room: &Room, who: &Installed, idea: &str) -> Sheet {
    let said = room.jot(who, "Ideas", idea).unwrap().said;
    let doc = room.doc_of(&said["id"]);
    let heading = brainstorm::ideas_on(&room.body(&doc))
        .into_iter()
        .find(|one| one.text == idea)
        .unwrap()
        .heading;
    Sheet {
        print: room.print(who, &doc),
        doc,
        heading,
    }
}

fn moving(room: &Room, who: &Installed, from: &Sheet, more: Value) -> Result<Written, Fault> {
    let mut args = json!({"id": from.doc.file, "print": from.print, "entry": from.heading});
    for (key, value) in more.as_object().unwrap() {
        args[key] = value.clone();
    }
    call(&room.session, who, Method::DocsMoveEntry, &args, &|| false)
}

fn list(room: &Room, name: &str) -> Ulid {
    let id = Ulid::generate();
    let d = ListAdd {
        name: name.to_owned(),
        order: "a0".to_owned(),
        color: None,
    };
    crate::held(&room.session)
        .commit(Op::ListAdd { id, d })
        .unwrap();
    id
}

fn ideas_left(room: &Room, from: &Sheet) -> Vec<String> {
    let ideas = brainstorm::ideas_on(&room.body(&from.doc));
    ideas.into_iter().map(|one| one.text).collect()
}

#[test]
fn an_idea_goes_to_the_end_of_a_document_and_leaves_the_sheet() {
    let room = room();
    let who = mover();
    room.jot(&who, "Ideas", "One that stays").unwrap();
    let from = sheet(&room, &who, "A map of every bus stop");
    let to = room.doc(OLD);

    let done = moving(&room, &who, &from, json!({"kind": "doc", "to": to.file})).unwrap();

    assert_eq!(done.said, json!({ "id": to.file, "removed": true }));
    assert_eq!(done.stirred.len(), 2);
    assert!(done.told);
    let there = brainstorm::ideas_on(&room.body(&to));
    assert_eq!(there.len(), 1);
    assert_eq!(there[0].text, "A map of every bus stop");
    assert!(there[0].heading.starts_with(&from.heading), "{there:?}");
    assert!(room.body(&to).starts_with("# Notes\n\nold\n"));
    assert_eq!(ideas_left(&room, &from), ["One that stays"]);
}

#[test]
fn an_idea_becomes_a_task_of_the_persons_in_the_list_asked_whatever_its_words_name() {
    let room = room();
    let who = mover();
    let (home, work) = (list(&room, "Home"), list(&room, "Work"));
    let from = sheet(&room, &who, "Call the plumber @Work");

    let more = json!({"kind": "task", "to": home.to_string()});
    let done = moving(&room, &who, &from, more).unwrap();

    let now = crate::held(&room.session);
    let task = done.task.unwrap();
    assert_eq!(
        done.said,
        json!({ "id": task.to_string(), "removed": true })
    );
    assert!(!done.told);
    let made = &now.state.tasks[&task];
    assert!(made.title.starts_with("Call the plumber"), "{}", made.title);
    assert_eq!(made.list, Some(home));
    assert_ne!(made.list, Some(work));
    assert!(!now.state.agents_own(made));
    drop(now);
    assert!(ideas_left(&room, &from).is_empty());
}

#[test]
fn an_idea_goes_under_today_in_the_diary_of_a_plugin_that_writes_it() {
    let room = room();
    let mut who = mover();
    let from = sheet(&room, &who, "A map of every bus stop");
    let why = moving(&room, &who, &from, json!({"kind": "diary"})).unwrap_err();
    assert_eq!(why, Refused::Denied);
    who.declared.push(grant("docs.write", Reach::Diary));
    who.granted.push(grant("docs.write", Reach::Diary));

    let done = moving(&room, &who, &from, json!({"kind": "diary"})).unwrap();

    assert!(room.text_of(&done.said).contains("A map of every bus stop"));
    assert_ne!(done.said["id"], from.doc.file);
    assert!(ideas_left(&room, &from).is_empty());
}

#[test]
fn a_task_without_tasks_write_is_denied_by_that_name_and_the_idea_stays() {
    let room = room();
    let who = official("ideas", Reach::Everything);
    let from = sheet(&room, &who, "A map of every bus stop");

    let why = moving(&room, &who, &from, json!({"kind": "task"})).unwrap_err();

    assert_eq!(why.why, Refused::Denied);
    assert_eq!(why.data.unwrap()["lacks"]["permission"], "tasks.write");
    assert_eq!(ideas_left(&room, &from), ["A map of every bus stop"]);
}

#[test]
fn a_task_of_a_plugin_that_is_not_official_needs_the_assistants_on() {
    let room = room();
    let who = plugin(
        WRITER,
        Provenance::Loose,
        Reach::Everything,
        &["tasks.read", "tasks.write"],
    );
    let from = sheet(&room, &who, "A map of every bus stop");

    let why = moving(&room, &who, &from, json!({"kind": "task"})).unwrap_err();

    assert_eq!(why.why, Refused::Closed);
    assert_eq!(ideas_left(&room, &from), ["A map of every bus stop"]);
    assert!(crate::held(&room.session).state.tasks.is_empty());
}

#[test]
fn an_old_print_moves_nothing_and_tells_the_one_of_now() {
    let room = room();
    let who = mover();
    let from = sheet(&room, &who, "A map of every bus stop");
    let to = room.doc(OLD);
    room.jot(&who, "Ideas", "Another").unwrap();

    let why = moving(&room, &who, &from, json!({"kind": "doc", "to": to.file})).unwrap_err();

    assert_eq!(why, Fault::changed(room.print(&who, &from.doc)));
    assert_eq!(room.body(&to), OLD);
    assert_eq!(ideas_left(&room, &from).len(), 2);
}

#[test]
fn what_cannot_be_moved_there_is_refused_and_stays_where_it_was() {
    let room = room();
    let who = mover();
    let from = sheet(&room, &who, "A map of every bus stop");
    let shut = room.doc(OLD);
    crate::held(&room.session)
        .commit(Op::DocLock { id: shut.id })
        .unwrap();
    let unlocks = plugin(
        "ideas",
        Provenance::Reviewed,
        Reach::Everything,
        &["tasks.write", "docs.locked"],
    );
    let tries = [
        (json!({"kind": "doc"}), Fault::invalid("to")),
        (json!({"kind": "diary", "to": "x"}), Fault::invalid("to")),
        (json!({"kind": "task", "to": "x"}), Fault::invalid("to")),
        (json!({"kind": "book"}), Fault::invalid("kind")),
        (
            json!({"kind": "task", "to": Ulid::generate().to_string()}),
            Fault::invalid("to"),
        ),
        (
            json!({"kind": "doc", "to": from.doc.file}),
            Refused::Unfit.into(),
        ),
        (
            json!({"kind": "doc", "to": "dev_z-9"}),
            Refused::Denied.into(),
        ),
        (
            json!({"kind": "doc", "to": shut.file}),
            Refused::Locked.into(),
        ),
        (
            json!({"kind": "diary", "entry": "2020-01-01 00:00 · teal"}),
            Refused::Missing.into(),
        ),
    ];

    for (more, why) in tries {
        let got = moving(&room, &unlocks, &from, more.clone()).unwrap_err();
        assert_eq!(got, why, "{more}");
    }
    assert_eq!(ideas_left(&room, &from), ["A map of every bus stop"]);
    assert_eq!(room.body(&shut), OLD);
}

#[test]
fn an_idea_on_a_plain_document_stays_with_what_is_written_under_it() {
    let room = room();
    let who = mover();
    let idea = "> [!IDEA] 2026-12-21 09:30 · teal\n> One\n";
    for body in [
        format!("# Notes\n\n{idea}\n## Budget\n\nThree pages.\n"),
        format!("# Notes\n\n{idea}\n{}", idea.replace("teal", "red")),
    ] {
        let doc = room.doc(&body);
        let from = Sheet {
            print: room.print(&who, &doc),
            doc,
            heading: "2026-12-21 09:30 · teal".to_owned(),
        };

        let why = moving(&room, &who, &from, json!({"kind": "task"})).unwrap_err();

        assert_eq!(why, Refused::Unfit);
        assert_eq!(room.body(&from.doc), body);
    }
    assert!(crate::held(&room.session).state.tasks.is_empty());
}

#[test]
fn an_idea_that_arrived_but_could_not_leave_is_told_and_announced() {
    for who in [mover(), scribe()] {
        let room = room();
        let from = sheet(&room, &who, "A map of every bus stop");
        let to = room.doc(OLD);
        let sheet_at = room.paths().docs().join(format!("{}.md", from.doc.file));
        let later = format!("{}\nTyped meanwhile\n", room.body(&from.doc));
        let asked = std::cell::Cell::new(0);
        let meanwhile = || {
            asked.set(asked.get() + 1);
            if asked.get() == 2 {
                std::fs::write(&sheet_at, &later).unwrap();
            }
            false
        };
        let args = json!({
            "id": from.doc.file, "print": from.print, "entry": from.heading,
            "kind": "doc", "to": to.file,
        });

        let done = call(
            &room.session,
            &who,
            Method::DocsMoveEntry,
            &args,
            &meanwhile,
        )
        .unwrap();

        assert_eq!(asked.get(), 2);
        assert_eq!(done.said, json!({ "id": to.file, "removed": false }));
        assert!(done.told);
        assert_eq!(done.stirred.len(), 1);
        assert_eq!(room.body(&from.doc), later);
        assert!(room.body(&to).contains("A map of every bus stop"));
    }
}

#[test]
fn an_entry_is_not_guessed_between_two_of_the_same_heading() {
    let twice =
        "> [!IDEA] 2026-12-21 09:30 · teal\n> One\n\n> [!IDEA] 2026-12-21 09:30 · teal\n> Two\n";
    let empty = "> [!IDEA] 2026-12-21 09:30 · teal\n";

    for body in [twice, empty] {
        let got = one_entry(body, "2026-12-21 09:30 · teal").unwrap_err();
        assert_eq!(got, Refused::Unfit, "{body}");
    }
}
