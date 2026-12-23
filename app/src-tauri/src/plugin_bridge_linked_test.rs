use super::*;
use crate::plugin_bridge::lacks::testing::{Shut, barring, in_tisty, letting, open, untouched};
use crate::plugin_bridge::linking::link;

const SKILLS: &str = "{home}/.claude/skills/**";

fn approved() -> Vec<String> {
    vec![SKILLS.to_owned()]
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

fn put(home: &Path, rest: &str, bytes: &[u8]) -> PathBuf {
    let at = home.join(rest);
    std::fs::create_dir_all(at.parent().unwrap()).unwrap();
    std::fs::write(&at, bytes).unwrap();
    at
}

fn list(home: &Path) -> LinkedList {
    bases(home, |bases| {
        listed(&approved(), bases, &open(), &|| false).unwrap()
    })
}

fn paths(list: &LinkedList) -> Vec<&str> {
    list.items.iter().map(|one| one.path.as_str()).collect()
}

fn read_one(home: &Path, said: &str) -> Result<LinkedText, Refused> {
    bases(home, |bases| read(&approved(), said, bases, &open()))
}

#[test]
fn the_list_finds_approved_files_sorted_with_their_size() {
    let home = tempfile::tempdir().unwrap();
    put(home.path(), ".claude/skills/b/SKILL.md", b"12345");
    put(home.path(), ".claude/skills/a.md", b"123");

    let found = list(home.path());

    assert_eq!(
        paths(&found),
        [
            "{home}/.claude/skills/a.md",
            "{home}/.claude/skills/b/SKILL.md"
        ]
    );
    assert_eq!(found.items[0].bytes, 3);
    assert_eq!(found.items[1].bytes, 5);
    assert!(!found.more);
}

#[test]
fn the_list_skips_files_outside_the_approved_patterns() {
    let home = tempfile::tempdir().unwrap();
    put(home.path(), ".claude/skills/a.md", b"a");
    put(home.path(), ".claude/agents/b.md", b"b");
    put(home.path(), "notes.md", b"c");

    assert_eq!(paths(&list(home.path())), ["{home}/.claude/skills/a.md"]);
}

#[test]
fn the_list_skips_denied_names() {
    let home = tempfile::tempdir().unwrap();
    put(home.path(), ".claude/skills/a.md", b"a");
    put(home.path(), ".claude/skills/settings.json", b"{}");
    put(home.path(), ".claude/skills/x/auth.json", b"{}");

    assert_eq!(paths(&list(home.path())), ["{home}/.claude/skills/a.md"]);
}

#[test]
fn the_list_is_empty_when_the_folder_does_not_exist() {
    let home = tempfile::tempdir().unwrap();

    let found = list(home.path());

    assert!(found.items.is_empty());
    assert!(!found.more);
}

#[test]
fn the_list_is_empty_without_a_home() {
    let env = |_: &str| None;
    let none = Bases {
        home: None,
        wsl: &[],
        env: &env,
        own: &in_tisty,
        case: Case::Kept,
    };

    assert!(
        listed(&approved(), &none, &open(), &|| false)
            .unwrap()
            .items
            .is_empty()
    );
}

#[test]
fn the_list_stops_when_told_to() {
    let home = tempfile::tempdir().unwrap();
    put(home.path(), ".claude/skills/a.md", b"a");

    let found = bases(home.path(), |bases| {
        listed(&approved(), bases, &open(), &|| true).unwrap()
    });

    assert!(found.items.is_empty());
}

#[test]
fn the_list_never_follows_a_linked_folder() {
    let home = tempfile::tempdir().unwrap();
    let outside = tempfile::tempdir().unwrap();
    put(outside.path(), "x.md", b"x");
    put(home.path(), ".claude/skills/a.md", b"a");
    if !link(outside.path(), &home.path().join(".claude/skills/linked")) {
        return;
    }

    assert_eq!(paths(&list(home.path())), ["{home}/.claude/skills/a.md"]);
}

#[test]
fn the_list_never_follows_a_linked_file() {
    let home = tempfile::tempdir().unwrap();
    let outside = put(tempfile::tempdir().unwrap().keep().as_path(), "x.md", b"x");
    put(home.path(), ".claude/skills/a.md", b"a");
    if !link(&outside, &home.path().join(".claude/skills/l.md")) {
        return;
    }

    assert_eq!(paths(&list(home.path())), ["{home}/.claude/skills/a.md"]);
}

#[test]
fn the_list_never_starts_from_a_linked_folder() {
    let home = tempfile::tempdir().unwrap();
    let outside = tempfile::tempdir().unwrap();
    put(outside.path(), "x.md", b"x");
    std::fs::create_dir_all(home.path().join(".claude")).unwrap();
    if !link(outside.path(), &home.path().join(".claude/skills")) {
        return;
    }

    assert!(list(home.path()).items.is_empty());
}

#[test]
fn the_list_stops_at_two_thousand_files_and_says_there_are_more() {
    let home = tempfile::tempdir().unwrap();
    let dir = home.path().join(".claude/skills");
    std::fs::create_dir_all(&dir).unwrap();
    for n in 0..=MOST_FILES {
        std::fs::write(dir.join(format!("{n:05}.md")), b"x").unwrap();
    }

    let found = list(home.path());

    assert_eq!(found.items.len(), MOST_FILES);
    assert!(found.more);
}

#[test]
fn the_list_with_exactly_two_thousand_files_says_there_are_no_more() {
    let home = tempfile::tempdir().unwrap();
    let dir = home.path().join(".claude/skills");
    std::fs::create_dir_all(&dir).unwrap();
    for n in 0..MOST_FILES {
        std::fs::write(dir.join(format!("{n:05}.md")), b"x").unwrap();
    }

    let found = list(home.path());

    assert_eq!(found.items.len(), MOST_FILES);
    assert!(!found.more);
}

#[test]
fn the_list_counts_only_the_files_the_patterns_allow() {
    let home = tempfile::tempdir().unwrap();
    for n in 0..MOST_FILES + 100 {
        put(
            home.path(),
            &format!(".claude/projects/p1/{n:05}.jsonl"),
            b"x",
        );
    }
    put(home.path(), ".claude/projects/p1/memory/m.md", b"m");
    let only_memory = vec!["{home}/.claude/projects/*/memory/**".to_owned()];

    let found = bases(home.path(), |bases| {
        listed(&only_memory, bases, &open(), &|| false).unwrap()
    });

    assert_eq!(paths(&found), ["{home}/.claude/projects/p1/memory/m.md"]);
    assert!(!found.more);
}

#[test]
fn the_list_lists_a_file_reached_by_two_overlapping_patterns_once() {
    let home = tempfile::tempdir().unwrap();
    put(home.path(), ".claude/skills/a.md", b"a");
    put(home.path(), ".claude/skills/b/c.md", b"c");
    let config = home.path().join(".claude");
    let env = |name: &str| (name == "CLAUDE_CONFIG_DIR").then(|| config.clone());
    let both = vec![
        SKILLS.to_owned(),
        "{env:CLAUDE_CONFIG_DIR}/skills/**".to_owned(),
    ];

    let found = listed(
        &both,
        &Bases {
            home: Some(home.path()),
            wsl: &[],
            env: &env,
            own: &in_tisty,
            case: Case::Kept,
        },
        &open(),
        &|| false,
    )
    .unwrap();

    assert_eq!(found.items.len(), 2);
    assert!(!found.more);
}

#[test]
fn the_list_does_not_go_deeper_than_eight_folders() {
    let home = tempfile::tempdir().unwrap();
    put(home.path(), ".claude/skills/1/2/3/4/5/6/7/ok.md", b"x");
    put(
        home.path(),
        ".claude/skills/1/2/3/4/5/6/7/8/9/deep.md",
        b"x",
    );

    assert_eq!(
        paths(&list(home.path())),
        ["{home}/.claude/skills/1/2/3/4/5/6/7/ok.md"]
    );
}

#[test]
fn the_list_lists_a_file_twice_approved_once() {
    let home = tempfile::tempdir().unwrap();
    put(home.path(), ".claude/skills/a.md", b"a");
    let twice = vec![SKILLS.to_owned(), "{home}/.claude/skills/*".to_owned()];

    let found = bases(home.path(), |bases| {
        listed(&twice, bases, &open(), &|| false).unwrap()
    });

    assert_eq!(paths(&found), ["{home}/.claude/skills/a.md"]);
}

#[test]
fn a_file_is_read_with_the_path_it_is_spelled_by() {
    let home = tempfile::tempdir().unwrap();
    put(home.path(), ".claude/skills/a.md", "hola ñ".as_bytes());

    let text = read_one(home.path(), "{home}/.claude/skills/a.md").unwrap();

    assert_eq!(text.path, "{home}/.claude/skills/a.md");
    assert_eq!(text.body.text, "hola ñ");
    assert!(!text.body.cut);
}

#[test]
fn the_list_and_a_read_are_told_under_the_names_of_the_api() {
    let home = tempfile::tempdir().unwrap();
    put(home.path(), ".claude/skills/a.md", b"123");

    assert_eq!(
        serde_json::to_value(list(home.path())).unwrap(),
        serde_json::json!({
            "items": [{"path": "{home}/.claude/skills/a.md", "bytes": 3}],
            "more": false
        })
    );
    assert_eq!(
        serde_json::to_value(read_one(home.path(), "{home}/.claude/skills/a.md").unwrap()).unwrap(),
        serde_json::json!({
            "path": "{home}/.claude/skills/a.md",
            "body": {"text": "123", "cut": false}
        })
    );
}

#[test]
fn a_path_with_a_wildcard_or_parent_steps_is_invalid() {
    let home = tempfile::tempdir().unwrap();
    put(home.path(), ".claude/skills/a.md", b"a");

    for said in [
        "{home}/.claude/skills/*",
        "{home}/.claude/skills/**",
        "{home}/.claude/skills/../skills/a.md",
        "/etc/passwd",
        "",
    ] {
        assert_eq!(read_one(home.path(), said), Err(Refused::Invalid), "{said}");
    }
}

#[test]
fn a_file_outside_the_approved_patterns_is_unapproved() {
    let home = tempfile::tempdir().unwrap();
    put(home.path(), ".claude/agents/a.md", b"a");

    assert_eq!(
        read_one(home.path(), "{home}/.claude/agents/a.md"),
        Err(Refused::Unapproved)
    );
}

#[test]
fn a_denied_name_is_unapproved_even_inside_an_approved_folder() {
    let home = tempfile::tempdir().unwrap();
    put(home.path(), ".claude/skills/settings.json", b"{}");

    assert!(read_one(home.path(), "{home}/.claude/skills/settings.json").is_err());
}

#[test]
fn a_missing_file_is_missing() {
    let home = tempfile::tempdir().unwrap();

    assert_eq!(
        read_one(home.path(), "{home}/.claude/skills/none.md"),
        Err(Refused::Missing)
    );
}

#[test]
fn a_folder_is_missing_not_a_file() {
    let home = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(home.path().join(".claude/skills/dir.md")).unwrap();

    assert_eq!(
        read_one(home.path(), "{home}/.claude/skills/dir.md"),
        Err(Refused::Missing)
    );
}

#[test]
fn a_file_past_the_body_limit_is_too_big() {
    let home = tempfile::tempdir().unwrap();
    put(
        home.path(),
        ".claude/skills/big.md",
        &vec![b'a'; BODY_AT_MOST as usize + 1],
    );

    assert_eq!(
        read_one(home.path(), "{home}/.claude/skills/big.md"),
        Err(Refused::TooBig)
    );
}

#[test]
fn a_file_exactly_at_the_body_limit_is_read() {
    let home = tempfile::tempdir().unwrap();
    put(
        home.path(),
        ".claude/skills/edge.md",
        &vec![b'a'; BODY_AT_MOST as usize],
    );

    assert!(read_one(home.path(), "{home}/.claude/skills/edge.md").is_ok());
}

#[test]
fn a_file_that_is_not_utf8_is_invalid() {
    let home = tempfile::tempdir().unwrap();
    put(home.path(), ".claude/skills/bin.md", &[0xff, 0xfe, b'a']);

    assert_eq!(
        read_one(home.path(), "{home}/.claude/skills/bin.md"),
        Err(Refused::Invalid)
    );
}

#[test]
fn a_file_holding_a_secret_is_denied() {
    let home = tempfile::tempdir().unwrap();
    put(
        home.path(),
        ".claude/skills/key.md",
        b"-----BEGIN PRIVATE KEY-----\nMIIEow\n",
    );

    assert_eq!(
        read_one(home.path(), "{home}/.claude/skills/key.md"),
        Err(Refused::Denied)
    );
}

#[test]
fn a_linked_file_is_denied() {
    let home = tempfile::tempdir().unwrap();
    let outside = put(tempfile::tempdir().unwrap().keep().as_path(), "x.md", b"x");
    if !link(&outside, &home.path().join(".claude/skills/l.md")) {
        return;
    }

    assert_eq!(
        read_one(home.path(), "{home}/.claude/skills/l.md"),
        Err(Refused::Denied)
    );
}

#[test]
fn a_file_under_a_linked_folder_is_denied() {
    let home = tempfile::tempdir().unwrap();
    let outside = tempfile::tempdir().unwrap();
    put(outside.path(), "x.md", b"x");
    if !link(outside.path(), &home.path().join(".claude/skills/linked")) {
        return;
    }

    assert_eq!(
        read_one(home.path(), "{home}/.claude/skills/linked/x.md"),
        Err(Refused::Denied)
    );
}

const MOVED: &str = "{env:CLAUDE_CONFIG_DIR}/skills/**";

fn moved<T>(home: &Path, folder: &Path, run: impl FnOnce(&[String], &Bases<'_>) -> T) -> T {
    let env = |name: &str| (name == "CLAUDE_CONFIG_DIR").then(|| folder.to_path_buf());
    run(
        &[MOVED.to_owned()],
        &Bases {
            home: Some(home),
            wsl: &[],
            env: &env,
            own: &in_tisty,
            case: Case::Kept,
        },
    )
}

#[test]
fn a_moved_app_folder_is_listed_and_read() {
    let home = tempfile::tempdir().unwrap();
    let folder = tempfile::tempdir().unwrap();
    put(folder.path(), "skills/a.md", b"a");

    moved(home.path(), folder.path(), |approved, bases| {
        assert_eq!(
            paths(&listed(approved, bases, &open(), &|| false).unwrap()),
            ["{env:CLAUDE_CONFIG_DIR}/skills/a.md"]
        );
        assert!(
            read(
                approved,
                "{env:CLAUDE_CONFIG_DIR}/skills/a.md",
                bases,
                &open()
            )
            .is_ok()
        );
    });
}

#[test]
fn a_moved_app_folder_that_is_itself_a_link_gives_nothing() {
    let home = tempfile::tempdir().unwrap();
    let outside = tempfile::tempdir().unwrap();
    put(outside.path(), "skills/a.md", b"a");
    let folder = home.path().join("moved");
    if !link(outside.path(), &folder) {
        return;
    }

    moved(home.path(), &folder, |approved, bases| {
        assert!(
            listed(approved, bases, &open(), &|| false)
                .unwrap()
                .items
                .is_empty()
        );
        assert_eq!(
            read(
                approved,
                "{env:CLAUDE_CONFIG_DIR}/skills/a.md",
                bases,
                &open()
            ),
            Err(Refused::Denied)
        );
    });
}

#[test]
fn a_home_that_is_itself_a_link_is_still_read() {
    let real = tempfile::tempdir().unwrap();
    put(real.path(), ".claude/skills/a.md", b"a");
    let beside = tempfile::tempdir().unwrap();
    let home = beside.path().join("me");
    if !link(real.path(), &home) {
        return;
    }

    assert_eq!(paths(&list(&home)), ["{home}/.claude/skills/a.md"]);
    assert!(read_one(&home, "{home}/.claude/skills/a.md").is_ok());
}

const NOTES: &str = "{home}/Documents/notes/**";

#[test]
fn a_list_the_system_let_tisty_into_nowhere_fails_instead_of_coming_empty() {
    let home = tempfile::tempdir().unwrap();
    put(home.path(), "Documents/notes/a.md", b"a");

    let found = bases(home.path(), |bases| {
        listed(&[NOTES.to_owned()], bases, &barring(home.path()), &|| false)
    });

    assert!(matches!(found, Err(Refused::Lacks(lacks)) if lacks.why() == Refused::Barred));
}

#[test]
fn a_list_short_of_a_barred_place_says_which() {
    let home = tempfile::tempdir().unwrap();
    put(home.path(), "Documents/notes/a.md", b"a");
    let env = |_: &str| None;
    put(home.path(), ".claude/skills/a.md", b"a");
    let both = [SKILLS.to_owned(), NOTES.to_owned()];
    let here = Bases {
        home: Some(home.path()),
        wsl: &[],
        env: &env,
        own: &in_tisty,
        case: Case::Kept,
    };

    let found = listed(&both, &here, &letting(home.path()), &|| false).unwrap();

    assert_eq!(paths(&found), ["{home}/.claude/skills/a.md"]);
    assert_eq!(found.barred, [NOTES]);
}

#[test]
fn a_whole_list_carries_no_word_of_what_is_barred() {
    let home = tempfile::tempdir().unwrap();
    put(home.path(), ".claude/skills/a.md", b"a");
    let said = serde_json::to_value(list(home.path())).unwrap();
    assert!(said.get("barred").is_none());
}

#[test]
fn a_file_in_a_folder_never_asked_for_is_not_opened() {
    let home = tempfile::tempdir().unwrap();
    put(home.path(), "Documents/notes/a.md", b"a");
    let doors = untouched(home.path());

    let said = bases(home.path(), |bases| {
        read(
            &[NOTES.to_owned()],
            "{home}/Documents/notes/a.md",
            bases,
            &doors,
        )
    });

    assert!(matches!(said, Err(Refused::Lacks(lacks)) if lacks.why() == Refused::Barred));
}

#[test]
fn a_name_not_approved_is_refused_as_such_wherever_it_is() {
    let home = tempfile::tempdir().unwrap();
    let doors = untouched(home.path());

    let said = bases(home.path(), |bases| {
        read(&approved(), "{home}/Documents/notes/a.md", bases, &doors)
    });

    assert_eq!(said, Err(Refused::Unapproved));
}

#[test]
fn a_folder_closed_by_its_permissions_is_barred_and_nothing_can_ask_for_it() {
    let home = tempfile::tempdir().unwrap();
    put(home.path(), ".claude/skills/shut/a.md", b"a");
    let _shut = Shut::at(&home.path().join(".claude/skills/shut"));

    let alone = bases(home.path(), |bases| {
        listed(&approved(), bases, &open(), &|| false)
    });
    let Err(Refused::Lacks(lacks)) = alone else {
        panic!("a folder kept from Tisty was told as {alone:?}");
    };
    let said = serde_json::to_value(lacks).unwrap();
    assert_eq!(said["by"], "system");
    assert_eq!(said["ask"], "never");

    put(home.path(), ".claude/skills/b.md", b"b");
    let found = list(home.path());
    assert_eq!(paths(&found), ["{home}/.claude/skills/b.md"]);
    assert_eq!(found.barred, [SKILLS]);
}

#[test]
fn a_file_closed_by_its_permissions_is_barred_and_not_missing() {
    let home = tempfile::tempdir().unwrap();
    let at = put(home.path(), ".claude/skills/a.md", b"a");
    let _shut = Shut::at(&at);

    let said = read_one(home.path(), "{home}/.claude/skills/a.md");

    assert!(matches!(said, Err(Refused::Lacks(lacks)) if lacks.why() == Refused::Barred));
}

#[test]
fn a_walk_never_enters_a_guarded_folder_nobody_was_asked_for() {
    let home = tempfile::tempdir().unwrap();
    put(home.path(), "Library/CloudStorage/Dropbox/a.md", b"a");
    let clouds = ["{home}/Library/CloudStorage/**".to_owned()];

    let found = bases(home.path(), |bases| {
        listed(&clouds, bases, &letting(home.path()), &|| false)
    });

    assert!(matches!(found, Err(Refused::Lacks(lacks)) if lacks.why() == Refused::Barred));
}

#[test]
fn what_is_behind_a_link_is_not_looked_into_to_tell_whether_it_is_open() {
    let home = tempfile::tempdir().unwrap();
    put(home.path(), "Documents/skills/a.md", b"a");
    if !link(
        &home.path().join("Documents/skills"),
        &home.path().join(".claude/skills"),
    ) {
        return;
    }
    let doors = untouched(home.path());
    let skills = home.path().join(".claude/skills");

    assert_eq!(doors.lacking(Some(home.path()), &skills), None);
    assert_eq!(doors.lacking(Some(home.path()), &skills.join("a.md")), None);
    let found = bases(home.path(), |bases| {
        listed(&approved(), bases, &doors, &|| false)
    });
    assert!(found.unwrap().items.is_empty());
}

#[test]
fn a_file_of_tisty_is_neither_listed_nor_read_though_a_pattern_reaches_it() {
    let home = tempfile::tempdir().unwrap();
    put(home.path(), "apps/kept/.tisty/data/docs/a.md", b"mine");
    put(home.path(), "apps/kept/notes/b.md", b"theirs");
    let approved = vec!["{home}/apps/kept/**".to_owned()];

    let (found, read) = bases(home.path(), |bases| {
        (
            listed(&approved, bases, &open(), &|| false).unwrap(),
            read(
                &approved,
                "{home}/apps/kept/.tisty/data/docs/a.md",
                bases,
                &open(),
            ),
        )
    });

    assert_eq!(paths(&found), ["{home}/apps/kept/notes/b.md"]);
    assert_eq!(read, Err(Refused::Unapproved));
}

#[test]
fn no_pattern_reaches_the_tisty_of_this_computer() {
    let home = Current.home().unwrap();
    let own = Current.defaults().unwrap();
    let kept = [
        (own.data, "docs/a.md"),
        (own.config, "private/plugins/addon-records/acme.json"),
        (own.cache, "a.md"),
    ];
    with_bases_here(|bases| {
        for (folder, file) in kept {
            let Ok(under) = folder.strip_prefix(&home) else {
                continue;
            };
            let names: Vec<_> = under
                .components()
                .map(|one| one.as_os_str().to_string_lossy())
                .collect();
            let pattern = format!("{{home}}/{}/**", names.join("/"));
            assert!(targets::parse(&pattern).is_some(), "{pattern}");

            let at = folder.join(file);
            assert!(!targets::allows(&[pattern], &at, bases), "{at:?}");
        }
    });
}

// The day a distribution gets a base, its `/mnt/<drive>` reaches this computer's Tisty by a name `own` does not know.
#[test]
fn a_name_in_a_distribution_reaches_nothing_yet() {
    let said = "{wsl}/mnt/c/**";
    assert!(targets::parse(said).is_some());

    with_bases_here(|bases| {
        assert!(targets::starts(&[said.to_owned()], bases).is_empty());
        assert!(targets::unspelled("{wsl}/mnt/c/a.md", bases).is_none());
    });
}

#[test]
fn a_file_of_tisty_is_neither_listed_nor_read_though_a_pattern_reaches_it() {
    let home = tempfile::tempdir().unwrap();
    put(home.path(), "apps/kept/.tisty/data/docs/a.md", b"mine");
    put(home.path(), "apps/kept/notes/b.md", b"theirs");
    let approved = vec!["{home}/apps/kept/**".to_owned()];

    let (found, read) = bases(home.path(), |bases| {
        (
            listed(&approved, bases, &open(), &|| false).unwrap(),
            read(
                &approved,
                "{home}/apps/kept/.tisty/data/docs/a.md",
                bases,
                &open(),
            ),
        )
    });

    assert_eq!(paths(&found), ["{home}/apps/kept/notes/b.md"]);
    assert_eq!(read, Err(Refused::Unapproved));
}

#[test]
fn no_pattern_reaches_the_tisty_of_this_computer() {
    let home = Current.home().unwrap();
    let own = Current.defaults().unwrap();
    let kept = [
        (own.data, "docs/a.md"),
        (own.config, "private/plugins/addon-records/acme.json"),
        (own.cache, "a.md"),
    ];
    with_bases_here(|bases| {
        for (folder, file) in kept {
            let Ok(under) = folder.strip_prefix(&home) else {
                continue;
            };
            let names: Vec<_> = under
                .components()
                .map(|one| one.as_os_str().to_string_lossy())
                .collect();
            let pattern = format!("{{home}}/{}/**", names.join("/"));
            assert!(targets::parse(&pattern).is_some(), "{pattern}");

            let at = folder.join(file);
            assert!(!targets::allows(&[pattern], &at, bases), "{at:?}");
        }
    });
}

// The day a distribution gets a base, its `/mnt/<drive>` reaches this computer's Tisty by a name `own` does not know.
#[test]
fn a_name_in_a_distribution_reaches_nothing_yet() {
    let said = "{wsl}/mnt/c/**";
    assert!(targets::parse(said).is_some());

    with_bases_here(|bases| {
        assert!(targets::starts(&[said.to_owned()], bases).is_empty());
        assert!(targets::unspelled("{wsl}/mnt/c/a.md", bases).is_none());
    });
}
