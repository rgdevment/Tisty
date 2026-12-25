use std::cell::Cell;

use super::*;
use crate::making_links::link;
use crate::plugin_bridge::lacks::testing::{barring, in_tisty, open};
use tisty_platform::{Current, Facts};
use tisty_plugin::targets::Case;

const SKILLS: &str = "{home}/.claude/skills/**";
const HERE: &str = "machine-a";

fn approved() -> Vec<String> {
    vec![SKILLS.to_owned()]
}

fn case() -> Case {
    match Current::NAMES_FOLD_CASE {
        true => Case::Folded,
        false => Case::Kept,
    }
}

fn bases<T>(home: &Path, run: impl FnOnce(&Bases<'_>) -> T) -> T {
    let env = |_: &str| None;
    run(&Bases {
        home: Some(home),
        wsl: &[],
        env: &env,
        own: &in_tisty,
        case: case(),
    })
}

fn put(home: &Path, rest: &str, bytes: &[u8]) -> PathBuf {
    let at = rest
        .split('/')
        .fold(home.to_owned(), |at, name| at.join(name));
    std::fs::create_dir_all(at.parent().unwrap()).unwrap();
    std::fs::write(&at, bytes).unwrap();
    at
}

fn led(bytes: &[u8], doc: &str) -> Led {
    Led {
        print: linked::printed(bytes),
        doc: doc.to_owned(),
    }
}

fn book_of(files: &[(&Path, Led)]) -> Book {
    Book {
        machine: HERE.to_owned(),
        files: files
            .iter()
            .map(|(at, led)| ((*at).to_owned(), led.clone()))
            .collect(),
    }
}

fn asked<'a>(approved: &'a [String], said: Option<&'a str>, doors: &'a Doors) -> Asked<'a> {
    Asked {
        approved,
        said,
        want: &|_, _| None,
        doors,
    }
}

fn told_with(
    home: &Path,
    folder: &Path,
    book: &Book,
    approved: &[String],
    said: Option<&str>,
) -> Result<Vec<Status>, Refused> {
    bases(home, |bases| {
        status(
            folder,
            book,
            &asked(approved, said, &open()),
            bases,
            &|| false,
        )
    })
}

fn told(
    home: &Path,
    folder: &Path,
    book: &Book,
    said: Option<&str>,
) -> Result<Vec<Status>, Refused> {
    told_with(home, folder, book, &approved(), said)
}

fn one_said(home: &Path, folder: &Path, book: &Book, said: &str) -> Status {
    told(home, folder, book, Some(said))
        .unwrap()
        .into_iter()
        .next()
        .unwrap()
}

const A: &str = "{home}/.claude/skills/a.md";

#[test]
fn a_book_round_trips_through_its_json_file() {
    let folder = tempfile::tempdir().unwrap();
    let book = book_of(&[(Path::new("/x/a.md"), led(b"one", "doc-1"))]);
    std::fs::write(folder.path().join(BOOK), serde_json::to_vec(&book).unwrap()).unwrap();

    assert_eq!(Book::open(folder.path(), HERE), book);
}

#[test]
fn a_book_of_another_machine_opens_empty() {
    let folder = tempfile::tempdir().unwrap();
    let book = book_of(&[(Path::new("/x/a.md"), led(b"one", "doc-1"))]);
    std::fs::write(folder.path().join(BOOK), serde_json::to_vec(&book).unwrap()).unwrap();

    let opened = Book::open(folder.path(), "machine-b");

    assert!(opened.files.is_empty());
    assert_eq!(opened.machine, "machine-b");
}

#[test]
fn a_book_opened_with_an_empty_here_opens_empty() {
    let folder = tempfile::tempdir().unwrap();
    let mut book = book_of(&[(Path::new("/x/a.md"), led(b"one", "doc-1"))]);
    book.machine = String::new();
    std::fs::write(folder.path().join(BOOK), serde_json::to_vec(&book).unwrap()).unwrap();

    assert!(Book::open(folder.path(), "").files.is_empty());
}

#[test]
fn a_missing_book_file_opens_empty() {
    let folder = tempfile::tempdir().unwrap();

    let opened = Book::open(folder.path(), HERE);

    assert!(opened.files.is_empty());
    assert_eq!(opened.machine, HERE);
}

#[test]
fn a_broken_book_file_opens_empty() {
    let folder = tempfile::tempdir().unwrap();
    std::fs::write(folder.path().join(BOOK), b"{ not json").unwrap();

    assert!(Book::open(folder.path(), HERE).files.is_empty());
}

#[test]
fn the_folder_of_a_plugin_lies_beside_its_store_and_is_named_by_it() {
    let one = folder(Path::new("/p"), "kanban-board");

    assert_eq!(
        one,
        Path::new("/p").join("addon-linked").join("kanban-board")
    );
}

#[test]
fn a_file_still_as_written_is_synced() {
    let home = tempfile::tempdir().unwrap();
    let folder = tempfile::tempdir().unwrap();
    let at = put(home.path(), ".claude/skills/a.md", b"as written");
    let book = book_of(&[(&at, led(b"as written", "doc-1"))]);

    let told = one_said(home.path(), folder.path(), &book, A);

    assert_eq!(told.state, Said::Synced);
    assert_eq!(told.doc.as_deref(), Some("doc-1"));
    assert_eq!(told.path, A);
}

#[test]
fn a_file_changed_on_disk_is_outside_and_mine() {
    let home = tempfile::tempdir().unwrap();
    let folder = tempfile::tempdir().unwrap();
    let at = put(home.path(), ".claude/skills/a.md", b"edited elsewhere");
    let book = book_of(&[(&at, led(b"as written", "doc-1"))]);

    let told = one_said(home.path(), folder.path(), &book, A);

    assert_eq!(
        told.state,
        Said::Outside {
            mine: true,
            gone: false
        }
    );
}

#[test]
fn a_file_deleted_on_disk_is_outside_and_gone() {
    let home = tempfile::tempdir().unwrap();
    let folder = tempfile::tempdir().unwrap();
    let at = put(home.path(), ".claude/skills/a.md", b"x");
    std::fs::remove_file(&at).unwrap();
    let book = book_of(&[(&at, led(b"as written", "doc-1"))]);

    let told = one_said(home.path(), folder.path(), &book, A);

    assert_eq!(
        told.state,
        Said::Outside {
            mine: false,
            gone: true
        }
    );
}

#[test]
fn a_path_past_the_longest_name_is_invalid_however_long_it_is() {
    let home = tempfile::tempdir().unwrap();
    let folder = tempfile::tempdir().unwrap();
    let book = Book::open(folder.path(), HERE);
    let start = "{home}/.claude/skills/";
    let asking = |chars: usize| {
        let long = format!("{start}{}", "a".repeat(chars - start.len()));
        told(home.path(), folder.path(), &book, Some(&long))
    };

    assert_eq!(asking(240).unwrap()[0].state, Said::Unwritten);
    for chars in [241, 1_000_000] {
        assert_eq!(asking(chars), Err(Refused::Invalid), "{chars}");
    }
}

#[test]
fn a_file_never_written_says_unwritten_with_no_doc_and_no_copies_whether_or_not_it_exists() {
    let home = tempfile::tempdir().unwrap();
    let folder = tempfile::tempdir().unwrap();
    let book = Book::open(folder.path(), HERE);
    let missing = one_said(home.path(), folder.path(), &book, A);
    let at = put(home.path(), ".claude/skills/a.md", b"mine, not Tisty's");
    linked::keep(folder.path(), &at, b"a stray copy", None).unwrap();

    let present = one_said(home.path(), folder.path(), &book, A);

    assert_eq!(missing, present);
    assert_eq!(present.state, Said::Unwritten);
    assert_eq!(present.doc, None);
    assert!(present.copies.is_empty());
}

#[test]
fn a_path_outside_the_approved_patterns_is_unapproved_whether_or_not_it_exists() {
    let home = tempfile::tempdir().unwrap();
    let folder = tempfile::tempdir().unwrap();
    let book = Book::open(folder.path(), HERE);
    let there = "{home}/.claude/agents/b.md";

    assert_eq!(
        told(home.path(), folder.path(), &book, Some(there)),
        Err(Refused::Unapproved)
    );
    put(home.path(), ".claude/agents/b.md", b"b");
    assert_eq!(
        told(home.path(), folder.path(), &book, Some(there)),
        Err(Refused::Unapproved)
    );
}

#[test]
fn a_malformed_path_is_invalid() {
    let home = tempfile::tempdir().unwrap();
    let folder = tempfile::tempdir().unwrap();
    let book = Book::open(folder.path(), HERE);

    for said in [
        "",
        "relative.md",
        "{home}/.claude/skills/*.md",
        "{home}/.claude/skills/**",
        "/etc/passwd",
    ] {
        assert_eq!(
            told(home.path(), folder.path(), &book, Some(said)),
            Err(Refused::Invalid),
            "{said}"
        );
    }
}

#[test]
fn with_no_path_every_file_of_the_book_comes_sorted() {
    let home = tempfile::tempdir().unwrap();
    let folder = tempfile::tempdir().unwrap();
    let b = put(home.path(), ".claude/skills/b/SKILL.md", b"b");
    let a = put(home.path(), ".claude/skills/a.md", b"a");
    let c = put(home.path(), ".claude/skills/c.md", b"c");
    let book = book_of(&[
        (&c, led(b"c", "doc-c")),
        (&b, led(b"b", "doc-b")),
        (&a, led(b"a", "doc-a")),
    ]);

    let all = told(home.path(), folder.path(), &book, None).unwrap();

    let paths: Vec<&str> = all.iter().map(|one| one.path.as_str()).collect();
    assert_eq!(
        paths,
        [
            "{home}/.claude/skills/a.md",
            "{home}/.claude/skills/b/SKILL.md",
            "{home}/.claude/skills/c.md"
        ]
    );
    assert!(all.iter().all(|one| one.state == Said::Synced));
}

#[test]
fn with_no_path_a_file_whose_pattern_is_no_longer_approved_is_left_out() {
    let home = tempfile::tempdir().unwrap();
    let folder = tempfile::tempdir().unwrap();
    let kept = put(home.path(), ".claude/skills/a.md", b"a");
    let dropped = put(home.path(), ".claude/agents/b.md", b"b");
    let book = book_of(&[(&kept, led(b"a", "doc-a")), (&dropped, led(b"b", "doc-b"))]);

    let all = told(home.path(), folder.path(), &book, None).unwrap();

    assert_eq!(all.len(), 1);
    assert_eq!(all[0].path, A);
}

#[test]
fn with_nothing_approved_nothing_is_told() {
    let home = tempfile::tempdir().unwrap();
    let folder = tempfile::tempdir().unwrap();
    let at = put(home.path(), ".claude/skills/a.md", b"a");
    let book = book_of(&[(&at, led(b"a", "doc-a"))]);

    assert_eq!(
        told_with(home.path(), folder.path(), &book, &[], None),
        Ok(Vec::new())
    );
}

#[test]
fn a_file_reached_through_a_linked_folder_says_linked() {
    let home = tempfile::tempdir().unwrap();
    let folder = tempfile::tempdir().unwrap();
    let outside = tempfile::tempdir().unwrap();
    put(outside.path(), "x.md", b"x");
    let door = home.path().join(".claude/skills/door");
    if !link(outside.path(), &door) {
        return;
    }
    let book = book_of(&[(&door.join("x.md"), led(b"x", "doc-x"))]);

    let told = one_said(
        home.path(),
        folder.path(),
        &book,
        "{home}/.claude/skills/door/x.md",
    );

    assert_eq!(told.state, Said::Linked);
    assert_eq!(told.doc.as_deref(), Some("doc-x"));
}

#[test]
fn a_file_over_the_read_cap_is_unreadable_too_big() {
    let home = tempfile::tempdir().unwrap();
    let folder = tempfile::tempdir().unwrap();
    let at = put(home.path(), ".claude/skills/a.md", b"");
    let file = std::fs::OpenOptions::new().write(true).open(&at).unwrap();
    file.set_len(tisty_core::docs::READ_AT_MOST + 1).unwrap();
    drop(file);
    let book = book_of(&[(&at, led(b"as written", "doc-1"))]);

    let told = one_said(home.path(), folder.path(), &book, A);

    assert_eq!(told.state, Said::Unreadable { why: Why::TooBig });
}

#[test]
fn a_file_that_cannot_be_read_is_unreadable() {
    let home = tempfile::tempdir().unwrap();
    let folder = tempfile::tempdir().unwrap();
    let at = home.path().join(".claude/skills/a.md");
    std::fs::create_dir_all(&at).unwrap();
    let book = book_of(&[(&at, led(b"as written", "doc-1"))]);

    let told = one_said(home.path(), folder.path(), &book, A);

    assert_eq!(
        told.state,
        Said::Unreadable {
            why: Why::Unreadable
        }
    );
}

#[test]
fn kept_copies_come_with_their_number_size_and_pin_newest_first() {
    let home = tempfile::tempdir().unwrap();
    let folder = tempfile::tempdir().unwrap();
    let at = put(home.path(), ".claude/skills/a.md", b"now");
    linked::keep(folder.path(), &at, b"first", None).unwrap();
    linked::keep(folder.path(), &at, b"second one", None).unwrap();
    let book = book_of(&[(&at, led(b"now", "doc-1"))]);

    let told = one_said(home.path(), folder.path(), &book, A);

    let seen: Vec<(u64, u64, bool)> = told
        .copies
        .iter()
        .map(|one| (one.copy, one.bytes, one.pinned))
        .collect();
    assert_eq!(seen, [(2, 10, false), (1, 5, true)]);
}

#[test]
fn the_json_never_holds_the_words_of_the_file_its_size_or_any_print() {
    let home = tempfile::tempdir().unwrap();
    let folder = tempfile::tempdir().unwrap();
    let written = b"zanzibar as written";
    let edited = b"zanzibar edited elsewhere";
    let at = put(home.path(), ".claude/skills/a.md", edited);
    linked::keep(folder.path(), &at, written, None).unwrap();
    let book = book_of(&[(&at, led(written, "doc-1"))]);

    let all = told(home.path(), folder.path(), &book, None).unwrap();

    let json = serde_json::to_string(&all).unwrap();
    assert!(json.contains("outside"), "{json}");
    assert!(!json.contains("zanzibar"), "{json}");
    assert!(!json.contains(&linked::printed(written)), "{json}");
    assert!(!json.contains(&linked::printed(edited)), "{json}");
    assert!(!json.to_lowercase().contains("size"), "{json}");
    assert!(!json.contains("print"), "{json}");
}

#[test]
fn a_stop_gives_up_between_files() {
    let home = tempfile::tempdir().unwrap();
    let folder = tempfile::tempdir().unwrap();
    let a = put(home.path(), ".claude/skills/a.md", b"a");
    let b = put(home.path(), ".claude/skills/b.md", b"b");
    let book = book_of(&[(&a, led(b"a", "doc-a")), (&b, led(b"b", "doc-b"))]);
    let times = Cell::new(0);

    let told = bases(home.path(), |bases| {
        status(
            folder.path(),
            &book,
            &asked(&approved(), None, &open()),
            bases,
            &|| {
                times.set(times.get() + 1);
                times.get() > 1
            },
        )
    })
    .unwrap();

    assert_eq!(told.len(), 1);
    assert_eq!(told[0].path, A);
}

#[test]
fn a_stop_from_the_start_tells_nothing() {
    let home = tempfile::tempdir().unwrap();
    let folder = tempfile::tempdir().unwrap();
    let at = put(home.path(), ".claude/skills/a.md", b"a");
    let book = book_of(&[(&at, led(b"a", "doc-a"))]);

    let told = bases(home.path(), |bases| {
        status(
            folder.path(),
            &book,
            &asked(&approved(), None, &open()),
            bases,
            &|| true,
        )
    });

    assert_eq!(told, Ok(Vec::new()));
}

#[test]
fn a_different_case_finds_the_same_entry_only_where_names_fold_case() {
    let home = tempfile::tempdir().unwrap();
    let folder = tempfile::tempdir().unwrap();
    let at = put(home.path(), ".claude/skills/a.md", b"a");
    let book = book_of(&[(&at, led(b"a", "doc-a"))]);

    let told = one_said(
        home.path(),
        folder.path(),
        &book,
        "{home}/.claude/skills/A.MD",
    );

    match Current::NAMES_FOLD_CASE {
        true => {
            assert_eq!(told.state, Said::Synced);
            assert_eq!(told.doc.as_deref(), Some("doc-a"));
        }
        false => {
            assert_eq!(told.state, Said::Unwritten);
            assert_eq!(told.doc, None);
        }
    }
}

#[test]
fn a_call_in_another_case_still_finds_the_copies_kept() {
    if !Current::NAMES_FOLD_CASE {
        return;
    }
    let home = tempfile::tempdir().unwrap();
    let folder = tempfile::tempdir().unwrap();
    let at = put(home.path(), ".claude/skills/a.md", b"now");
    linked::keep(folder.path(), &at, b"first", None).unwrap();
    let book = book_of(&[(&at, led(b"now", "doc-a"))]);

    let told = one_said(
        home.path(),
        folder.path(),
        &book,
        "{home}/.claude/skills/A.MD",
    );

    assert_eq!(told.state, Said::Synced);
    assert_eq!(told.copies.len(), 1);
}

#[test]
fn a_home_spelled_in_another_case_since_is_not_a_link() {
    if !Current::NAMES_FOLD_CASE {
        return;
    }
    let place = tempfile::tempdir().unwrap();
    let folder = tempfile::tempdir().unwrap();
    let at = put(&place.path().join("Home"), ".claude/skills/a.md", b"a");
    let book = book_of(&[(&at, led(b"a", "doc-a"))]);

    let all = told(&place.path().join("home"), folder.path(), &book, None).unwrap();

    assert_eq!(all.len(), 1);
    assert_eq!(all[0].state, Said::Synced);
}

#[test]
fn a_plugin_disowned_loses_its_book_and_leaves_the_copies() {
    let private = tempfile::tempdir().unwrap();
    let home = tempfile::tempdir().unwrap();
    let mine = folder(private.path(), "disowned");
    let other = folder(private.path(), "other");
    let at = put(home.path(), ".claude/skills/a.md", b"now");
    linked::keep(&mine, &at, b"before", None).unwrap();
    for one in [&mine, &other] {
        book_of(&[(&at, led(b"now", "doc-1"))]).save(one).unwrap();
    }

    disown(private.path(), "disowned");

    assert!(!mine.join(BOOK).exists());
    assert!(Book::open(&mine, HERE).doc(&at).is_none());
    assert_eq!(linked::kept(&mine, &at).len(), 1);
    assert!(Book::open(&other, HERE).doc(&at).is_some());
}

#[test]
fn disowning_a_plugin_that_wrote_nothing_is_harmless() {
    let private = tempfile::tempdir().unwrap();

    disown(private.path(), "never-wrote");

    assert!(!private.path().exists() || !private.path().join("addon-linked").exists());
}

#[test]
fn a_kept_copy_says_when_it_was_saved_or_null_when_that_is_unknown() {
    for (when, told) in [
        (
            Some("2026-12-21T10:00:00Z"),
            serde_json::json!("2026-12-21T10:00:00Z"),
        ),
        (None, serde_json::Value::Null),
    ] {
        let copy = Backup {
            copy: 1,
            bytes: 3,
            pinned: false,
            saved_at: when.map(str::to_owned),
        };

        assert_eq!(
            serde_json::to_value(copy).unwrap(),
            serde_json::json!({"copy": 1, "bytes": 3, "pinned": false, "savedAt": told})
        );
    }
}

#[test]
fn a_file_in_a_folder_the_system_bars_says_so_and_never_that_it_is_gone() {
    let home = tempfile::tempdir().unwrap();
    let folder = tempfile::tempdir().unwrap();
    let at = put(home.path(), "Documents/notes/a.md", b"a");
    let book = book_of(&[(&at, led(b"a", "doc-a"))]);
    let notes = ["{home}/Documents/notes/**".to_owned()];

    let told = bases(home.path(), |bases| {
        let doors = barring(folder.path());
        status(
            folder.path(),
            &book,
            &asked(&notes, None, &doors),
            bases,
            &|| false,
        )
    })
    .unwrap();

    assert_eq!(told[0].state, Said::Unreadable { why: Why::Barred });
}

#[test]
fn where_a_file_of_tisty_stands_is_not_told_though_a_pattern_reaches_it() {
    let home = tempfile::tempdir().unwrap();
    let folder = tempfile::tempdir().unwrap();
    let approved = vec!["{home}/.tisty/data/**".to_owned()];
    let at = put(home.path(), ".tisty/data/docs/a.md", b"mine");
    let book = book_of(&[(&at, led(b"mine", "doc-1"))]);
    let told = |said| told_with(home.path(), folder.path(), &book, &approved, said);

    assert_eq!(
        told(Some("{home}/.tisty/data/docs/a.md")),
        Err(Refused::Unapproved)
    );
    assert_eq!(told(None), Ok(Vec::new()));
}
