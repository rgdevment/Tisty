use std::collections::BTreeMap;

use serde_json::json;
use tisty_plugin::manifest::Reach;
use tisty_plugin::record::Grant;
use tisty_plugin::trust::Provenance;

use super::*;

fn holding(granted: &[&str]) -> Installed {
    let granted: Vec<Grant> = granted
        .iter()
        .map(|id| Grant {
            id: (*id).to_owned(),
            required: false,
            reach: Reach::Everything,
            within: None,
        })
        .collect();
    Installed {
        id: "pomodoro".to_owned(),
        name: "Pomodoro".to_owned(),
        version: "1.0.0".to_owned(),
        api: "1.0.0".to_owned(),
        print: "abc".to_owned(),
        provenance: Provenance::Loose,
        declared: granted.clone(),
        granted,
        guides: BTreeMap::new(),
        linked: Vec::new(),
        stated: tisty_plugin::runs::Stated::default(),
        sealed_by: None,
    }
}

fn all() -> Installed {
    holding(&["notices.show", "ui.open", "ui.views"])
}

fn text_of(said: &str) -> Result<String, Fault> {
    asked(&all(), &json!({ "text": said })).map(|asked| asked.text)
}

#[test]
fn without_its_permission_no_notice_is_shown() {
    let said = asked(&holding(&["ui.open"]), &json!({ "text": "Break" }));
    assert_eq!(
        said,
        Err(unpermitted("notices.show", tisty_plugin::calls::Ask::Never).into())
    );
}

#[test]
fn the_text_is_one_plain_line_with_nothing_that_turns_it_around() {
    assert_eq!(
        text_of("  Time\n\tfor a   break ").unwrap(),
        "Time for a break"
    );
    assert_eq!(text_of("Tis\u{202e}ty\u{7}").unwrap(), "Tisty");
}

#[test]
fn a_text_that_says_nothing_or_too_much_is_invalid() {
    for said in ["", "  \n ", "\u{200b}\u{3164}"] {
        assert_eq!(text_of(said), Err(Fault::invalid("text")), "{said:?}");
    }
    assert!(text_of(&"ñ".repeat(LONGEST_NOTICE)).is_ok());
    assert_eq!(
        text_of(&"ñ".repeat(LONGEST_NOTICE + 1)),
        Err(Fault::invalid("text"))
    );
    assert_eq!(asked(&all(), &json!({})), Err(Fault::invalid("text")));
    assert_eq!(
        asked(&all(), &json!({ "text": 3 })),
        Err(Fault::invalid("text"))
    );
    let extra = json!({ "text": "x", "sound": true });
    assert_eq!(asked(&all(), &extra), Err(Fault::invalid("sound")));
}

#[test]
fn a_press_opens_one_task_document_or_view_and_never_a_file_or_an_address() {
    let open =
        |said: Value| asked(&all(), &json!({ "text": "x", "open": said })).map(|one| one.open);

    let kind = |kind: &str| open(json!({ "kind": kind, "id": "x1" }));

    let nothing = asked(&all(), &json!({ "text": "x" })).map(|one| one.open);
    assert_eq!(nothing, Ok(None));
    assert_eq!(kind("task"), Ok(Some(Opens::Task("x1".into()))));
    assert_eq!(kind("doc"), Ok(Some(Opens::Doc("x1".into()))));
    assert_eq!(kind("view"), Ok(Some(Opens::View("x1".into()))));
    for said in [
        json!({ "kind": "file", "id": "a/b.png" }),
        json!({ "kind": "url", "id": "https://example.com" }),
        json!({ "kind": "task", "id": "" }),
        json!({ "kind": "task", "id": 1 }),
        json!({ "kind": "task", "id": "t".repeat(tisty_plugin::calls::asks::LONGEST_OPENED + 1) }),
        json!({ "kind": "task", "id": "t", "view": "v" }),
        json!({ "kind": "task" }),
        json!({ "id": "t" }),
        json!({ "task": "t" }),
        json!({}),
        json!(null),
        json!("https://example.com"),
    ] {
        assert_eq!(open(said.clone()), Err(Fault::invalid("open")), "{said}");
    }
}

#[test]
fn a_press_opens_only_what_the_plugin_could_open_itself() {
    let bare = holding(&["notices.show"]);
    for kind in ["task", "doc", "view"] {
        let said = asked(
            &bare,
            &json!({ "text": "x", "open": { "kind": kind, "id": "x1" } }),
        );
        let fault = said.unwrap_err();
        assert_eq!(fault.why, Refused::Denied, "{kind}");
        assert!(fault.data.is_some(), "{kind} does not say what it lacks");
    }
}

#[test]
fn notices_turned_off_say_by_whom_and_where_to_turn_them_on() {
    let told = |quiet, shows| {
        lacking(quiet, || shows).map(|one| (one.why().word(), one.permission, one.ask))
    };
    assert_eq!(told(false, Shows::Yes), None);
    assert_eq!(
        told(false, Shows::Off),
        Some(("barred", NOTIFICATIONS, Ask::Settings))
    );
    assert_eq!(
        told(false, Shows::Unasked),
        Some(("barred", NOTIFICATIONS, Ask::Now))
    );
    assert_eq!(
        told(true, Shows::Yes),
        Some(("denied", NOTIFICATIONS, Ask::Settings))
    );
}

#[test]
fn only_a_system_never_asked_is_asked() {
    let asks = |quiet, shows| lacking(quiet, || shows).is_some_and(unasked);

    assert!(asks(false, Shows::Unasked));
    assert!(!asks(false, Shows::Off));
    assert!(!asks(false, Shows::Yes));
    assert!(!asks(true, Shows::Unasked));
}

#[test]
fn a_person_who_turned_them_off_in_tisty_keeps_the_system_from_being_asked() {
    lacking(true, || unreachable!("the system is not asked"));
}

fn told(plugin: &str, now: Instant, today: Date) -> Result<(), Refused> {
    noted(plugin, None, now, today).map(|_| ())
}

#[test]
fn one_plugin_is_held_to_one_every_thirty_seconds_and_another_is_not_held_by_it() {
    let (now, today) = (Instant::now(), jiff::civil::date(2026, 12, 21));
    let late = now + APART;

    assert_eq!(told("apart-one", now, today), Ok(()));
    assert_eq!(
        told("apart-one", late - Duration::from_millis(1), today),
        Err(Refused::Busy)
    );
    assert_eq!(told("apart-two", now, today), Ok(()));
    assert_eq!(told("apart-one", late, today), Ok(()));
}

#[test]
fn a_plugin_past_its_share_of_the_day_waits_for_the_next() {
    let (mut at, today) = (Instant::now(), jiff::civil::date(2026, 12, 21));
    for _ in 0..MOST_A_DAY {
        assert_eq!(told("all-day", at, today), Ok(()));
        at += APART;
    }

    assert_eq!(told("all-day", at, today), Err(Refused::Full));
    assert_eq!(told("all-day", at, today.tomorrow().unwrap()), Ok(()));
}

#[test]
fn a_notice_that_was_not_shown_leaves_the_one_before_as_it_stood() {
    let (now, today) = (Instant::now(), jiff::civil::date(2026, 12, 21));
    let last = || LAST.lock().unwrap().get("not-shown").cloned();
    let open = |id: &str| Some(Opens::Task(id.to_owned()));

    let (_, none) = noted("not-shown", open("a"), now, today).unwrap();
    unnoted("not-shown", none);
    assert_eq!(last(), None);

    noted("not-shown", open("a"), now, today).unwrap();
    let standing = last();
    let (_, before) = noted("not-shown", open("b"), now + APART, today).unwrap();
    unnoted("not-shown", before);
    assert_eq!(last(), standing);
    assert_eq!(standing.unwrap().open, open("a"));
}

#[test]
fn a_permission_taken_back_while_the_system_answered_shows_nothing() {
    let record = Installed {
        id: "taken-back".to_owned(),
        ..all()
    };
    let asked = || asked(&record, &json!({ "text": "Break" })).unwrap();
    let last = || LAST.lock().unwrap().contains_key("taken-back");

    let said = given(&record, "en", asked(), &|| true, |_| {
        unreachable!("the notice is not shown")
    });
    assert_eq!(said, Err(Refused::Cancelled));
    assert!(!last());

    assert_eq!(
        given(&record, "en", asked(), &|| false, |one| one.text == "Break"),
        Ok(())
    );
    assert!(last());
}

#[test]
fn the_heading_always_says_it_is_a_plugin_whatever_its_name() {
    for lang in ["en", "es", "fr"] {
        let said = heading(lang, "Tisty\u{202e}");
        assert!(
            said.contains("Tisty") && !said.contains('\u{202e}'),
            "{said}"
        );
        assert!(
            said.chars().count() > "«Tisty»".chars().count() + 5,
            "{said}"
        );
    }
}

#[test]
fn the_window_reads_what_a_press_opens_by_its_kind() {
    let pressed = Pressed {
        plugin: "pomodoro".to_owned(),
        open: Some(Opens::Task("t".to_owned())),
    };
    let said = serde_json::to_value(pressed).unwrap();
    assert_eq!(
        said,
        json!({ "plugin": "pomodoro", "open": { "kind": "task", "id": "t" } })
    );
}

fn link(id: &str) -> String {
    format!("tisty://notice?id={id}")
}

#[test]
fn an_address_names_a_plugin_only_by_the_id_of_the_last_notice_it_showed() {
    let now = Instant::now();
    let today = crate::today();
    let (first, _) = noted("told-of", None, now, today).unwrap();
    assert_eq!(whose(&link(&first.to_string())).as_deref(), Some("told-of"));
    let (second, _) = noted("told-of", None, now + APART, today).unwrap();
    assert_eq!(whose(&link(&first.to_string())), None);
    assert_eq!(
        whose(&link(&second.to_string())).as_deref(),
        Some("told-of")
    );
    for said in [
        link(&Ulid::generate().to_string()),
        link("told-of"),
        link(""),
        format!("tisty://task?id={second}"),
        format!("https://notice?id={second}"),
        second.to_string(),
    ] {
        assert_eq!(whose(&said), None, "{said}");
    }
}

fn unpermitted(permission: &'static str, ask: tisty_plugin::calls::Ask) -> Refused {
    Refused::Lacks(tisty_plugin::calls::Lacks {
        by: tisty_plugin::calls::By::Person,
        permission,
        ask,
    })
}
