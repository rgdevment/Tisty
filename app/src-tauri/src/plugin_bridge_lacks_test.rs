use std::collections::BTreeMap;

use serde_json::json;
use tisty_plugin::calls::Fault;
use tisty_plugin::manifest::Reach;
use tisty_plugin::record::Grant;
use tisty_plugin::targets::Case;
use tisty_plugin::trust::Provenance;

use super::super::why::{because, failed, told as told_as, told_out};
use super::testing::{
    MAC, barring, in_tisty, letting, missing, open, refusal, shut_inside, shut_on_top, untouched,
};
use super::*;

const NOTES: &str = "{home}/Documents/notes/**";
const SKILLS: &str = "{home}/.claude/skills/**";

fn grant(id: &str) -> Grant {
    Grant {
        id: id.to_owned(),
        required: false,
        reach: Reach::Everything,
        within: None,
    }
}

fn record(declared: &[&str], granted: &[&str], linked: &[&str]) -> Installed {
    Installed {
        id: "kanban-board".to_owned(),
        name: "Kanban".to_owned(),
        version: "1.0.0".to_owned(),
        api: "1.0.0".to_owned(),
        print: "abc".to_owned(),
        provenance: Provenance::Reviewed,
        sealed_by: None,
        declared: declared.iter().map(|one| grant(one)).collect(),
        granted: granted.iter().map(|one| grant(one)).collect(),
        guides: BTreeMap::new(),
        linked: linked.iter().map(|one| (*one).to_owned()).collect(),
        stated: Default::default(),
    }
}

fn bases<T>(home: &Path, run: impl FnOnce(&Bases<'_>) -> T) -> T {
    let env = |_: &str| None;
    run(&Bases {
        home: Some(home),
        wsl: &[],
        env: &env,
        own: &in_tisty,
        case: Case::Kept,
    })
}

fn system(ask: Ask) -> Lacks {
    Lacks::system(ask)
}

#[test]
fn a_refusal_with_nothing_lacking_reaches_the_window_as_its_number_and_word_alone() {
    for (why, code, word) in [
        (Refused::Denied, 1, "denied"),
        (Refused::Busy, 2, "busy"),
        (Refused::TooBig, 9, "too-big"),
    ] {
        assert_eq!(
            serde_json::to_value(Fault::from(why)).unwrap(),
            json!({ "code": code, "message": word })
        );
    }
}

#[test]
fn what_is_lacking_goes_in_the_data_of_the_refusal() {
    let told = |lacks| serde_json::to_value(Fault::from(Refused::Lacks(lacks))).unwrap();
    assert_eq!(
        told(system(Ask::Now)),
        json!({
            "code": 14,
            "message": "barred",
            "data": { "lacks": { "by": "system", "permission": "folders", "ask": "now" } },
        })
    );
    let off = person(&record(&["linked.read"], &[], &[]), Method::LinkedGet).unwrap();
    assert_eq!(
        told(off),
        json!({
            "code": 1,
            "message": "denied",
            "data": { "lacks": { "by": "person", "permission": "linked.read", "ask": "settings" } },
        })
    );
    let none = nowhere_on(Method::PlatformListWsl, Os::Macos).unwrap();
    assert_eq!(
        told(none),
        json!({
            "code": 15,
            "message": "absent",
            "data": { "lacks": { "by": "nowhere", "permission": "platform.wsl", "ask": "never" } },
        })
    );
}

#[test]
fn a_permission_turned_off_is_in_settings_and_one_never_asked_for_is_not() {
    let off = record(&["tasks.read"], &[], &[]);
    assert_eq!(
        person(&off, Method::TasksList).map(|one| one.ask),
        Some(Ask::Settings)
    );
    assert_eq!(
        person(&off, Method::DocsList).map(|one| one.ask),
        Some(Ask::Never)
    );
}

#[test]
fn a_granted_permission_lacks_nothing_whatever_its_reach() {
    let mut narrow = record(&["tasks.read"], &["tasks.read"], &[]);
    narrow.granted[0].reach = Reach::List("one".to_owned());
    assert_eq!(person(&narrow, Method::TasksGet), None);
}

#[test]
fn any_linked_permission_opens_the_ask_for_files() {
    let reads = record(&["linked.read"], &["linked.read"], &[]);
    assert_eq!(person(&reads, Method::LinkedAsk), None);
    let off = record(&["linked.read"], &[], &[]);
    assert_eq!(
        person(&off, Method::LinkedAsk).map(|one| one.ask),
        Some(Ask::Settings)
    );
}

#[test]
fn reading_documents_lacks_nothing_with_a_private_type_and_names_it_when_only_that_is_off() {
    let given = record(&["docs.private"], &["docs.private"], &[]);
    assert_eq!(person(&given, Method::DocsGet), None);

    let off = person(&record(&["docs.private"], &[], &[]), Method::DocsGet).unwrap();
    assert_eq!((off.permission, off.ask), ("docs.private", Ask::Settings));
    let both = person(
        &record(&["docs.read", "docs.private"], &[], &[]),
        Method::DocsGet,
    )
    .unwrap();
    assert_eq!((both.permission, both.ask), ("docs.read", Ask::Settings));
}

#[test]
fn wsl_is_there_on_windows_alone() {
    assert_eq!(nowhere_on(Method::PlatformListWsl, Os::Windows), None);
    assert!(nowhere_on(Method::PlatformListWsl, Os::Macos).is_some());
    assert_eq!(nowhere_on(Method::LinkedGet, Os::Macos), None);
}

#[test]
fn a_call_cut_off_says_what_was_taken_back() {
    let now = record(&["linked.read"], &[], &[]);
    assert!(matches!(
        taken_back(Some(&now), Method::LinkedGet),
        Refused::Lacks(Lacks {
            by: By::Person,
            ask: Ask::Settings,
            ..
        })
    ));
    let without_the_file = record(&["linked.read"], &["linked.read"], &[]);
    assert_eq!(
        taken_back(Some(&without_the_file), Method::LinkedGet),
        Refused::Unapproved
    );
    let narrowed = record(&["tasks.read"], &["tasks.read"], &[]);
    assert_eq!(
        taken_back(Some(&narrowed), Method::TasksList),
        Refused::Stopped
    );
    assert_eq!(taken_back(None, Method::TasksList), Refused::Stopped);
}

#[test]
fn each_folder_with_a_yes_of_its_own_is_told_apart() {
    let home = Path::new("/Users/ana");
    let of = |at: &str| guarded(MAC, Some(home), Path::new(at));
    assert_eq!(
        of("/Users/ana/Documents/notes/a.md"),
        Some(home.join("Documents"))
    );
    assert_eq!(of("/Users/ana/Documents"), Some(home.join("Documents")));
    assert_eq!(
        of("/Users/ana/documents/a.md"),
        Some(home.join("Documents"))
    );
    assert_eq!(
        of("/Users/ana/Library/CloudStorage/Dropbox/a/b.md"),
        Some(home.join("Library").join("CloudStorage").join("Dropbox"))
    );
    assert_eq!(of("/Users/ana/Library/CloudStorage"), None);
    assert_eq!(of("/Users/ana/Documentos/a.md"), None);
    assert_eq!(of("/Users/ana/.claude/skills/a.md"), None);
    assert_eq!(
        of("/Volumes/Disk/a/b.md"),
        Some(Path::new("/Volumes").join("Disk"))
    );
    assert_eq!(of("/Volumes"), None);
}

#[test]
fn a_home_on_a_drive_is_still_the_home() {
    let home = Path::new("/Volumes/Work/ana");
    assert_eq!(
        guarded(MAC, Some(home), &home.join(".claude/a.md")),
        None,
        "its own folders bring up no question"
    );
    assert_eq!(
        guarded(MAC, Some(home), &home.join("Documents/a.md")),
        Some(home.join("Documents"))
    );
}

#[test]
fn a_folder_never_asked_for_is_told_without_a_look() {
    let room = tempfile::tempdir().unwrap();
    let home = Path::new("/Users/ana");
    assert_eq!(
        untouched(room.path()).lacking(Some(home), &home.join("Documents/a.md")),
        Some(system(Ask::Now))
    );
}

#[test]
fn once_asked_for_a_folder_is_told_as_it_stands_today() {
    let room = tempfile::tempdir().unwrap();
    let home = Path::new("/Users/ana");
    let at = home.join("Documents/a.md");

    barring(room.path()).knock(Some(home), [at.clone()]);

    assert_eq!(
        barring(room.path()).lacking(Some(home), &at),
        Some(system(Ask::Settings)),
        "a no is changed only in the system's settings"
    );
    assert_eq!(letting(room.path()).lacking(Some(home), &at), None);
    assert_eq!(
        letting(room.path()).lacking(Some(home), Path::new("/Volumes/Disk/a.md")),
        Some(system(Ask::Now)),
        "the yes to one folder is not a yes to another"
    );
}

#[test]
fn a_folder_that_is_not_there_brought_up_no_question() {
    let room = tempfile::tempdir().unwrap();
    let home = Path::new("/Users/ana");
    let at = home.join("Documents/a.md");

    missing(room.path()).knock(Some(home), [at.clone()]);

    assert_eq!(
        untouched(room.path()).lacking(Some(home), &at),
        Some(system(Ask::Now)),
        "once it is there it is still to be asked for"
    );
    assert_eq!(missing(room.path()).lacking(Some(home), &at), None);
}

#[test]
fn what_was_asked_on_another_computer_says_nothing_here() {
    let room = tempfile::tempdir().unwrap();
    let home = Path::new("/Users/ana");
    let asked = Asked {
        machine: "another".to_owned(),
        folders: BTreeSet::from([home.join("Documents")]),
    };
    std::fs::write(room.path().join(ASKED), serde_json::to_vec(&asked).unwrap()).unwrap();

    assert_eq!(
        untouched(room.path()).lacking(Some(home), &home.join("Documents/a.md")),
        Some(system(Ask::Now))
    );
}

#[test]
fn nothing_is_knocked_at_where_the_system_asks_nothing() {
    let room = tempfile::tempdir().unwrap();
    let home = Path::new("/Users/ana");
    letting(room.path()).knock(Some(home), [home.join(".claude/a.md")]);
    open().knock(Some(home), [home.join("Documents/a.md")]);
    assert!(!room.path().join(ASKED).exists());
}

#[test]
fn only_the_privacy_refusal_in_a_guarded_folder_sends_to_settings() {
    let room = tempfile::tempdir().unwrap();
    let home = Path::new("/Users/ana");
    let mac = letting(room.path());
    let said = |at: &str, why: Error| mac.refused(Some(home), &home.join(at), &why);

    assert_eq!(
        said("Documents/a.md", refusal(MAC.refuses_with)),
        Some(system(Ask::Settings))
    );
    assert_eq!(
        said("Documents/a.md", ErrorKind::PermissionDenied.into()),
        Some(system(Ask::Never)),
        "closed by its own permissions"
    );
    assert_eq!(
        said(".claude/a.md", ErrorKind::PermissionDenied.into()),
        Some(system(Ask::Never))
    );
    assert_eq!(said("Documents/a.md", ErrorKind::NotFound.into()), None);
}

#[test]
fn the_standing_of_a_method_looks_first_at_the_system_and_the_person() {
    let room = tempfile::tempdir().unwrap();
    let doors = untouched(room.path());
    let one = record(&["linked.read", "tasks.read"], &["tasks.read"], &[NOTES]);
    let told = |method| {
        bases(Path::new("/Users/ana"), |bases| {
            standing(&one, method, None, &doors, bases)
        })
    };
    assert_eq!(told(Method::TasksList), Ok(None));
    assert_eq!(
        told(Method::LinkedGet).unwrap().map(|one| one.by),
        Some(By::Person)
    );
}

#[test]
fn the_standing_of_one_file_is_that_of_its_folder() {
    let room = tempfile::tempdir().unwrap();
    let home = room.path();
    let doors = untouched(home);
    let one = record(&["linked.read"], &["linked.read"], &[NOTES]);
    let told = |path| {
        bases(home, |bases| {
            standing(&one, Method::LinkedGet, Some(path), &doors, bases)
        })
    };
    assert_eq!(
        told("{home}/Documents/notes/a.md"),
        Ok(Some(system(Ask::Now)))
    );
    assert_eq!(
        told("{home}/Documents/else/a.md"),
        Err(Refused::Unapproved),
        "a name the person did not approve tells nothing of its folder"
    );
    assert_eq!(told("no such name"), Err(Refused::Invalid));
}

#[test]
fn with_no_file_named_one_place_within_reach_is_enough() {
    let room = tempfile::tempdir().unwrap();
    let home = room.path();
    let told = |linked: &[&str]| {
        let one = record(&["linked.read"], &["linked.read"], linked);
        bases(home, |bases| {
            standing(&one, Method::LinkedList, None, &letting(room.path()), bases)
        })
    };
    assert_eq!(told(&[NOTES, SKILLS]), Ok(None));
    assert_eq!(told(&[NOTES]), Ok(Some(system(Ask::Now))));
    assert_eq!(
        told(&[]),
        Ok(None),
        "with none approved there is nothing barred"
    );
}

#[test]
fn a_yes_to_every_cloud_knocks_at_each_one() {
    let room = tempfile::tempdir().unwrap();
    let home = room.path();
    let clouds = home.join("Library").join("CloudStorage");
    std::fs::create_dir_all(clouds.join("Dropbox")).unwrap();
    std::fs::create_dir_all(clouds.join("OneDrive")).unwrap();
    let doors = letting(home);

    doors.knock(Some(home), [clouds.clone()]);

    assert_eq!(doors.unasked(Some(home), &clouds.join("Dropbox")), None);
    assert_eq!(doors.unasked(Some(home), &clouds.join("OneDrive")), None);
    assert!(doors.unasked(Some(home), &clouds.join("Box")).is_some());
}

#[test]
fn a_place_let_in_is_open_though_the_top_of_its_folder_cannot_be_listed() {
    let room = tempfile::tempdir().unwrap();
    let home = Path::new("/Users/ana");
    let doors = shut_on_top(room.path());
    let notes = home.join("Documents/notes");

    doors.knock(Some(home), [notes.clone()]);

    assert_eq!(doors.lacking(Some(home), &notes), None);
}

#[test]
fn the_person_is_shown_each_folder_once_and_how_it_stands() {
    let room = tempfile::tempdir().unwrap();
    let home = room.path();
    let names = [NOTES, "{home}/Documents/else/**", SKILLS].map(str::to_owned);
    let folder = home.join("Documents").to_string_lossy().into_owned();
    let told = |doors: &Doors| bases(home, |bases| kept(&names, doors, bases));
    let one = |ask| {
        vec![FolderKept {
            folder: folder.clone(),
            ask,
        }]
    };

    assert_eq!(told(&letting(home)), one(Some(Ask::Now)));
    letting(home).knock(Some(home), [home.join("Documents/notes")]);
    assert_eq!(
        told(&letting(home)),
        one(None),
        "let in, it is told as well"
    );
    assert!(told(&barring(home)).contains(&one(Some(Ask::Settings))[0]));
}

#[test]
fn where_the_system_keeps_nothing_only_a_shut_folder_is_shown() {
    let room = tempfile::tempdir().unwrap();
    let home = room.path();
    let skills = home.join(".claude").join("skills");
    std::fs::create_dir_all(&skills).unwrap();
    let names = [SKILLS.to_owned()];
    let told = || bases(home, |bases| kept(&names, &open(), bases));

    assert_eq!(told(), Vec::new());
    let _shut = super::testing::Shut::at(&skills);
    assert_eq!(told().first().and_then(|one| one.ask), Some(Ask::Never));
}

#[test]
fn only_an_approved_file_is_named() {
    let one = record(&["linked.read"], &["linked.read"], &[NOTES]);
    let home = std::env::temp_dir();
    let said = |path| bases(&home, |bases| named(&one, path, bases));
    assert_eq!(said(None), Ok(vec![NOTES.to_owned()]));
    let file = "{home}/Documents/notes/a.md";
    assert_eq!(said(Some(file)), Ok(vec![file.to_owned()]));
    assert_eq!(said(Some("{home}/.claude/x.md")), Err(Refused::Unapproved));
    assert_eq!(
        said(Some(NOTES)),
        Ok(vec![NOTES.to_owned()]),
        "a name is asked for as the list told it"
    );
    assert_eq!(
        said(Some("{home}/Documents/else/**")),
        Err(Refused::Invalid)
    );
}

#[test]
fn a_name_that_reaches_every_cloud_is_told_of_each_one() {
    let room = tempfile::tempdir().unwrap();
    let home = room.path();
    let clouds = home.join("Library").join("CloudStorage");
    std::fs::create_dir_all(clouds.join("Dropbox")).unwrap();
    std::fs::create_dir_all(clouds.join("OneDrive")).unwrap();
    const CLOUDS: &str = "{home}/Library/CloudStorage/**";
    let one = record(&["linked.read"], &["linked.read"], &[CLOUDS]);
    let told = |doors: &Doors| {
        bases(home, |bases| {
            (
                standing(&one, Method::LinkedList, None, doors, bases),
                kept(&one.linked, doors, bases),
            )
        })
    };

    let (stands, folders) = told(&letting(home));
    assert_eq!(stands, Ok(Some(system(Ask::Now))));
    assert_eq!(folders.len(), 2);

    letting(home).knock(Some(home), [clouds.join("Dropbox")]);
    let (stands, folders) = told(&letting(home));
    assert_eq!(stands, Ok(None), "one of them is enough");
    let asks: Vec<_> = folders.iter().map(|one| one.ask).collect();
    assert_eq!(asks, [None, Some(Ask::Now)]);
}

#[test]
fn a_place_shut_by_its_own_permissions_does_not_shut_the_folder_it_is_in() {
    let room = tempfile::tempdir().unwrap();
    let home = room.path();
    let names = [NOTES, "{home}/Documents/shut/**"].map(str::to_owned);
    let doors = shut_inside(home);
    doors.knock(Some(home), [home.join("Documents/notes")]);

    let told = bases(home, |bases| kept(&names, &doors, bases));

    let said: Vec<_> = told
        .iter()
        .map(|one| (Path::new(&one.folder).to_owned(), one.ask))
        .collect();
    assert_eq!(
        said,
        [
            (home.join("Documents"), None),
            (home.join("Documents").join("shut"), Some(Ask::Never)),
        ]
    );
}

#[test]
fn a_file_of_tisty_is_not_named_though_a_pattern_reaches_it() {
    let one = record(
        &["linked.read"],
        &["linked.read"],
        &["{home}/.tisty/data/**"],
    );
    let home = std::env::temp_dir();
    let file = "{home}/.tisty/data/docs/a.md";

    assert_eq!(
        bases(&home, |bases| named(&one, Some(file), bases)),
        Err(Refused::Unapproved)
    );
}

fn told_of(fault: Fault) -> serde_json::Value {
    serde_json::to_value(told_out(fault)).unwrap()
}

#[test]
fn a_computers_name_goes_to_no_plugin() {
    let behind = failed(tisty_core::Error::BehindAPeer {
        device: "Laptop".to_owned(),
        version: 99,
    });

    assert_eq!(told_of(behind), json!({ "code": 13, "message": "behind" }));
}

#[test]
fn every_reason_without_a_name_goes_out() {
    for code in [
        "storeNewer",
        "storeBusy",
        "documentLocked",
        "documentAway",
        "documentBeingWritten",
        "documentHeldOpen",
        "compactionUnjudged",
        "agentHookNoAgent",
        "agentHookChangedSince",
        "agentHookNoMachine",
        "agentHookNameTaken",
        "agentHookUnread",
        "agentHookUnseen",
        "agentHookFoundGone",
        "agentHookFoundSecret",
    ] {
        let fault = because(Refused::Unfit, crate::Refusal::of(code));

        assert_eq!(told_of(fault)["reason"], json!({ "code": code }), "{code}");
    }
}

#[test]
fn a_name_that_tells_nothing_new_is_kept_with_its_reason() {
    for (code, name) in [
        ("docComing", "2026-01-01-trip.md"),
        ("noSuchDoc", "2026-01-01-trip.md"),
        ("documentMoved", "2026-01-01-trip.md"),
        ("documentTooLong", "50.0 MB"),
        ("ideaTooLong", "140"),
        ("agentHookNotFound", "claude"),
        ("agentSkillTaken", "pdf"),
        ("wslUnread", "Ubuntu"),
        ("wslHome", "Ubuntu"),
    ] {
        let fault = told_as(crate::Refusal::about(code, name));

        assert_eq!(
            told_of(fault)["reason"],
            json!({ "code": code, "name": name }),
            "{code}"
        );
    }
}

#[test]
fn a_name_that_may_be_a_path_a_computer_or_a_title_drops_the_whole_reason() {
    for (code, name) in [
        ("internalNamed", "C:/secret"),
        ("cannotWrite", "C:/secret/a.md"),
        ("settingsMoved", "C:/secret/settings.json"),
        ("diaryBehind", "Laptop"),
        ("agentHookUntied", "A private title"),
        ("notKeptBefore", "A private title"),
    ] {
        let fault = told_as(crate::Refusal::about(code, name));

        assert_eq!(
            told_of(fault),
            json!({ "code": -32603, "message": "failed" }),
            "{code}"
        );
    }
}

#[test]
fn a_document_too_big_is_told_as_that_with_no_reason() {
    let too_big = told_as(crate::Refusal::about("documentTooBig", "50.0 MB"));

    assert_eq!(told_of(too_big), json!({ "code": 9, "message": "too-big" }));
}

#[test]
fn a_second_permission_can_still_be_asked_for_only_while_it_is_turned_off() {
    let off = record(&["tasks.read"], &[], &[]);
    let never = record(&[], &[], &[]);

    for (record, ask) in [(&off, Ask::Settings), (&never, Ask::Never)] {
        assert_eq!(
            of(record, "tasks.read"),
            Refused::Lacks(Lacks {
                by: By::Person,
                permission: "tasks.read",
                ask,
            })
        );
    }
}

#[test]
fn a_denial_always_comes_with_what_is_lacking() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut read = 0;
    for entry in std::fs::read_dir(src).unwrap().map(Result::unwrap) {
        let name = entry.file_name().into_string().unwrap();
        if !name.starts_with("plugin_") || name.ends_with("_test.rs") {
            continue;
        }
        let Ok(text) = std::fs::read_to_string(entry.path()) else {
            continue;
        };
        read += 1;
        assert!(
            !text.contains("Refused::Denied"),
            "{name} denies without naming the permission: answer with lacks::of"
        );
    }
    assert!(read > 20);
}

#[test]
fn a_call_that_needs_a_second_permission_says_so_when_only_its_own_is_given() {
    let both: Vec<_> = tisty_plugin::bridge::METHODS
        .iter()
        .filter_map(|(name, method)| Some((*name, *method, method.also()?)))
        .collect();
    assert!(both.iter().any(|(name, ..)| *name == "agents.list"));
    for (name, method, also) in both {
        let own = method.permission();
        let lacks = person(&record(&[own, also], &[own], &[]), method).unwrap();
        assert_eq!(
            (lacks.permission, lacks.ask),
            (also, Ask::Settings),
            "{name}"
        );
        assert_eq!(
            person(&record(&[], &[own, also], &[]), method),
            None,
            "{name}"
        );
    }
}
