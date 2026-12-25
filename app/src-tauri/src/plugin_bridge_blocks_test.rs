use std::collections::BTreeMap;
use std::path::Path;
use std::time::Instant;

use super::*;
use serde_json::json;
use tisty_core::Op;
use tisty_core::event::{DeviceId, DocAdd, Event, FolderAdd, Said};
use tisty_plugin::manifest::Reach;
use tisty_plugin::package::Package;
use tisty_plugin::record::{Grant, PACKAGES, RECORDS};
use tisty_plugin::trust::Provenance;
use ulid::Ulid;

fn fresh(state: &State) -> Ulid {
    let made = state.tasks.len() + state.docs.len() + state.folders.len() + state.lists.len();
    Ulid::from_parts(1_700_000_000_000 + made as u64, 7)
}

fn apply(state: &mut State, op: Op) {
    state.apply(&Event::new(
        DeviceId("dev_a".into()),
        jiff::Timestamp::from_millisecond(1).unwrap(),
        op,
    ));
}

fn folder(state: &mut State) -> Ulid {
    let id = fresh(state);
    let d = FolderAdd {
        name: "F".into(),
        order: "a0".into(),
        parent: None,
        icon: None,
        color: None,
        computer: None,
    };
    apply(state, Op::FolderAdd { id, d });
    id
}

fn kept(state: &mut State, docs: &Path, body: &str, add: DocAdd) -> Ulid {
    let id = fresh(state);
    let file = format!("dev_a-{}", state.docs.len() + 1);
    std::fs::write(docs.join(format!("{file}.md")), body).unwrap();
    let d = DocAdd {
        file,
        order: "a0".into(),
        ..add
    };
    apply(state, Op::DocAdd { id, d });
    id
}

fn doc(state: &mut State, docs: &Path, body: &str) -> Ulid {
    kept(state, docs, body, DocAdd::default())
}

fn doc_in(state: &mut State, docs: &Path, body: &str, folder: Ulid) -> Ulid {
    let folder = Some(folder);
    let add = DocAdd {
        folder,
        ..DocAdd::default()
    };
    kept(state, docs, body, add)
}

fn file_of(state: &State, id: Ulid) -> String {
    state.docs[&id].file.clone()
}

fn grant(id: &str, reach: Reach) -> Grant {
    Grant {
        id: id.to_owned(),
        required: false,
        reach,
        within: None,
    }
}

fn holding(who: &str, granted: Vec<Grant>) -> Installed {
    Installed {
        id: who.to_owned(),
        name: "Demo".to_owned(),
        version: "1.0.0".to_owned(),
        api: "1.0.0".to_owned(),
        print: "abc".to_owned(),
        provenance: Provenance::Loose,
        declared: granted.clone(),
        granted,
        guides: BTreeMap::new(),
        linked: Vec::new(),
        sealed_by: None,
        stated: tisty_plugin::runs::Stated::default(),
    }
}

fn drawer(who: &str) -> Installed {
    holding(
        who,
        vec![
            grant("docs.read", Reach::Everything),
            grant("ui.blocks", Reach::Everything),
        ],
    )
}

fn unlocked(who: &str) -> Installed {
    let mut record = drawer(who);
    record.granted.push(grant("docs.locked", Reach::Everything));
    record
}

fn room() -> tempfile::TempDir {
    tempfile::tempdir().unwrap()
}

fn langs(all: &[&str]) -> Vec<String> {
    all.iter().map(|one| (*one).to_owned()).collect()
}

fn read_from(docs: &Path) -> impl Fn(&str) -> String + '_ {
    |file| std::fs::read_to_string(docs.join(format!("{file}.md"))).unwrap()
}

fn gather(state: &State, docs: &Path, record: &Installed, languages: &[&str]) -> Value {
    let said = asked(state, record, &json!({}), &|| false).unwrap();
    let all = gathered(said.within, &langs(languages), &|| false, read_from(docs));
    serde_json::to_value(&all).unwrap()
}

fn install(paths: &Paths, id: &str, languages: &[&str]) -> Installed {
    let blocks: Vec<Value> = languages
        .iter()
        .map(|one| json!({"language": one, "title": "T", "entry": "block.html"}))
        .collect();
    let manifest = json!({
        "id": id, "name": "Demo", "version": "1.0.0", "api": "1.0.0",
        "description": "Draws.", "author": {"name": "Ana", "url": "https://example.com"},
        "repository": "https://example.com/demo", "license": "MIT", "tisty": ">=1.0.0",
        "platforms": ["windows", "macos", "linux"],
        "permissions": [
            {"id": "docs.read", "why": "It reads.", "required": true},
            {"id": "ui.blocks", "why": "It draws.", "required": true}
        ],
        "contributes": {"blocks": blocks}
    });
    let files = BTreeMap::from([
        (
            "manifest.json".to_owned(),
            manifest.to_string().into_bytes(),
        ),
        ("block.html".to_owned(), b"<p>block</p>".to_vec()),
    ]);
    let folder = paths.plugins().join(PACKAGES).join(id);
    std::fs::create_dir_all(&folder).unwrap();
    for (name, bytes) in &files {
        std::fs::write(folder.join(name), bytes).unwrap();
    }
    let mut record = drawer(id);
    record.print = Package::from_contents(files).unwrap().print();
    std::fs::create_dir_all(paths.plugins().join(RECORDS)).unwrap();
    record
}

fn paths_in(tmp: &Path) -> Paths {
    let paths = Paths::new(tmp.join("data"), tmp.join("config"));
    std::fs::create_dir_all(paths.docs()).unwrap();
    paths
}

fn found_in(state: &State, paths: &Paths, record: &Installed, args: Value) -> Result<Value, Fault> {
    drawn_by(state, paths, record, None, args)
}

fn drawn_by(
    state: &State,
    paths: &Paths,
    record: &Installed,
    drawer: Option<&str>,
    args: Value,
) -> Result<Value, Fault> {
    let asked = asked(state, record, &args, &|| false)?;
    Ok(found(asked, paths, drawer, &|| false)?)
}

fn sources(said: &Value) -> Vec<(String, u64, String)> {
    said["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|one| {
            (
                one["language"].as_str().unwrap().to_owned(),
                one["nth"].as_u64().unwrap(),
                one["source"].as_str().unwrap().to_owned(),
            )
        })
        .collect()
}

fn doc_ids(said: &Value) -> Vec<String> {
    let mut all: Vec<String> = said["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|one| one["doc"]["id"].as_str().unwrap().to_owned())
        .collect();
    all.dedup();
    all
}

const WITH_DEMO: &str = "# Notes\n\n```demo:a\none\n```\n";

#[test]
fn a_call_without_docs_read_or_without_ui_blocks_is_denied() {
    let state = State::default();
    let no_blocks = holding("no-blocks", vec![grant("docs.read", Reach::Everything)]);
    let no_docs = holding("no-docs", vec![grant("ui.blocks", Reach::Everything)]);
    let nothing = holding("nothing", Vec::new());

    for record in [&no_blocks, &no_docs, &nothing] {
        let said = asked(&state, record, &json!({}), &|| false);
        let fault = said.unwrap_err();
        assert_eq!(fault.why, Refused::Denied, "{}", record.id);
        assert!(fault.data.is_some(), "{}", record.id);
    }
    assert!(asked(&state, &drawer("both"), &json!({}), &|| false).is_ok());
}

#[test]
fn a_language_that_is_not_text_is_invalid() {
    let state = State::default();

    let said = asked(&state, &drawer("bad-arg"), &json!({"language": 3}), &|| {
        false
    });

    let named = Fault::with(Refused::Invalid, json!({ "field": "language" }));
    assert_eq!(said.err(), Some(named));
}

#[test]
fn a_doc_outside_the_granted_folder_is_never_found_and_its_absence_changes_nothing() {
    let tmp = room();
    let mut state = State::default();
    let (top, other) = (folder(&mut state), folder(&mut state));
    let inside = doc_in(&mut state, tmp.path(), WITH_DEMO, top);
    let only_top = holding(
        "blocks-in-reach",
        vec![
            grant("docs.read", Reach::Folder(top.to_string())),
            grant("ui.blocks", Reach::Everything),
        ],
    );
    let alone = gather(&state, tmp.path(), &only_top, &["demo:a"]);

    doc_in(&mut state, tmp.path(), WITH_DEMO, other);
    doc(&mut state, tmp.path(), WITH_DEMO);
    let crowded = gather(&state, tmp.path(), &only_top, &["demo:a"]);

    assert_eq!(doc_ids(&crowded), [file_of(&state, inside)]);
    assert_eq!(crowded, alone);
}

#[test]
fn a_put_away_doc_never_appears_even_with_docs_locked() {
    let tmp = room();
    let mut state = State::default();
    let plain = doc(&mut state, tmp.path(), WITH_DEMO);
    let archived = doc(&mut state, tmp.path(), WITH_DEMO);
    apply(&mut state, Op::DocArchive { id: archived });

    for record in [drawer("archived-a"), unlocked("archived-b")] {
        let said = gather(&state, tmp.path(), &record, &["demo:a"]);
        assert_eq!(doc_ids(&said), [file_of(&state, plain)], "{}", record.id);
    }
}

#[test]
fn a_locked_doc_appears_only_with_docs_locked() {
    let tmp = room();
    let mut state = State::default();
    let plain = doc(&mut state, tmp.path(), WITH_DEMO);
    let locked = doc(&mut state, tmp.path(), WITH_DEMO);
    apply(&mut state, Op::DocLock { id: locked });

    let without = gather(&state, tmp.path(), &drawer("locked-a"), &["demo:a"]);
    let with = gather(&state, tmp.path(), &unlocked("locked-b"), &["demo:a"]);

    assert_eq!(doc_ids(&without), [file_of(&state, plain)]);
    let mut both = doc_ids(&with);
    both.sort();
    assert_eq!(both, [file_of(&state, plain), file_of(&state, locked)]);
}

#[test]
fn the_diary_appears_only_to_a_reach_that_approves_it() {
    let tmp = room();
    let mut state = State::default();
    let said = Some(Said {
        diary: true,
        kinds: None,
        ..Said::default()
    });
    let book = kept(
        &mut state,
        tmp.path(),
        WITH_DEMO,
        DocAdd {
            said,
            ..DocAdd::default()
        },
    );
    let only_diary = Installed {
        provenance: Provenance::Listed,
        ..holding(
            "blocks-diary",
            vec![
                grant("docs.private", Reach::Type("diary".to_owned())),
                grant("ui.blocks", Reach::Everything),
            ],
        )
    };

    let broad = gather(&state, tmp.path(), &drawer("blocks-diary"), &["demo:a"]);
    let diary = gather(&state, tmp.path(), &only_diary, &["demo:a"]);

    assert!(doc_ids(&broad).is_empty());
    assert_eq!(doc_ids(&diary), [file_of(&state, book)]);
}

#[test]
fn a_doc_the_person_hides_from_plugins_is_not_listed() {
    let tmp = room();
    let mut state = State::default();
    let id = doc(&mut state, tmp.path(), WITH_DEMO);
    let record = drawer("blocks-hidden");

    let before = gather(&state, tmp.path(), &record, &["demo:a"]);
    state.apply(&Event::new(
        DeviceId("dev_a".into()),
        tisty_core::api::documents::policy::POLICY_FROM + jiff::SignedDuration::from_hours(1),
        Op::DocPolicy(tisty_core::api::documents::policy::Declared {
            kind: "doc".into(),
            d: tisty_core::api::documents::policy::Word::from(json!({ "plugins": "hidden" })),
        }),
    ));
    let after = gather(&state, tmp.path(), &record, &["demo:a"]);

    assert_eq!(doc_ids(&before), [file_of(&state, id)]);
    assert!(doc_ids(&after).is_empty());
}

#[test]
fn blocks_of_two_languages_come_in_the_order_of_the_document_with_nth_per_language() {
    let tmp = room();
    let mut state = State::default();
    doc(
        &mut state,
        tmp.path(),
        "# Notes\n\n```demo:x\nb0\n```\n\n```demo:a\na0\n```\n\n```demo:x\nb1\n```\n\n```demo:a\na1\n```\n",
    );

    let said = gather(&state, tmp.path(), &drawer("order"), &["demo:a", "demo:x"]);

    let got: Vec<(String, u64, String)> = sources(&said)
        .into_iter()
        .map(|(language, nth, source)| (language, nth, source.trim().to_owned()))
        .collect();
    let expected = [
        ("demo:x", 0, "b0"),
        ("demo:a", 0, "a0"),
        ("demo:x", 1, "b1"),
        ("demo:a", 1, "a1"),
    ]
    .map(|(language, nth, source)| (language.to_owned(), nth, source.to_owned()));
    assert_eq!(got, expected);
    assert_eq!(said["more"], false);
}

#[test]
fn a_language_that_is_a_prefix_of_another_is_not_confused_with_it() {
    let tmp = room();
    let mut state = State::default();
    doc(
        &mut state,
        tmp.path(),
        "# Notes\n\n```demo:a-x\nonly-x\n```\n\n```demo:a\nonly-demo\n```\n",
    );
    let record = drawer("prefix");

    let plain = sources(&gather(&state, tmp.path(), &record, &["demo:a"]));
    let nested = sources(&gather(&state, tmp.path(), &record, &["demo:a-x"]));

    assert_eq!(plain.len(), 1);
    assert_eq!((plain[0].0.as_str(), plain[0].1), ("demo:a", 0));
    assert!(plain[0].2.contains("only-demo"));
    assert_eq!(nested.len(), 1);
    assert_eq!((nested[0].0.as_str(), nested[0].1), ("demo:a-x", 0));
    assert!(nested[0].2.contains("only-x"));
}

#[test]
fn a_block_names_the_heading_above_it_and_none_when_there_is_none_or_only_the_title() {
    let tmp = room();
    let mut state = State::default();
    let body = "```demo:a\nbefore\n```\n\n# Notes\n\n```demo:a\nunder-title\n```\n\n## Part\n\ntext\n\n```demo:a\nunder-part\n```\n";
    doc(&mut state, tmp.path(), body);
    let said = {
        let asked = asked(&state, &drawer("section"), &json!({}), &|| false).unwrap();
        let mut within = asked.within;
        within[0].0.title = Some("Notes".to_owned());
        serde_json::to_value(gathered(
            within,
            &langs(&["demo:a"]),
            &|| false,
            read_from(tmp.path()),
        ))
        .unwrap()
    };

    let sections: Vec<&Value> = said["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|one| &one["section"])
        .collect();

    assert_eq!(sections, [&Value::Null, &Value::Null, &json!("Part")]);
}

#[test]
fn a_block_that_is_too_long_is_cut_and_says_so() {
    let tmp = room();
    let mut state = State::default();
    let long = "x".repeat(200_001);
    doc(
        &mut state,
        tmp.path(),
        &format!("# N\n\n```demo:a\n{long}\n```\n\n```demo:a\nshort\n```\n"),
    );

    let said = gather(&state, tmp.path(), &drawer("cut"), &["demo:a"]);

    let all = said["items"].as_array().unwrap();
    assert_eq!(all[0]["cut"], true);
    assert_eq!(all[0]["source"].as_str().unwrap().chars().count(), 200_000);
    assert_eq!(all[1]["cut"], false);
}

fn many(count: usize) -> String {
    (0..count)
        .map(|n| format!("```demo:a\nb{n}\n```\n\n"))
        .collect()
}

#[test]
fn two_hundred_blocks_make_no_more_and_one_beyond_them_does() {
    let tmp = room();
    let mut state = State::default();
    doc(&mut state, tmp.path(), &many(200));
    let exact = gather(&state, tmp.path(), &drawer("exact-200"), &["demo:a"]);
    doc(&mut state, tmp.path(), &many(1));
    let over = gather(&state, tmp.path(), &drawer("over-200"), &["demo:a"]);

    assert_eq!(exact["items"].as_array().unwrap().len(), 200);
    assert_eq!(exact["more"], false);
    assert_eq!(over["items"].as_array().unwrap().len(), 200);
    assert_eq!(over["more"], true);
}

#[test]
fn the_limit_of_blocks_runs_across_documents() {
    let tmp = room();
    let mut state = State::default();
    doc(&mut state, tmp.path(), &many(150));
    doc(&mut state, tmp.path(), &many(150));

    let said = gather(&state, tmp.path(), &drawer("across"), &["demo:a"]);

    assert_eq!(said["items"].as_array().unwrap().len(), 200);
    assert_eq!(said["more"], true);
}

#[test]
fn the_limit_of_characters_gives_more_and_exactly_the_limit_does_not() {
    let tmp = room();
    let mut state = State::default();
    let block = |size: usize| format!("```demo:a\n{}\n```\n\n", "x".repeat(size));
    let told = |size: usize| {
        let dir = room();
        let mut state = State::default();
        doc(&mut state, dir.path(), &block(size));
        sources(&gather(&state, dir.path(), &drawer("probe"), &["demo:a"]))[0]
            .2
            .chars()
            .count()
    };
    let size = 200_000 - (told(10) - 10);
    assert_eq!(told(size), 200_000);
    doc(
        &mut state,
        tmp.path(),
        &format!("{}{}", block(size), block(size)),
    );
    let exact = gather(&state, tmp.path(), &drawer("chars-exact"), &["demo:a"]);
    doc(&mut state, tmp.path(), &block(1));
    let over = gather(&state, tmp.path(), &drawer("chars-over"), &["demo:a"]);

    assert_eq!(exact["items"].as_array().unwrap().len(), 2);
    assert_eq!(exact["more"], false);
    assert_eq!(over["items"].as_array().unwrap().len(), 2);
    assert_eq!(over["more"], true);
}

#[test]
fn a_call_told_to_stop_gives_what_it_has() {
    let tmp = room();
    let mut state = State::default();
    doc(&mut state, tmp.path(), WITH_DEMO);
    doc(&mut state, tmp.path(), WITH_DEMO);
    let record = drawer("stopped");

    let before = asked(&state, &record, &json!({}), &|| true).unwrap();
    assert!(before.within.is_empty());

    let within = asked(&state, &record, &json!({}), &|| false)
        .unwrap()
        .within;
    let all = gathered(within, &langs(&["demo:a"]), &|| true, read_from(tmp.path()));
    assert!(all.items.is_empty() && !all.more);
}

#[test]
fn the_languages_are_those_of_the_approved_manifest_and_a_language_not_declared_is_denied() {
    let tmp = room();
    let paths = paths_in(tmp.path());
    let mut state = State::default();
    doc(
        &mut state,
        &paths.docs(),
        "# N\n\n```demo:a\nown\n```\n\n```demo:x\nsecond\n```\n\n```other\nnot mine\n```\n",
    );
    let record = install(&paths, "demo", &["demo:a", "demo:x"]);

    let all = found_in(&state, &paths, &record, json!({})).unwrap();
    let one = found_in(&state, &paths, &record, json!({"language": "demo:x"})).unwrap();
    let undeclared = found_in(&state, &paths, &record, json!({"language": "other"}));

    let languages: Vec<String> = sources(&all).into_iter().map(|one| one.0).collect();
    assert_eq!(languages, ["demo:a", "demo:x"]);
    assert_eq!(sources(&one).len(), 1);
    assert_eq!(one["items"][0]["language"], "demo:x");
    assert_eq!(undeclared.err(), Some(Refused::Missing.into()));
}

#[test]
fn the_mermaid_blocks_are_found_only_by_the_reviewed_plugin_that_draws_them() {
    let tmp = room();
    let paths = paths_in(tmp.path());
    let mut state = State::default();
    doc(
        &mut state,
        &paths.docs(),
        "# N\n\n```mermaid\nlong\n```\n\n```mmd\nshort\n```\n\n```draws:own\nown\n```\n",
    );
    let loose = install(&paths, "draws", &["draws:own", "mermaid"]);
    let reviewed = Installed {
        provenance: Provenance::Reviewed,
        ..loose.clone()
    };
    let told = |record: &Installed, drawer| {
        let all = drawn_by(&state, &paths, record, drawer, json!({})).unwrap();
        let languages: Vec<String> = sources(&all).into_iter().map(|one| one.0).collect();
        languages
    };

    assert_eq!(
        told(&reviewed, Some("draws")),
        ["mermaid", "mmd", "draws:own"]
    );
    assert_eq!(told(&reviewed, Some("another")), ["draws:own"]);
    assert_eq!(told(&reviewed, None), ["draws:own"]);
    assert_eq!(told(&loose, Some("draws")), ["draws:own"]);
    let named = json!({"language": "mermaid"});
    let refused = drawn_by(&state, &paths, &reviewed, Some("another"), named);
    assert_eq!(refused.err(), Some(Refused::Missing.into()));
}

#[test]
fn without_an_approved_package_the_call_fails() {
    let tmp = room();
    let paths = paths_in(tmp.path());
    let mut state = State::default();
    doc(&mut state, &paths.docs(), WITH_DEMO);
    let mut changed = install(&paths, "demo-changed", &["demo-changed:a"]);
    changed.print = "other".to_owned();

    let missing = found_in(&state, &paths, &drawer("never-installed"), json!({}));
    let altered = found_in(&state, &paths, &changed, json!({}));

    assert_eq!(missing.err(), Some(Refused::Failed.into()));
    assert_eq!(altered.err(), Some(Refused::Failed.into()));
}

#[test]
fn docs_blocks_is_paced_and_keeps_its_own_turns_apart_from_docs_search() {
    let now = Instant::now();
    assert!(super::super::search::paced(Method::DocsListBlocks));
    let first = super::super::search::turn("blocks-turns", Method::DocsListBlocks, now).unwrap();

    let again = super::super::search::turn("blocks-turns", Method::DocsListBlocks, now);
    let search = super::super::search::turn("blocks-turns", Method::DocsSearch, now);

    assert_eq!(again.err(), Some(Refused::Busy));
    assert!(search.is_ok());
    drop(first);
    assert!(super::super::search::turn("blocks-turns", Method::DocsListBlocks, now).is_ok());
}

#[test]
fn the_twenty_first_blocks_call_in_ten_seconds_is_busy() {
    let now = Instant::now();
    for _ in 0..20 {
        super::super::search::turn("twenty-blocks", Method::DocsListBlocks, now).unwrap();
    }

    let soon = super::super::search::turn("twenty-blocks", Method::DocsListBlocks, now);
    let search = super::super::search::turn("twenty-blocks", Method::DocsSearch, now);

    assert_eq!(soon.err(), Some(Refused::Busy));
    assert!(search.is_ok());
}
