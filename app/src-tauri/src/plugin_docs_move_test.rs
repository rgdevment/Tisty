use super::*;
use tisty_core::model::Task;

const SHEET: &str = "---\nview: notes\nbrainstorm: on\n---\n\n# Ideas\n\n> [!IDEA] 2026-01-05 09:00 · pink · left\n> First idea\n\n> [!IDEA] 2026-01-06 10:30 · teal\n> Second idea\n\n> [!IDEA] 2026-01-07 11:00 · blue\n> Third idea\n";
const LEFT: &str = "---\nview: notes\nbrainstorm: on\n---\n\n# Ideas\n\n> [!IDEA] 2026-01-05 09:00 · pink · left\n> First idea\n\n> [!IDEA] 2026-01-07 11:00 · blue\n> Third idea\n";
const SECOND: &str = "2026-01-06 10:30 · teal";
const ARRIVED: &str = "> [!IDEA] 2026-01-06 10:30 · teal · right\n> Second idea\n";
const HELD: &str = "# Notes\n\nold\n\n> [!IDEA] 2026-01-02 08:00 · lime\n> Kept idea\n";
const LONG: &str = "---\nview: notes\nbrainstorm: on\n---\n\n# Ideas\n\n> [!IDEA] 2026-01-06 10:30 · teal\n> Buy paint\n> for the hall\n>\n> and brushes\n";
const LONG_ARRIVED: &str =
    "> [!IDEA] 2026-01-06 10:30 · teal · right\n> Buy paint\n> for the hall\n>\n> and brushes\n";

fn also(mut who: Installed, id: &str, reach: Reach) -> Installed {
    let one = grant(id, reach);
    who.declared.push(one.clone());
    who.granted.push(one);
    who
}

fn equipped(who: Installed) -> Installed {
    let who = also(who, "docs.write", Reach::Diary);
    also(who, "tasks.write", Reach::Everything)
}

pub(super) fn shower() -> Installed {
    equipped(official("ideas", Reach::Everything))
}

fn guest() -> Installed {
    equipped(scribe())
}

pub(super) fn seated() -> Room {
    let room = room();
    {
        let mut now = crate::held(&room.session);
        let agent = tisty_core::DeviceId("dev_agent".into());
        now.config.agent_id = Some(agent.clone());
        let mut beside = tisty_core::Store::open(now.paths.store(), agent.clone()).unwrap();
        beside
            .append(Op::DeviceJoin {
                d: agent,
                k: Some(tisty_core::event::DeviceKind::Agent),
                p: None,
            })
            .unwrap();
        now.reload().ok().unwrap();
        assert!(now.seated_agent().is_some());
    }
    room
}

impl Room {
    fn shift(
        &self,
        who: &Installed,
        sheet: &Doc,
        entry: &str,
        kind: &str,
        to: Option<String>,
    ) -> Result<Written, Refused> {
        let args = self.asked(sheet, entry, kind, to);
        self.run(who, Method::DocsMoveEntry, args)
    }

    fn asked(&self, sheet: &Doc, entry: &str, kind: &str, to: Option<String>) -> Value {
        let print = tisty_core::docs::print_of_text(&self.body(sheet));
        let mut args = json!({
            "doc": sheet.file,
            "heading": entry,
            "print": print,
            "kind": kind,
        });
        if let Some(to) = to {
            args["to"] = json!(to);
        }
        args
    }

    fn sheet_in(&self, body: &str, folder: Option<Ulid>) -> Doc {
        let made = self.doc_in("\n", folder);
        self.person_writes(&made, body);
        made
    }

    fn sheet(&self, body: &str) -> Doc {
        self.sheet_in(body, None)
    }

    fn task(&self, said: &Value) -> Task {
        let id: Ulid = said["id"].as_str().unwrap().parse().unwrap();
        crate::held(&self.session).state.tasks[&id].clone()
    }

    fn persons(&self, said: &Value) -> bool {
        let task = self.task(said);
        !crate::held(&self.session).state.agents_own(&task)
    }

    fn tasks(&self) -> usize {
        crate::held(&self.session).state.tasks.len()
    }

    fn edited_by(&self, doc: &Doc) -> Option<String> {
        crate::held(&self.session).state.docs[&doc.id]
            .edited_by
            .clone()
    }

    fn noted_on(&self, doc: &Doc) -> Option<String> {
        let shelf = self
            .paths()
            .data()
            .join(history::FOLDER)
            .join(Path::new(&doc.file).with_extension(""));
        let at = last_noted(&shelf).unwrap();
        let said: Value = serde_json::from_slice(&std::fs::read(at).unwrap()).unwrap();
        said["via"].as_str().map(str::to_owned)
    }

    fn list(&self, name: &str) -> Ulid {
        let id = Ulid::generate();
        let d = tisty_core::event::ListAdd {
            name: name.into(),
            order: "a0".into(),
            color: None,
        };
        crate::held(&self.session)
            .commit(Op::ListAdd { id, d })
            .unwrap();
        id
    }

    fn everything(&self) -> (Vec<(Ulid, String)>, usize, usize) {
        let files: Vec<(Ulid, String)> = crate::held(&self.session)
            .state
            .docs
            .values()
            .map(|one| (one.id, one.file.clone()))
            .collect();
        let mut bodies: Vec<(Ulid, String)> = files
            .into_iter()
            .map(|(id, file)| (id, self.body(&Doc { id, file })))
            .collect();
        bodies.sort();
        (bodies, self.log().len(), self.tasks())
    }

    fn stays(&self, who: &Installed, sheet: &Doc, kind: &str, to: Option<String>, why: Refused) {
        let was = self.everything();
        let said = self.shift(who, sheet, SECOND, kind, to.clone());
        assert_eq!(said.map(|one| one.said).err(), Some(why), "{kind} {to:?}");
        assert_eq!(self.everything(), was, "{kind} {to:?}");
    }
}

fn to(doc: &Doc) -> Option<String> {
    Some(doc.file.clone())
}

#[test]
fn an_idea_moved_to_a_task_leaves_the_sheet_and_answers_with_the_task() {
    for who in [shower(), guest()] {
        let room = seated();
        let sheet = room.sheet(SHEET);
        let list = room.list("Home");

        let written = room
            .shift(&who, &sheet, SECOND, "task", Some(list.to_string()))
            .unwrap();

        let task = room.task(&written.said);
        assert_eq!(task.title, "Second idea");
        assert_eq!(written.said["title"], "Second idea");
        assert_eq!(task.list, Some(list));
        assert!(
            room.persons(&written.said),
            "a task is of whoever had the idea"
        );
        assert_eq!(room.tasks(), 1);
        assert_eq!(room.body(&sheet), LEFT);
        assert_eq!(written.said["removed"], true);
        assert_eq!(written.task.unwrap().title, "Second idea");
        assert_eq!(written.stirred.len(), 1);
    }
}

#[test]
fn every_task_made_from_a_sheet_says_it_was_born_there() {
    for who in [shower(), guest()] {
        let room = seated();
        let sheet = room.sheet(SHEET);
        let born = Some(format!("{}#", sheet.file));

        for idea in [SECOND, "2026-01-07 11:00 · blue"] {
            let said = room.shift(&who, &sheet, idea, "task", None).unwrap().said;

            assert_eq!(room.task(&said).source, born, "{idea}");
        }
        assert_eq!(room.tasks(), 2);
    }
}

#[test]
fn an_idea_moved_to_a_task_with_no_list_is_loose() {
    let room = seated();
    let sheet = room.sheet(SHEET);

    let said = room
        .shift(&guest(), &sheet, SECOND, "task", None)
        .unwrap()
        .said;

    assert_eq!(room.task(&said).list, None);
    assert_eq!(room.body(&sheet), LEFT);
}

#[test]
fn an_idea_moved_to_a_document_arrives_at_its_end_with_its_day_and_colour() {
    for (who, was) in [(shower(), OLD), (shower(), HELD), (guest(), HELD)] {
        let room = seated();
        let sheet = room.sheet(SHEET);
        let there = room.doc(was);

        let written = room.shift(&who, &sheet, SECOND, "doc", to(&there)).unwrap();

        assert_eq!(
            written.said,
            json!({"id": there.file, "removed": true, "title": null})
        );
        assert_eq!(room.body(&there), format!("{was}\n{ARRIVED}"));
        assert_eq!(room.body(&sheet), LEFT);
        assert_eq!(written.doc, there.file);
        assert_eq!(written.stirred.len(), 2);
        assert_eq!(room.tasks(), 0);
    }
}

#[test]
fn any_plugin_brings_the_first_idea_into_a_document_and_one_of_the_community_signs_it() {
    for (who, by) in [(shower(), None), (guest(), Some(through_plugin(WRITER)))] {
        let room = seated();
        let sheet = room.sheet(SHEET);
        let there = room.doc(OLD);

        room.shift(&who, &sheet, SECOND, "doc", to(&there)).unwrap();

        assert_eq!(room.body(&there), format!("{OLD}\n{ARRIVED}"));
        assert_eq!(room.body(&sheet), LEFT);
        assert_eq!(room.noted_on(&there), by);
    }
}

#[test]
fn an_idea_moved_to_the_diary_arrives_today_with_its_day_and_colour() {
    for who in [shower(), guest()] {
        let room = seated();
        let sheet = room.sheet(SHEET);

        let written = room.shift(&who, &sheet, SECOND, "diary", None).unwrap();

        let page = room.doc_of(&written.said["id"]);
        let body = room.body(&page);
        assert!(body.contains(ARRIVED), "{body}");
        assert!(
            crate::held(&room.session).state.docs[&page.id]
                .page_of
                .is_some()
        );
        assert_eq!(room.body(&sheet), LEFT);
        assert_eq!(written.doc, page.file);
        assert_eq!(written.stirred.len(), 2);
    }
}

#[test]
fn an_idea_moved_to_another_day_of_the_diary_arrives_under_that_day() {
    let room = seated();
    let sheet = room.sheet(SHEET);
    let said = room.diary(&shower(), "today's").unwrap().said;
    let page = room.doc_of(&said["id"]);
    let day = crate::today().first_of_month();

    let written = room
        .shift(&shower(), &sheet, SECOND, "diary", Some(day.to_string()))
        .unwrap();

    assert_eq!(written.said["id"], json!(page.file));
    let body = room.body(&page);
    let cuts = tisty_core::diary_day::cuts(&body);
    let cut = cuts.iter().find(|one| one.day == day.day()).unwrap();
    let under: Vec<&str> = body.lines().collect();
    let under = under[cut.heading..cut.end].join("\n");
    assert!(under.contains("Second idea"), "{body}");
    assert_eq!(room.body(&sheet), LEFT);
}

#[test]
fn an_idea_moves_only_to_a_day_up_to_today_whose_month_has_a_page() {
    let room = seated();
    let sheet = room.sheet(SHEET);
    let who = shower();
    let today = crate::today();
    let tomorrow = today.tomorrow().unwrap().to_string();

    for said in [tomorrow, format!("{today}T10:00:00"), "yesterday".into()] {
        room.stays(&who, &sheet, "diary", Some(said), Refused::Invalid);
    }
    room.stays(
        &who,
        &sheet,
        "diary",
        Some("2001-02-03".into()),
        Refused::Missing,
    );
}

#[test]
fn a_document_shown_as_notes_gives_up_an_idea_as_the_sheet_does() {
    for kind in ["task", "diary"] {
        let room = seated();
        let notes = room.sheet(&SHEET.replace("brainstorm: on\n", ""));

        room.shift(&shower(), &notes, SECOND, kind, None).unwrap();

        assert_eq!(
            room.body(&notes),
            LEFT.replace("brainstorm: on\n", ""),
            "{kind}"
        );
    }
}

#[test]
fn an_official_that_does_not_show_the_ideas_is_told_as_any_other_plugin() {
    let mut who = shower();
    who.granted.retain(|one| one.id != "ui.sheets-others");
    for kind in ["task", "doc", "diary"] {
        let room = seated();
        let sheet = room.sheet(SHEET);
        let there = room.doc(HELD);
        let at = match kind {
            "doc" => to(&there),
            _ => None,
        };

        let written = room.shift(&who, &sheet, SECOND, kind, at).unwrap();

        assert!(written.told, "{kind}");
    }
}

#[test]
fn what_an_official_moves_is_the_persons_own_and_not_told() {
    for kind in ["task", "doc", "diary"] {
        let room = seated();
        let sheet = room.sheet(SHEET);
        let there = room.doc(OLD);
        room.sign_as("Ana");
        let before = room.log().len();
        let at = match kind {
            "doc" => to(&there),
            _ => None,
        };

        let written = room.shift(&shower(), &sheet, SECOND, kind, at).unwrap();

        assert!(!written.told, "{kind}");
        assert!(
            room.log()[before..].iter().all(|one| one.via.is_none()),
            "{kind}"
        );
        assert_eq!(noted_via(&room), None, "{kind}");
        assert_eq!(room.noted_on(&sheet), None);
        assert_eq!(room.edited_by(&sheet).as_deref(), Some("Ana"), "{kind}");
        if kind != "task" {
            let landed = room.doc_of(&written.said["id"]);
            assert_eq!(room.edited_by(&landed).as_deref(), Some("Ana"), "{kind}");
        }
    }
}

#[test]
fn what_a_community_plugin_moves_to_a_task_or_a_document_is_signed_by_it_and_told() {
    for kind in ["task", "doc"] {
        let room = seated();
        let sheet = room.sheet(SHEET);
        let there = room.doc(HELD);
        room.sign_as("Ana");
        let before = room.log().len();
        let at = (kind == "doc").then(|| there.file.clone());

        let written = room.shift(&guest(), &sheet, SECOND, kind, at).unwrap();

        assert!(written.told, "{kind}");
        let made = (kind == "task").then(|| written.said["id"].as_str().unwrap().to_owned());
        assert_eq!(written.task.map(|one| one.id.to_string()), made, "{kind}");
        let via = Some(through_plugin(WRITER));
        let log = room.log();
        assert!(log.len() > before);
        for one in &log[before..] {
            assert_eq!(one.via, via, "{kind} {one:?}");
            if let Op::DocSaid { d, .. } = &one.op {
                assert_eq!(d.by, None, "{kind} {one:?}");
            }
        }
        assert_eq!(room.noted_on(&sheet), via, "{kind}");
        assert_eq!(room.edited_by(&sheet), None, "{kind}");
        if kind == "doc" {
            assert_eq!(room.noted_on(&there), via);
            assert_eq!(room.edited_by(&there), None);
        }
    }
}

#[test]
fn what_a_community_plugin_moves_to_the_diary_is_signed_by_it_there_and_on_the_sheet() {
    let room = seated();
    let sheet = room.sheet(SHEET);
    room.sign_as("Ana");
    let before = room.log().len();

    let written = room.shift(&guest(), &sheet, SECOND, "diary", None).unwrap();

    assert!(written.told);
    let page = room.doc_of(&written.said["id"]);
    assert_eq!(room.edited_by(&page), None);
    assert_eq!(room.noted_on(&sheet), Some(through_plugin(WRITER)));
    assert_eq!(room.edited_by(&sheet), None);
    let log = room.log();
    let said_on = |doc: Ulid| -> Vec<Option<_>> {
        log[before..]
            .iter()
            .filter(|one| matches!(&one.op, Op::DocSaid { id, .. } if *id == doc))
            .map(|one| one.via.clone())
            .collect()
    };
    let (on_sheet, on_page) = (said_on(sheet.id), said_on(page.id));
    let via = Some(through_plugin(WRITER));
    assert!(!on_sheet.is_empty() && !on_page.is_empty());
    assert!(on_sheet.iter().all(|one| *one == via), "{on_sheet:?}");
    assert!(on_page.iter().all(|one| *one == via), "{on_page:?}");
}

fn worded(text: &str) -> String {
    SHEET.replace("Second idea", text)
}

#[test]
fn a_date_and_a_tag_said_in_an_idea_are_read_for_an_official_as_the_capture_reads_them() {
    let room = seated();
    crate::held(&room.session).locale = Some("es-CL".to_owned());
    let words = "Llamar mañana #casa";
    let sheet = room.sheet(&worded(words));
    let native = {
        let mut now = crate::held(&room.session);
        let spoken = tisty_core::model::spoken(now.locale.as_deref());
        crate::answers::tasks::filed(&mut now, words, &spoken, None, None, None, None)
            .ok()
            .unwrap()
    };
    assert!(native.date.is_some() && !native.tags.is_empty());

    let said = room
        .shift(&shower(), &sheet, SECOND, "task", None)
        .unwrap()
        .said;

    let task = room.task(&said);
    assert_eq!(task.title, native.title);
    assert_eq!(task.date, native.date);
    assert_eq!(task.deadline, native.deadline);
    assert_eq!(task.tags, native.tags);
    assert_eq!(task.list, native.list);
}

#[test]
fn a_community_plugin_makes_the_same_task_as_an_official_and_signs_it() {
    let room = seated();
    crate::held(&room.session).locale = Some("es-CL".to_owned());
    let list = room.list("Obra");
    let words = "Llamar mañana @Obra #casa";
    let made = |who: &Installed| {
        let sheet = room.sheet(&worded(words));
        let said = room.shift(who, &sheet, SECOND, "task", None).unwrap().said;
        (room.persons(&said), said["title"].clone(), room.task(&said))
    };

    let (_, titled, official) = made(&shower());
    let (persons, title, task) = made(&guest());

    assert!(task.date.is_some() && !task.tags.is_empty());
    assert_eq!(task.list, Some(list));
    assert_eq!(title, titled);
    assert_eq!(
        (&task.title, &task.date, &task.tags, &task.list),
        (
            &official.title,
            &official.date,
            &official.tags,
            &official.list
        )
    );
    assert!(persons);
    let via = |task: &Task| {
        let mut log = room.log().into_iter();
        let added = log.find(|one| matches!(&one.op, Op::TaskAdd { id, .. } if *id == task.id));
        added.and_then(|one| one.via)
    };
    assert_eq!(via(&task), Some(through_plugin(WRITER)));
    assert_eq!(via(&official), None);
}

#[test]
fn words_that_name_no_one_list_stay_in_the_title_and_a_plugin_makes_no_list() {
    for (lists, words) in [
        (&[][..], "Call @plumber"),
        (&["Semana", "Mañana"][..], "Ask @ana about the map"),
    ] {
        let room = seated();
        for name in lists {
            room.list(name);
        }
        let sheet = room.sheet(&worded(words));

        let said = room
            .shift(&guest(), &sheet, SECOND, "task", None)
            .unwrap()
            .said;

        let task = room.task(&said);
        assert_eq!((task.title.as_str(), task.list), (words, None));
        let now = crate::held(&room.session);
        assert_eq!(now.state.lists.len(), lists.len(), "{words}");
    }
}

#[test]
fn a_plugin_kept_to_one_list_never_writes_in_another_the_words_name() {
    let room = seated();
    let (home, _) = (room.list("Home"), room.list("Work"));
    let mut who = scribe();
    who = also(who, "docs.write", Reach::Diary);
    who = also(who, "tasks.write", Reach::List(home.to_string()));
    let words = worded("Call the plumber @Work");

    let sheet = room.sheet(&words);
    room.stays(&who, &sheet, "task", None, Refused::Invalid);

    let kept = room
        .shift(&who, &sheet, SECOND, "task", Some(home.to_string()))
        .unwrap();
    assert_eq!(room.task(&kept.said).list, Some(home));
}

#[test]
fn an_idea_of_two_lines_between_quotes_is_a_task_that_says_it_in_one() {
    let room = seated();
    let sheet = room.sheet(&worded("\"Call the plumber\nabout the sink\""));
    let kept = room.shift(&guest(), &sheet, SECOND, "task", None).unwrap();
    assert_eq!(
        room.task(&kept.said).title,
        "Call the plumber about the sink"
    );
}

#[test]
fn an_old_print_is_changed_and_nothing_is_written() {
    for kind in ["task", "doc", "diary"] {
        let room = seated();
        let sheet = room.sheet(SHEET);
        let there = room.doc(OLD);
        let at = match kind {
            "doc" => Some(there.file.clone()),
            "diary" => None,
            _ => Some(room.list("Home").to_string()),
        };
        let args = room.asked(&sheet, SECOND, kind, at);
        room.person_writes(&sheet, &SHEET.replace("Third idea", "Third thought"));
        let was = room.everything();

        let said = room.run(&shower(), Method::DocsMoveEntry, args);

        assert_eq!(said.unwrap_err(), Refused::Changed, "{kind}");
        assert_eq!(room.everything(), was, "{kind}");
    }
}

#[test]
fn the_same_move_asked_again_is_changed_and_nothing_is_doubled() {
    for kind in ["task", "doc", "diary"] {
        let room = seated();
        let sheet = room.sheet(SHEET);
        let there = room.doc(OLD);
        let at = match kind {
            "doc" => Some(there.file.clone()),
            "diary" => None,
            _ => Some(room.list("Home").to_string()),
        };
        let args = room.asked(&sheet, SECOND, kind, at);
        room.run(&shower(), Method::DocsMoveEntry, args.clone())
            .unwrap();
        let was = room.everything();

        let again = room.run(&shower(), Method::DocsMoveEntry, args);

        assert_eq!(again.unwrap_err(), Refused::Changed, "{kind}");
        assert_eq!(room.everything(), was, "{kind}");
    }
}

#[test]
fn a_sheet_not_written_by_entries_or_a_heading_not_on_it_moves_nothing() {
    let room = seated();
    let there = room.doc(OLD);
    let plain = room.doc("# Loose\n\n> [!IDEA] 2026-01-06 10:30 · teal\n> Second idea\n");
    room.stays(&shower(), &plain, "doc", to(&there), Refused::Unfit);

    let other = room.sheet(&SHEET.replace("10:30", "10:31"));
    room.stays(&shower(), &other, "doc", to(&there), Refused::Missing);
}

#[test]
fn two_different_ideas_under_one_heading_move_nothing() {
    let room = seated();
    let there = room.doc(OLD);
    let twins = room.sheet(&format!("{SHEET}\n> [!IDEA] {SECOND}\n> Another idea\n"));

    room.stays(&shower(), &twins, "task", None, Refused::Unfit);
    room.stays(&shower(), &twins, "doc", to(&there), Refused::Unfit);
    room.stays(&shower(), &twins, "diary", None, Refused::Unfit);
}

fn moved_by_words(room: &Room, sheet: &Doc, text: Value) -> Result<Value, Refused> {
    let args = json!({
        "doc": sheet.file,
        "heading": SECOND,
        "text": text,
        "print": tisty_core::docs::print_of_text(&room.body(sheet)),
        "kind": "task",
    });
    room.run(&shower(), Method::DocsMoveEntry, args)
        .map(|one| one.said)
}

#[test]
fn of_two_ideas_under_one_heading_its_words_say_which_one_goes() {
    let room = seated();
    let twins = room.sheet(&format!("{SHEET}\n> [!IDEA] {SECOND}\n> Another idea\n"));

    assert_eq!(
        moved_by_words(&room, &twins, json!("Neither")),
        Err(Refused::Unfit)
    );
    assert_eq!(room.tasks(), 0);

    let said = moved_by_words(&room, &twins, json!("Another idea")).unwrap();
    assert_eq!(room.task(&said).title, "Another idea");
    assert_eq!(room.body(&twins), SHEET);
}

#[test]
fn the_words_of_an_idea_alone_under_its_heading_are_not_needed() {
    let room = seated();
    let sheet = room.sheet(SHEET);

    let said = moved_by_words(&room, &sheet, json!("Something else")).unwrap();

    assert_eq!(room.task(&said).title, "Second idea");
    assert_eq!(room.body(&sheet), LEFT);
}

#[test]
fn a_kind_that_is_unknown_or_a_missing_destination_moves_nothing() {
    let room = seated();
    let sheet = room.sheet(SHEET);
    let there = room.doc(OLD);

    room.stays(&shower(), &sheet, "note", to(&there), Refused::Invalid);
    room.stays(&shower(), &sheet, "doc", None, Refused::Invalid);
    room.stays(&shower(), &sheet, "diary", to(&there), Refused::Invalid);
}

#[test]
fn a_destination_that_is_the_sheet_or_of_a_declared_type_is_unfit() {
    let room = seated();
    let sheet = room.sheet(SHEET);
    let other = room.sheet(SHEET);
    let who = shower();
    let said = room.diary(&who, "words").unwrap().said;
    let page = room.doc_of(&said["id"]);

    room.stays(&who, &sheet, "doc", to(&sheet), Refused::Unfit);
    room.stays(&who, &sheet, "doc", to(&other), Refused::Unfit);
    room.stays(&who, &sheet, "doc", to(&page), Refused::Unfit);
}

#[test]
fn a_locked_destination_is_told_locked_only_to_one_let_into_locked_ones() {
    let room = seated();
    let sheet = room.sheet(SHEET);
    let there = room.doc(OLD);
    room.lock(there.id);

    room.stays(&shower(), &sheet, "doc", to(&there), Refused::Missing);
    let unlocking = also(shower(), "docs.locked", Reach::Everything);
    room.stays(&unlocking, &sheet, "doc", to(&there), Refused::Locked);
}

#[test]
fn a_destination_out_of_reach_is_denied() {
    let room = seated();
    let folder = room.folder("Mine", None);
    let sheet = room.sheet_in(SHEET, Some(folder));
    let there = room.doc(OLD);

    room.stays(&within(folder), &sheet, "doc", to(&there), Refused::Missing);
    room.stays(&within(folder), &sheet, "diary", None, Refused::Missing);
    let no_diary = official("ideas", Reach::Everything);
    room.stays(&no_diary, &sheet, "diary", None, Refused::Missing);
    let gone = Some(Ulid::generate().to_string());
    room.stays(&shower(), &sheet, "doc", gone, Refused::Missing);
}

#[test]
fn a_destination_of_an_assistant_or_linked_to_a_file_is_unfit() {
    let room = seated();
    let sheet = room.sheet(SHEET);
    let agents = room.folder("AGENTS", Some("robot"));
    let card = room.doc_in(agents_card(), Some(agents));
    let linked = room.doc(OLD);
    book_of(&room, "another-plugin", &here(), &linked);

    room.stays(&shower(), &sheet, "doc", to(&card), Refused::Unfit);
    room.stays(&shower(), &sheet, "doc", to(&linked), Refused::Unfit);
}

#[test]
fn a_destination_that_would_grow_past_the_most_is_too_big() {
    let room = seated();
    let sheet = room.sheet(SHEET);
    let full = "a".repeat(usize::try_from(BODY_AT_MOST).unwrap() - 10);
    let there = room.doc(&full);

    room.stays(&shower(), &sheet, "doc", to(&there), Refused::TooBig);
}

#[test]
fn a_diary_that_is_locked_linked_or_hidden_takes_nothing() {
    for (how, why) in [
        ("book", Refused::Locked),
        ("linked", Refused::Unfit),
        ("hidden", Refused::Missing),
    ] {
        let room = seated();
        let sheet = room.sheet(SHEET);
        let said = room.diary(&shower(), "first").unwrap().said;
        let page = room.doc_of(&said["id"]);
        let book = crate::held(&room.session).state.docs[&page.id]
            .page_of
            .unwrap();
        match how {
            "book" => room.lock(book),
            "linked" => book_of(&room, "another-plugin", &here(), &page),
            _ => room.policy("diary", json!({ "plugins": "hidden" })),
        }

        room.stays(&shower(), &sheet, "diary", None, why);
    }
}

#[test]
fn an_idea_with_no_words_is_refused_before_anything_is_made() {
    for kind in ["task", "doc", "diary"] {
        let room = seated();
        let sheet = room.sheet(&SHEET.replace("> Second idea\n", ""));
        let there = room.doc(OLD);
        let at = match kind {
            "doc" => to(&there),
            _ => None,
        };
        let was = room.everything();
        let docs = room.count();

        let said = room.shift(&shower(), &sheet, SECOND, kind, at);

        assert_eq!(
            said.map(|one| one.said).err(),
            Some(Refused::Unfit),
            "{kind}"
        );
        assert_eq!(room.count(), docs, "{kind}");
        assert_eq!(room.everything(), was, "{kind}");
    }
}

#[test]
fn a_task_is_not_made_without_the_permission_or_in_a_list_out_of_hand() {
    let room = seated();
    let sheet = room.sheet(SHEET);
    let mine = room.list("Mine");
    let theirs = room.list("Theirs");
    let old = room.list("Old");
    crate::held(&room.session)
        .commit(Op::ListArchive { id: old })
        .unwrap();

    let without = official("ideas", Reach::Everything);
    room.stays(&without, &sheet, "task", None, Refused::Denied);
    let limited = also(
        official("ideas", Reach::Everything),
        "tasks.write",
        Reach::List(mine.to_string()),
    );
    let foreign = Some(theirs.to_string());
    room.stays(&limited, &sheet, "task", foreign, Refused::Missing);
    room.stays(&limited, &sheet, "task", None, Refused::Invalid);
    let archived = Some(old.to_string());
    room.stays(&shower(), &sheet, "task", archived, Refused::Missing);
    let unknown = Some(Ulid::generate().to_string());
    room.stays(&shower(), &sheet, "task", unknown, Refused::Missing);

    let said = room.shift(&limited, &sheet, SECOND, "task", Some(mine.to_string()));
    assert_eq!(room.task(&said.unwrap().said).list, Some(mine));
}

#[test]
fn an_idea_no_task_can_be_made_of_says_why() {
    let room = seated();
    for (words, why) in [
        ("Pay rent by 2020-01-05", "pastDeadline"),
        ("#casa", "untitled"),
    ] {
        let sheet = room.sheet(&worded(words));
        let args = room.asked(&sheet, SECOND, "task", None);
        assert_eq!(
            room.fault(&shower(), Method::DocsMoveEntry, args),
            because(Refused::Unfit, Refusal::of(why)),
            "{words}"
        );
    }
}

#[test]
fn a_task_is_closed_to_a_community_plugin_while_assistants_are_off() {
    let room = room();
    let sheet = room.sheet(SHEET);

    room.stays(&guest(), &sheet, "task", None, Refused::AgentsOff);

    let said = room
        .shift(&shower(), &sheet, SECOND, "task", None)
        .unwrap()
        .said;
    assert_eq!(room.task(&said).title, "Second idea");
    assert_eq!(room.body(&sheet), LEFT);
}

#[test]
fn an_idea_of_several_lines_arrives_whole_in_a_document_and_in_the_diary() {
    for who in [shower(), guest()] {
        let room = seated();
        let sheet = room.sheet(LONG);
        let there = room.doc(HELD);

        room.shift(&who, &sheet, SECOND, "doc", to(&there)).unwrap();

        assert_eq!(room.body(&there), format!("{HELD}\n{LONG_ARRIVED}"));
        assert_eq!(brainstorm::ideas(&room.body(&sheet)), 0);

        let again = room.sheet(LONG);
        let written = room.shift(&who, &again, SECOND, "diary", None).unwrap();

        let body = room.body(&room.doc_of(&written.said["id"]));
        assert!(body.contains(LONG_ARRIVED), "{body}");
    }
}

#[test]
fn an_idea_of_several_lines_arrives_whole_in_a_task() {
    for who in [shower(), guest()] {
        let room = seated();
        let sheet = room.sheet(LONG);

        let said = room.shift(&who, &sheet, SECOND, "task", None).unwrap().said;

        let kept = serde_json::to_string(&room.task(&said)).unwrap();
        for words in ["Buy paint", "for the hall", "and brushes"] {
            assert!(kept.contains(words), "{kept}");
        }
        assert_eq!(brainstorm::ideas(&room.body(&sheet)), 0);
    }
}

#[test]
fn the_list_asked_for_wins_over_one_named_in_the_words() {
    let room = seated();
    let (home, work) = (room.list("Home"), room.list("Work"));
    let sheet = room.sheet(&worded("Call the plumber @Work"));

    let written = room
        .shift(&shower(), &sheet, SECOND, "task", Some(home.to_string()))
        .unwrap();

    let task = room.task(&written.said);
    assert_eq!(task.list, Some(home));
    assert_ne!(task.list, Some(work));
    assert_eq!(written.said["title"], json!(task.title));
}

#[test]
fn an_idea_on_a_plain_document_stays_with_what_is_written_under_it() {
    let room = seated();
    let idea = format!("> [!IDEA] {SECOND}\n> One\n");
    for body in [
        format!("# Notes\n\n{idea}\n## Budget\n\nThree pages.\n"),
        format!("# Notes\n\n{idea}\n{}", idea.replace("teal", "red")),
    ] {
        let plain = room.doc(&body);
        room.stays(&shower(), &plain, "task", None, Refused::Unfit);
    }
}

#[test]
fn of_ideas_that_are_the_same_the_first_goes_once() {
    let room = seated();
    let same = format!("> [!IDEA] {SECOND}\n> Second idea\n");
    let twins = room.sheet(&format!("{SHEET}\n{same}"));

    room.shift(&shower(), &twins, SECOND, "task", None).unwrap();

    assert_eq!(room.tasks(), 1);
    assert_eq!(room.body(&twins), format!("{LEFT}\n{same}"));
}

#[test]
fn an_idea_that_arrived_but_could_not_leave_is_told_and_announced() {
    for (who, told) in [(shower(), false), (guest(), true)] {
        let room = seated();
        let sheet = room.sheet(SHEET);
        let there = room.doc(HELD);
        let at = room.paths().docs().join(format!("{}.md", sheet.file));
        let later = SHEET.replace("Third idea", "Typed meanwhile");
        let asked = std::cell::Cell::new(0);
        let meanwhile = || {
            asked.set(asked.get() + 1);
            if asked.get() == 2 {
                std::fs::write(&at, &later).unwrap();
            }
            false
        };
        let args = json!({
            "doc": sheet.file,
            "heading": SECOND,
            "print": tisty_core::docs::print_of_text(SHEET),
            "kind": "doc",
            "to": there.file,
        });
        let method = Method::DocsMoveEntry;

        let done = call(&room.session, &who, method, &args, &meanwhile).unwrap();

        assert_eq!(asked.get(), 2);
        assert_eq!(done.said["removed"], false);
        assert_eq!(done.told, told);
        assert_eq!(done.stirred.len(), 1);
        assert_eq!(room.body(&sheet), later);
        assert_eq!(room.body(&there), format!("{HELD}\n{ARRIVED}"));
    }
}

#[test]
fn moving_an_idea_to_a_task_spends_the_pace_of_the_plugins_writes_to_the_tasks() {
    let room = seated();
    let sheet = room.sheet(SHEET);
    let other = room.sheet(SHEET);
    let who = guest();
    let create = || {
        crate::plugin_tasks::call(
            &room.session,
            &who,
            Method::TasksCreate,
            &json!({"title": "x"}),
            &|| false,
        )
        .map(|_| ())
        .map_err(|fault| fault.why)
    };
    for _ in 1..20 {
        create().unwrap();
    }

    room.shift(&who, &sheet, SECOND, "task", None).unwrap();

    assert_eq!(create(), Err(Refused::Busy));
    room.stays(&who, &other, "task", None, Refused::Busy);
}

#[test]
fn an_idea_moved_again_while_the_tasks_are_taken_spends_one_turn_of_the_pace() {
    let room = seated();
    let (sheet, who) = (room.sheet(SHEET), guest());
    let create = || {
        let args = json!({"title": "x"});
        crate::plugin_tasks::call(&room.session, &who, Method::TasksCreate, &args, &|| false)
            .map(|_| ())
            .map_err(|fault| fault.why)
    };
    for _ in 1..20 {
        create().unwrap();
    }
    let taken = {
        let now = crate::held(&room.session);
        let agent = now.seated_agent().unwrap().0.clone();
        std::fs::File::options()
            .write(true)
            .open(now.paths.store().join(agent).join(".lock"))
            .unwrap()
    };
    taken.lock().unwrap();
    for _ in 0..2 {
        room.stays(&who, &sheet, "task", None, Refused::Busy);
    }
    taken.unlock().unwrap();

    room.shift(&who, &sheet, SECOND, "task", None).unwrap();
}
