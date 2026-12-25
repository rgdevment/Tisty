use super::*;
use crate::samples::{ISSUED, SAMPLES, UNTIL, entry, index, list, release, sample};

fn directory(issued: u64, entries: Vec<Entry>) -> Directory {
    Directory {
        issued,
        entries,
        withdrawn: Vec::new(),
        abouts: None,
    }
}

fn gone(id: &str, versions: &[&str]) -> Withdrawn {
    Withdrawn {
        id: id.to_owned(),
        versions: versions.iter().map(|one| (*one).to_owned()).collect(),
        reason: Reason::Security,
        why: "It sent the titles of tasks away.".to_owned(),
        on: "2026-12-21".to_owned(),
    }
}

fn opened_without(entries: Vec<Entry>, withdrawn: Vec<Withdrawn>) -> Result<Directory, Fault> {
    offered(Directory {
        withdrawn,
        ..directory(5, entries)
    })
}

fn opened_body(body: &str) -> Result<Directory, Fault> {
    offered(serde_json::from_str(body).unwrap())
}

fn opened_with(entries: Vec<Entry>) -> Result<Directory, Fault> {
    offered(directory(5, entries))
}

fn refused_entry(changed: impl FnOnce(&mut Entry)) -> Fault {
    let mut one = entry("kanban-board");
    changed(&mut one);
    opened_with(vec![one]).unwrap_err()
}

fn refused_release(changed: impl FnOnce(&mut Release)) -> Fault {
    refused_entry(|one| changed(&mut one.versions[0]))
}

fn with_versions(all: impl IntoIterator<Item = Release>) -> Entry {
    Entry {
        versions: all.into_iter().collect(),
        ..entry("kanban-board")
    }
}

fn at(version: &str, system: Platform) -> crate::runs::Here {
    crate::runs::Here {
        version: Version::parse(version).unwrap(),
        system: Some(system),
    }
}

fn windows() -> crate::runs::Here {
    at("1.61.0", Platform::Windows)
}

type Changed = fn(&mut Release);
type Offered = (String, Option<(String, Back)>);

fn offers(directory: &Directory, here: &crate::runs::Here) -> Result<Offered, Refusal> {
    match directory.offer(&directory.entries[0], here).unwrap() {
        Offer::Release { release, newer } => Ok((
            release.version.clone(),
            newer.map(|one| (one.version, one.why)),
        )),
        Offer::None { why, .. } => Err(why),
    }
}

fn offer_of(all: Vec<Release>, here: &crate::runs::Here) -> Result<Offered, Refusal> {
    offers(&opened_with(vec![with_versions(all)]).unwrap(), here)
}

fn needing(version: &str, changed: impl FnOnce(&mut Release)) -> Release {
    let mut one = release(version);
    changed(&mut one);
    one
}

#[test]
fn the_newest_version_that_opens_is_offered_whatever_the_order_they_come_in() {
    let all = ["1.9.0", "1.10.0", "1.2.0"].map(release).to_vec();

    assert_eq!(offer_of(all, &windows()), Ok(("1.10.0".to_owned(), None)));
}

#[test]
fn an_older_version_is_offered_when_the_newest_needs_what_this_computer_lacks_and_says_what() {
    let lacking: [(Changed, Refusal); 7] = [
        (
            |one| one.tisty = ">=1.62.0".to_owned(),
            Refusal::OtherTisty("1.62.0".to_owned()),
        ),
        (
            |one| one.api = "2.0.0".to_owned(),
            Refusal::ApiAhead(Version::new(2, 0, 0)),
        ),
        (
            |one| one.platforms = vec!["macos".to_owned()],
            Refusal::OtherSystem("macOS".to_owned()),
        ),
        (
            |one| one.platforms = vec!["android".to_owned()],
            Refusal::OtherSystem("android".to_owned()),
        ),
        (
            |one| one.platforms = ["windows", "android"].map(str::to_owned).to_vec(),
            Refusal::BadField("platforms"),
        ),
        (
            |one| one.permissions = asking("made.up"),
            Refusal::UnknownPermission("made.up".to_owned()),
        ),
        (
            |one| {
                one.permissions = vec![Shown {
                    id: "editor.inside".to_owned(),
                    required: true,
                }]
            },
            Refusal::NotYet("editor.inside".to_owned()),
        ),
    ];
    for (changed, why) in lacking {
        let all = vec![needing("2.0.0", changed), release("1.0.0")];

        assert_eq!(
            offer_of(all, &windows()),
            Ok((
                "1.0.0".to_owned(),
                Some(("2.0.0".to_owned(), Back::Refused(why.clone())))
            ))
        );
        assert_eq!(
            offer_of(vec![needing("2.0.0", changed)], &windows()),
            Err(why)
        );
    }
}

#[test]
fn a_version_that_says_what_it_needs_in_a_way_of_a_later_tisty_is_only_not_offered() {
    let later: [fn(&mut Release); 3] = [
        |one| one.tisty = ">=1.62.0, <3".to_owned(),
        |one| one.tisty = "whatever comes".to_owned(),
        |one| one.api = "two".to_owned(),
    ];
    for changed in later {
        let (version, newer) = offer_of(
            vec![needing("2.0.0", changed), release("1.0.0")],
            &windows(),
        )
        .unwrap();

        assert_eq!(version, "1.0.0");
        assert_eq!(newer.unwrap().0, "2.0.0");
    }
}

#[test]
fn a_permission_tisty_does_not_serve_yet_keeps_a_version_back_even_as_optional() {
    let optional = |one: &mut Release| {
        one.permissions = vec![Shown {
            id: "editor.inside".to_owned(),
            required: false,
        }]
    };

    let all = vec![needing("2.0.0", optional), release("1.0.0")];
    let (version, newer) = offer_of(all, &windows()).unwrap();
    assert_eq!(version, "1.0.0");
    assert!(newer.is_some());
}

#[test]
fn a_trial_version_is_offered_only_where_no_finished_one_opens() {
    let elsewhere = |one: &mut Release| one.platforms = vec!["macos".to_owned()];
    let offered = |all| offer_of(all, &windows());

    assert_eq!(
        offered(vec![release("1.1.0-beta.1"), release("1.0.0")]),
        Ok(("1.0.0".to_owned(), None))
    );
    assert_eq!(
        offered(vec![release("1.1.0-beta.1"), needing("1.0.0", elsewhere)]),
        Ok(("1.1.0-beta.1".to_owned(), None))
    );
    assert_eq!(
        offered(vec![release("1.1.0-beta.1"), needing("1.1.0", elsewhere)]),
        Ok((
            "1.1.0-beta.1".to_owned(),
            Some((
                "1.1.0".to_owned(),
                Back::Refused(Refusal::OtherSystem("macOS".to_owned()))
            ))
        ))
    );
}

#[test]
fn a_withdrawal_holds_for_its_version_however_it_was_built() {
    let opened = opened_without(
        vec![with_versions(["1.0.0", "2.0.0+5"].map(release))],
        vec![gone("kanban-board", &["2.0.0"])],
    )
    .unwrap();

    assert_eq!(offers(&opened, &windows()).unwrap().0, "1.0.0");
    assert!(opened.pauses("kanban-board", "2.0.0+7").is_some());
    assert!(opened.pauses("kanban-board", "2.0.1").is_none());
}

#[test]
fn a_mac_is_offered_the_last_version_that_ran_on_one() {
    let only_windows = |one: &mut Release| one.platforms = vec!["windows".to_owned()];
    let all = || vec![needing("2.0.0", only_windows), release("1.0.0")];

    let (on_a_mac, _) = offer_of(all(), &at("1.61.0", Platform::Macos)).unwrap();
    let (on_windows, _) = offer_of(all(), &windows()).unwrap();

    assert_eq!((on_a_mac.as_str(), on_windows.as_str()), ("1.0.0", "2.0.0"));
}

#[test]
fn a_withdrawn_version_is_never_offered_and_the_one_before_it_is() {
    let all = || vec![with_versions(["1.0.0", "2.0.0"].map(release))];
    let said = |withdrawn| offers(&opened_without(all(), withdrawn).unwrap(), &windows());
    let behind = |version: &str| {
        Ok((
            "1.0.0".to_owned(),
            Some((version.to_owned(), Back::Withdrawn)),
        ))
    };

    assert_eq!(
        said(vec![gone("kanban-board", &["2.0.0"])]),
        behind("2.0.0")
    );
    assert_eq!(
        said(vec![gone("kanban-board", &["2.0.0", "3.0.0"])]),
        behind("3.0.0")
    );
    assert_eq!(
        said(vec![gone("kanban-board", &["1.0.0"])]),
        Ok(("2.0.0".to_owned(), None))
    );
    assert_eq!(
        said(vec![gone("daily-notes", &["2.0.0"])]),
        Ok(("2.0.0".to_owned(), None))
    );
}

#[test]
fn one_with_every_version_withdrawn_is_left_out() {
    for versions in [&["1.0.0", "2.0.0"][..], &["*"]] {
        let all = vec![with_versions(["1.0.0", "2.0.0"].map(release))];

        let opened = opened_without(all, vec![gone("kanban-board", versions)]).unwrap();

        assert_eq!(opened.entries, Vec::new());
    }
}

#[test]
fn an_entry_brings_from_one_to_ten_versions_and_none_twice() {
    let many = |most: u64| with_versions((0..most).map(|n| release(&format!("1.{n}.0"))));
    let refused = |one| matches!(opened_with(vec![one]), Err(Fault::BadEntry(_)));

    assert!(opened_with(vec![many(10)]).is_ok());
    assert!(refused(many(11)));
    assert!(refused(many(0)));
    assert!(refused(with_versions(["1.0.0", "1.0.0"].map(release))));
    assert!(refused(with_versions(["1.0.0+a", "1.0.0+b"].map(release))));
}

#[test]
fn a_version_with_no_place_to_run_or_with_words_too_long_to_show_is_refused() {
    let broken: [fn(&mut Release); 6] = [
        |one| one.platforms = Vec::new(),
        |one| one.platforms = vec!["windows".to_owned(); MOST_PLATFORMS + 1],
        |one| one.platforms = vec!["a".repeat(LONGEST_NEED + 1)],
        |one| one.tisty = String::new(),
        |one| one.api = "1".repeat(LONGEST_NEED + 1),
        |one| one.print = "B".repeat(64),
    ];
    for changed in broken {
        assert!(matches!(refused_release(changed), Fault::BadEntry(_)));
    }
}

#[test]
fn an_empty_directory_opens() {
    assert_eq!(opened_with(Vec::new()).unwrap().entries, Vec::new());
}

#[test]
fn an_entry_under_a_reserved_id_or_a_name_of_tistys_is_left_out_and_a_language_stays() {
    let named = |id: &str, name: &str| Entry {
        name: name.to_owned(),
        ..entry(id)
    };
    let all = vec![
        named("python", "Snakes"),
        named("tisty-notes", "Notes"),
        named("notes-daily", "Diary"),
        named("kanban-board", "Board"),
    ];

    let left = opened_with(all).unwrap().entries;

    let ids: Vec<&str> = left.iter().map(|one| one.id.as_str()).collect();
    assert_eq!(ids, ["python", "kanban-board"]);
}

#[test]
fn the_five_that_come_with_tisty_are_let_in_whatever_their_name_and_no_other_of_its_ids_is() {
    let ours = crate::bundled::OFFICIALS.map(entry);
    let kept = crate::RESERVED_IDS.iter().copied();
    let others: Vec<Entry> = kept
        .filter(|id| !crate::bundled::OFFICIALS.contains(id))
        .chain(["tisty-notes", "tisty-agents"])
        .map(entry)
        .collect();
    assert!(!others.is_empty());

    let left = opened_with([ours.to_vec(), others].concat())
        .unwrap()
        .entries;

    let ids: Vec<&str> = left.iter().map(|one| one.id.as_str()).collect();
    assert_eq!(ids, crate::bundled::OFFICIALS);
    let named = opened_with(vec![Entry {
        name: "Diary".to_owned(),
        ..entry("diary")
    }]);
    assert_eq!(named.unwrap().entries.len(), 1);
}

#[test]
fn an_entry_with_a_bad_id_is_refused() {
    assert_eq!(
        refused_entry(|one| one.id = "Kanban Board".to_owned()),
        Fault::BadEntry("Kanban Board".to_owned())
    );
}

#[test]
fn an_entry_with_a_bad_version_is_refused() {
    assert!(matches!(
        refused_release(|one| one.version = "one".to_owned()),
        Fault::BadEntry(_)
    ));
}

#[test]
fn an_entry_with_a_blank_name_is_refused() {
    assert!(matches!(
        refused_entry(|one| one.name = "  ".to_owned()),
        Fault::BadEntry(_)
    ));
}

#[test]
fn an_entry_whose_zip_is_not_https_is_refused() {
    assert!(matches!(
        refused_release(|one| one.zip = "http://example.com/a.zip".to_owned()),
        Fault::BadEntry(_)
    ));
}

#[test]
fn an_entry_whose_zip_names_a_port_is_refused() {
    assert!(matches!(
        refused_release(|one| one.zip = "https://example.com:8443/a.zip".to_owned()),
        Fault::BadEntry(_)
    ));
}

#[test]
fn an_entry_whose_zip_carries_a_login_is_refused() {
    assert!(matches!(
        refused_release(|one| one.zip = "https://me:secret@example.com/a.zip".to_owned()),
        Fault::BadEntry(_)
    ));
}

#[test]
fn an_entry_with_an_uppercase_sha256_is_refused() {
    assert!(matches!(
        refused_release(|one| one.sha256 = "A".repeat(64)),
        Fault::BadEntry(_)
    ));
}

#[test]
fn an_entry_with_a_short_sha256_is_refused() {
    assert!(matches!(
        refused_release(|one| one.sha256 = "a".repeat(63)),
        Fault::BadEntry(_)
    ));
}

#[test]
fn an_entry_with_nine_keywords_is_refused() {
    assert!(matches!(
        refused_entry(|one| one.keywords = (0..9).map(|n| format!("word{n}")).collect()),
        Fault::BadEntry(_)
    ));
}

#[test]
fn an_entry_with_eight_keywords_is_fine() {
    let mut one = entry("kanban-board");
    one.keywords = (0..8).map(|n| format!("word{n}")).collect();

    assert!(opened_with(vec![one]).is_ok());
}

#[test]
fn an_entry_with_a_keyword_repeated_in_another_case_is_refused() {
    assert!(matches!(
        refused_entry(|one| one.keywords = vec!["Board".to_owned(), "board".to_owned()]),
        Fault::BadEntry(_)
    ));
}

fn words(name: Option<&str>, description: Option<&str>, keywords: &[&str]) -> Words {
    Words {
        name: name.map(str::to_owned),
        description: description.map(str::to_owned),
        keywords: keywords.iter().map(|one| (*one).to_owned()).collect(),
    }
}

fn in_spanish(said: Words) -> Entry {
    Entry {
        locales: BTreeMap::from([("es".to_owned(), said)]),
        ..entry("kanban-board")
    }
}

#[test]
fn an_entry_is_told_in_the_language_asked_for_and_what_it_lacks_as_first_written() {
    let one = in_spanish(words(Some("Tablero"), None, &["columnas"]));

    let spanish = one.told("es");
    assert_eq!(spanish.name, "Tablero");
    assert_eq!(spanish.description, Some("A board for tasks"));
    assert_eq!(spanish.keywords, ["columnas"]);
    assert_eq!(one.told("fr").name, "Kanban");
    assert_eq!(one.also(), ["A board for tasks", "Kanban", "board"]);
}

#[test]
fn english_stands_in_for_a_language_it_lacks_before_what_was_first_written() {
    let mut one = entry("kanban-board");
    one.name = "Tablón".to_owned();
    one.locales
        .insert("en".to_owned(), words(Some("Board"), None, &[]));

    assert_eq!(one.told("fr").name, "Board");
    assert!(one.also().contains(&"Tablón") && one.also().contains(&"Board"));
}

#[test]
fn what_a_translation_says_is_held_to_the_same_rules() {
    let long = "x".repeat(LONGEST_DESCRIPTION + 1);
    for bad in [
        words(Some("gnp\u{202e}.exe"), None, &[]),
        words(None, Some(&long), &[]),
        words(None, None, &["Board", "board"]),
    ] {
        assert!(matches!(
            opened_with(vec![in_spanish(bad)]).unwrap_err(),
            Fault::BadEntry(_)
        ));
    }
}

#[test]
fn one_that_passes_for_tistys_in_any_language_is_never_offered() {
    let posing = in_spanish(words(Some("Tisty"), None, &[]));

    assert!(opened_with(vec![posing]).unwrap().entries.is_empty());
}

#[test]
fn a_category_or_a_language_of_a_later_tisty_is_passed_over() {
    let mut one = entry("kanban-board");
    one.categories = ["weather", "planning", "planning", "writing", "visuals"]
        .map(str::to_owned)
        .to_vec();
    one.locales
        .insert("tlh".to_owned(), words(Some(""), None, &[]));

    let read = opened_with(vec![one]).unwrap();

    assert_eq!(read.entries[0].categories, ["planning", "writing"]);
    assert!(read.entries[0].locales.is_empty());
}

#[test]
fn an_entry_says_its_author_and_the_day_of_each_version() {
    assert!(matches!(
        refused_entry(|one| one.author = " ".to_owned()),
        Fault::BadEntry(_)
    ));
    assert!(matches!(
        refused_release(|one| one.on = "yesterday".to_owned()),
        Fault::BadEntry(_)
    ));
}

#[test]
fn long_texts_named_badly_are_left_out_and_the_index_still_opens() {
    let named = |url: &str| abouts::Named {
        url: url.to_owned(),
        sha256: "a".repeat(64),
        size: 10,
    };
    let opened = |url: &str| {
        offered(Directory {
            abouts: Some(named(url)),
            ..directory(5, vec![entry("kanban-board")])
        })
        .unwrap()
    };

    let fine = "https://example.com/abouts.json";
    assert_eq!(opened(fine).abouts, Some(named(fine)));
    let bad = opened("http://example.com/abouts.json");
    assert_eq!(bad.abouts, None);
    assert_eq!(bad.entries.len(), 1);
}

fn asking(id: &str) -> Vec<Shown> {
    vec![Shown {
        id: id.to_owned(),
        required: false,
    }]
}

#[test]
fn an_entry_whose_permission_is_no_plain_text_is_refused() {
    for id in ["", "made\nup", &"a".repeat(61)] {
        assert!(matches!(
            refused_release(|one| one.permissions = asking(id)),
            Fault::BadEntry(_)
        ));
    }
}

#[test]
fn what_was_withdrawn_says_why_for_the_versions_it_reaches() {
    let opened = opened_without(
        vec![entry("kanban-board")],
        vec![
            gone("kanban-board", &["0.9.0", "0.9.1"]),
            gone("daily-notes", &["*"]),
        ],
    )
    .unwrap();

    let why = |id, version| opened.pauses(id, version).map(|one| one.reason);
    assert_eq!(why("kanban-board", "0.9.1"), Some(Reason::Security));
    assert_eq!(why("kanban-board", "1.0.0"), None);
    assert_eq!(why("daily-notes", "7.0.0"), Some(Reason::Security));
    assert_eq!(why("other-one", "1.0.0"), None);
    assert_eq!(opened.entries, vec![entry("kanban-board")]);
}

#[test]
fn a_version_both_offered_and_withdrawn_is_not_offered() {
    let opened = opened_without(
        vec![entry("kanban-board"), entry("daily-notes")],
        vec![gone("kanban-board", &["1.0.0"])],
    )
    .unwrap();

    assert_eq!(opened.entries, vec![entry("daily-notes")]);
}

#[test]
fn an_index_with_nothing_withdrawn_has_to_say_so() {
    let body = serde_json::to_string(&directory(5, Vec::new())).unwrap();

    assert_eq!(body, r#"{"issued":5,"entries":[],"withdrawn":[]}"#);
    assert_eq!(opened_body(&body).unwrap(), directory(5, Vec::new()));
    for said in [
        r#"{"issued":5,"entries":[]}"#,
        r#"{"issued":5,"entries":[],"withdraw":[]}"#,
    ] {
        assert!(serde_json::from_str::<Directory>(said).is_err(), "{said}");
    }
}

#[test]
fn a_reason_of_a_later_index_is_read_and_never_loses_the_withdrawal() {
    let body = r#"{"issued":5,"entries":[],"withdrawn":[{"id":"kanban-board","versions":["*"],"reason":"court","why":"A judge said so.","on":"2027-01-02"}]}"#;

    let opened = opened_body(body).unwrap();

    assert_eq!(opened.withdrawn[0].reason, Reason::Other);
}

#[test]
fn only_security_and_broken_terms_pause_and_no_other_reason_hides_them() {
    let of = |reason| Withdrawn {
        reason,
        ..gone("kanban-board", &["*"])
    };
    let paused_by = |withdrawn| {
        let opened = opened_without(Vec::new(), withdrawn).unwrap();
        opened.pauses("kanban-board", "1.0.0").map(|one| one.reason)
    };

    for reason in [Reason::Reports, Reason::Author, Reason::Other] {
        assert_eq!(paused_by(vec![of(reason)]), None, "{reason:?}");
    }
    for reason in [Reason::Security, Reason::Terms] {
        assert_eq!(
            paused_by(vec![of(Reason::Author), of(reason)]),
            Some(reason)
        );
    }
}

#[test]
fn a_withdrawal_that_is_badly_written_is_refused() {
    let broken: [fn(&mut Withdrawn); 8] = [
        |one| one.id = "Kanban Board".to_owned(),
        |one| one.versions = Vec::new(),
        |one| one.versions = vec!["1.x".to_owned()],
        |one| one.why = " ".to_owned(),
        |one| one.why = "a".repeat(301),
        |one| one.on = "21-12-2026".to_owned(),
        |one| one.on = "2026-12-2".to_owned(),
        |one| one.on = "2026-12-211".to_owned(),
    ];
    for (at, broke) in broken.iter().enumerate() {
        let mut one = gone("kanban-board", &["*"]);
        broke(&mut one);
        assert!(
            matches!(
                opened_without(Vec::new(), vec![one]),
                Err(Fault::BadEntry(_))
            ),
            "{at}"
        );
    }
}

#[test]
fn more_withdrawals_than_the_most_are_refused() {
    let many = |most| vec![gone("kanban-board", &["*"]); most];

    assert!(opened_without(Vec::new(), many(MOST_WITHDRAWN)).is_ok());
    assert_eq!(
        opened_without(Vec::new(), many(MOST_WITHDRAWN + 1)),
        Err(Fault::BadEntry("withdrawn".to_owned()))
    );
}

#[test]
fn an_entry_of_size_zero_is_refused() {
    assert!(matches!(
        refused_release(|one| one.size = 0),
        Fault::BadEntry(_)
    ));
}

#[test]
fn an_entry_bigger_than_the_packed_limit_is_refused() {
    assert!(matches!(
        refused_release(|one| one.size = LIMITS.packed_bytes + 1),
        Fault::BadEntry(_)
    ));
}

#[test]
fn an_entry_of_exactly_the_packed_limit_opens() {
    let one = needing("1.0.0", |one| one.size = LIMITS.packed_bytes);

    assert!(opened_with(vec![with_versions([one])]).is_ok());
}

#[test]
fn two_entries_with_one_id_are_refused() {
    let result = opened_with(vec![entry("kanban-board"), entry("kanban-board")]);

    assert_eq!(result, Err(Fault::BadEntry("kanban-board".to_owned())));
}

#[test]
fn delivered_holds_only_for_the_exact_size_and_hash() {
    let bytes = b"the package";
    let mut one = release("1.0.0");
    one.size = bytes.len() as u64;
    one.sha256 = crate::package::sha256(bytes);

    assert!(delivered(&one, bytes));
    assert!(!delivered(&one, b"the packagE"));
    assert!(!delivered(&one, b"the package "));
    one.size += 1;
    assert!(!delivered(&one, bytes));
}

#[test]
fn a_zip_address_must_be_a_plain_https_one() {
    assert!(served_from("https://example.com/a.zip"));
    assert!(!served_from("ftp://example.com/a.zip"));
    assert!(!served_from("nonsense"));
    assert!(!served_from(&format!(
        "https://example.com/{}",
        "a".repeat(2_000)
    )));
}

struct Here {
    keys: Option<Keys>,
    floor: Option<Floor>,
    clock: u64,
}

impl Here {
    fn with(keys: &str) -> Self {
        Self {
            keys: Some(list(keys)),
            floor: None,
            clock: ISSUED,
        }
    }

    fn after(mut self, issued: u64, by: &Key) -> Self {
        self.floor = Some(Floor {
            issued,
            by: by.print().unwrap(),
        });
        self
    }

    fn read(&self, bytes: &[u8]) -> Read {
        read(
            bytes,
            &Held {
                roots: Some(&SAMPLES.roots),
                keys: self.keys.as_ref(),
                floor: self.floor.as_ref(),
                clock: self.clock,
            },
        )
    }

    fn fault(&self, bytes: &[u8]) -> Fault {
        self.read(bytes).directory.unwrap_err()
    }
}

fn issued(read: Read) -> u64 {
    read.directory.unwrap().0.issued
}

#[test]
fn an_index_and_the_list_in_it_open_with_the_root_alone() {
    let fresh = Here {
        keys: None,
        ..Here::with("list")
    };

    let read = fresh.read(&index("list", "index"));

    assert_eq!(read.keys.unwrap().0, list("list"));
    let (directory, floor) = read.directory.unwrap();
    assert_eq!(directory, crate::samples::directory(ISSUED));
    assert_eq!(
        floor,
        Floor {
            issued: ISSUED,
            by: SAMPLES.community.print().unwrap()
        }
    );
}

#[test]
fn with_no_root_compiled_in_nothing_opens() {
    let held = Held {
        roots: None,
        keys: None,
        floor: None,
        clock: ISSUED,
    };

    let read = read(&index("list", "index"), &held);

    assert_eq!(read.keys, None);
    assert_eq!(read.directory, Err(Fault::NoKey));
}

#[test]
fn what_is_no_index_is_unreadable() {
    let here = Here::with("list");
    let long = vec![b' '; MOST_BYTES + 1];
    for bytes in [&b""[..], b"not json", b"{}", &long] {
        assert_eq!(here.fault(bytes), Fault::Unreadable);
    }
}

#[test]
fn a_changed_index_or_one_of_another_key_is_broken() {
    let here = Here::with("list");
    let mut changed: Index = serde_json::from_slice(&index("list", "index")).unwrap();
    changed.directory.body = changed.directory.body.replace("Kanban", "Kanbaz");

    assert_eq!(
        here.fault(&serde_json::to_vec(&changed).unwrap()),
        Fault::Broken
    );
    assert_eq!(here.fault(&index("list", "index-again")), Fault::Broken);
    assert_eq!(here.fault(&index("list", "listed")), Fault::Broken);
}

#[test]
fn an_index_an_ed25519_key_signed_is_refused_even_if_a_list_named_that_key() {
    let fault = |here: &Here| here.fault(&index("list", "index-ed25519"));
    let mut posing = Here::with("list");
    assert_eq!(fault(&posing), Fault::Broken);

    posing.keys.as_mut().unwrap().community = Some(SAMPLES.ed25519.clone());
    assert_eq!(fault(&posing), Fault::Broken);
}

#[test]
fn an_index_older_than_the_one_seen_is_refused_and_one_as_new_is_fine() {
    let seen = |at| Here::with("list").after(at, &SAMPLES.community);

    assert_eq!(
        seen(ISSUED + 1).fault(&index("list", "index")),
        Fault::Older {
            issued: ISSUED,
            seen: ISSUED + 1
        }
    );
    assert_eq!(issued(seen(ISSUED).read(&index("list", "index"))), ISSUED);
    assert_eq!(
        issued(seen(ISSUED).read(&index("list", "index-later"))),
        ISSUED + 100
    );
}

#[test]
fn an_index_dated_far_ahead_is_refused_before_it_leaves_a_mark() {
    let far = index("list", "index-of-2100");
    let near = Here {
        clock: ISSUED + 100 - AHEAD_AT_MOST,
        ..Here::with("list")
    };
    let not_yet = Here {
        clock: ISSUED + 99 - AHEAD_AT_MOST,
        ..Here::with("list")
    };

    assert_eq!(Here::with("list").fault(&far), Fault::Ahead);
    assert_eq!(
        issued(near.read(&index("list", "index-later"))),
        ISSUED + 100
    );
    assert_eq!(not_yet.fault(&index("list", "index-later")), Fault::Ahead);
}

#[test]
fn once_a_key_is_revoked_what_it_dated_holds_nothing_back() {
    let marked = Here::with("list").after(UNTIL + 1, &SAMPLES.community);

    assert_eq!(marked.fault(&index("list", "index-later")), Fault::Expired);
    let read = marked.read(&index("rotated", "index-again"));

    assert_eq!(read.keys.as_ref().unwrap().0, list("rotated"));
    assert_eq!(issued(read), ISSUED + 50);
}

#[test]
fn the_list_is_taken_even_from_an_index_that_does_not_hold() {
    let here = Here::with("list");

    let read = here.read(&index("rotated", "index-later"));

    assert_eq!(read.directory, Err(Fault::Broken));
    assert_eq!(
        read.keys.unwrap(),
        (list("rotated"), sample("rotated").clone())
    );
}

#[test]
fn an_older_list_in_an_index_never_brings_a_revoked_key_back() {
    let here = Here::with("rotated");

    let read = here.read(&index("list", "index-later"));

    assert_eq!(read.keys, None);
    assert_eq!(read.directory, Err(Fault::Broken));
    assert_eq!(
        issued(here.read(&index("list", "index-again"))),
        ISSUED + 50
    );
}

#[test]
fn a_key_past_its_time_signs_no_index_and_a_clock_put_back_does_not_help_it() {
    let late = Here {
        clock: UNTIL + 1,
        ..Here::with("list")
    };
    let back = Here::with("list").after(UNTIL + 1, &SAMPLES.community);

    assert_eq!(late.fault(&index("list", "index")), Fault::Expired);
    assert_eq!(back.fault(&index("list", "index")), Fault::Expired);
}

#[test]
fn a_seal_is_beside_its_package() {
    assert_eq!(
        seal_of("https://example.com/a.zip"),
        "https://example.com/a.zip.seal.json"
    );
}

#[test]
fn a_field_of_a_later_index_is_passed_over_wherever_it_comes() {
    let plain = Directory {
        withdrawn: vec![gone("daily-notes", &["*"])],
        ..directory(5, vec![entry("kanban-board")])
    };
    for place in [
        "",
        "/entries/0",
        "/entries/0/versions/0",
        "/entries/0/versions/0/permissions/0",
        "/withdrawn/0",
    ] {
        let mut said = serde_json::to_value(&plain).unwrap();
        said.pointer_mut(place).unwrap()["later"] = serde_json::json!({ "a": [1] });

        assert_eq!(opened_body(&said.to_string()).unwrap(), plain, "{place}");
    }
}

#[test]
fn a_version_that_leaves_out_what_it_needs_or_asks_is_no_index() {
    let whole = serde_json::to_value(directory(5, vec![entry("kanban-board")])).unwrap();
    let fields = whole["entries"][0]["versions"][0].as_object().unwrap();
    assert_eq!(fields.len(), 10);
    for field in fields.keys() {
        let mut said = whole.clone();
        let version = said.pointer_mut("/entries/0/versions/0").unwrap();
        version.as_object_mut().unwrap().remove(field);

        assert!(
            serde_json::from_value::<Directory>(said).is_err(),
            "{field}"
        );
    }
}

#[test]
fn what_carries_the_signature_takes_no_other_field() {
    let mut said: serde_json::Value = serde_json::from_slice(&index("list", "index")).unwrap();
    said["later"] = 1.into();

    assert_eq!(
        Here::with("list").fault(said.to_string().as_bytes()),
        Fault::Unreadable
    );
}

fn from_the_index(
    version: &str,
    declared: &[(&str, bool, crate::manifest::Reach)],
) -> crate::record::Installed {
    let declared: Vec<_> = declared
        .iter()
        .map(|(id, required, reach)| crate::record::Grant {
            id: (*id).to_owned(),
            required: *required,
            reach: reach.clone(),
            within: None,
        })
        .collect();
    crate::record::Installed {
        id: "kanban-board".to_owned(),
        name: "Kanban".to_owned(),
        version: version.to_owned(),
        api: "1.0.0".to_owned(),
        print: String::new(),
        provenance: crate::trust::Provenance::Listed,
        sealed_by: None,
        granted: declared
            .iter()
            .filter(|one| one.required)
            .cloned()
            .collect(),
        declared,
        guides: std::collections::BTreeMap::default(),
        linked: Vec::new(),
        stated: crate::runs::Stated::default(),
    }
}

fn with_asks(version: &str, asked: &[(&str, bool)]) -> Release {
    needing(version, |one| {
        one.permissions = asked
            .iter()
            .map(|(id, required)| Shown {
                id: (*id).to_owned(),
                required: *required,
            })
            .collect();
    })
}

#[test]
fn a_newer_version_is_ahead_only_of_one_that_came_from_the_index_and_is_older() {
    let directory = opened_with(vec![with_versions([release("1.2.0"), release("1.1.0")])]).unwrap();
    let ahead = |one: &crate::record::Installed| {
        crate::update::ahead(one, &directory, &windows()).map(|one| one.version)
    };

    assert_eq!(
        ahead(&from_the_index("1.0.0", &[])).as_deref(),
        Some("1.2.0")
    );
    for version in ["1.2.0", "1.2.0+other", "1.3.0-beta.1", "2.0.0"] {
        assert_eq!(ahead(&from_the_index(version, &[])), None, "{version}");
    }
    let mine = crate::record::Installed {
        provenance: crate::trust::Provenance::Loose,
        ..from_the_index("1.0.0", &[])
    };
    assert_eq!(ahead(&mine), None);
}

#[test]
fn a_withdrawn_or_unfit_version_is_never_ahead() {
    let elsewhere = |one: &mut Release| one.platforms = vec!["macos".to_owned()];
    let all = vec![with_versions([
        needing("1.3.0", elsewhere),
        release("1.2.0"),
        release("1.1.0"),
    ])];
    let directory = opened_without(all, vec![gone("kanban-board", &["1.2.0"])]).unwrap();

    let ahead = crate::update::ahead(&from_the_index("1.0.0", &[]), &directory, &windows());
    assert_eq!(ahead.map(|one| one.version).as_deref(), Some("1.1.0"));
    assert_eq!(
        crate::update::ahead(&from_the_index("1.1.0", &[]), &directory, &windows()),
        None
    );
}

#[test]
fn it_says_whether_the_newer_one_asks_for_more_and_when_only_its_package_can_tell() {
    use crate::manifest::Reach::{Everything, Hosts};
    let hosts = || Hosts(vec!["a.com".to_owned()]);
    let asks = |was: &[(&str, bool, crate::manifest::Reach)], now: &[(&str, bool)]| {
        let directory = opened_with(vec![with_versions([with_asks("1.1.0", now)])]).unwrap();
        crate::update::ahead(&from_the_index("1.0.0", was), &directory, &windows())
            .unwrap()
            .asks
    };

    let own = ("store.own", true, Everything);
    assert_eq!(
        asks(std::slice::from_ref(&own), &[("store.own", true)]),
        Some(false)
    );
    assert_eq!(asks(std::slice::from_ref(&own), &[]), Some(false));
    assert_eq!(
        asks(
            std::slice::from_ref(&own),
            &[("store.own", true), ("tasks.read", false)]
        ),
        Some(true)
    );
    assert_eq!(
        asks(
            &[("tasks.read", false, Everything)],
            &[("tasks.read", true)]
        ),
        Some(true)
    );
    assert_eq!(
        asks(
            &[("network.fetch", true, hosts())],
            &[("network.fetch", true)]
        ),
        None
    );
    assert_eq!(
        asks(
            &[("network.fetch", true, hosts())],
            &[("network.fetch", true), ("tasks.read", false)]
        ),
        Some(true)
    );
}

#[test]
fn one_of_tistys_own_is_looked_for_in_the_index_like_any_other() {
    let own = |version: &str| crate::record::Installed {
        id: "brainsty".to_owned(),
        provenance: crate::trust::Provenance::ReviewedToChangeTisty,
        ..from_the_index(version, &[])
    };
    let all = Entry {
        versions: ["1.2.0", "1.3.0"].map(release).to_vec(),
        ..entry("brainsty")
    };
    let without = |gone| opened_without(vec![all.clone()], vec![gone]).unwrap();
    let directory = without(gone("brainsty", &["1.3.0"]));
    assert!(without(gone("brainsty", &["*"])).entries.is_empty());
    let ahead = |version: &str| {
        crate::update::ahead(&own(version), &directory, &windows()).map(|one| one.version)
    };

    assert_eq!(ahead("1.0.0").as_deref(), Some("1.2.0"));
    assert_eq!(ahead("1.2.0"), None);
    assert_eq!(ahead("9.0.0"), None, "the index never brings an older one");
}
