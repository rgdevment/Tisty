use std::collections::BTreeMap;

use super::*;
use crate::answers::agents_readers::reader_let;
use crate::answers::agents_sync::tests::{HERE, Room, doc_here, gemini_only_room, put, room};
use crate::answers::user_hooks::HookMeter;
use serde_json::json;
use tisty_core::Op;
use tisty_core::agents::Kind;
use tisty_core::api::documents::policy::{Declared, POLICY_FROM, Word};
use tisty_core::api::mcp::hook_meter::measured;
use tisty_core::event::{DeviceId, Event};
use tisty_core::hook_runs::{Outcome, Run};
use tisty_plugin::manifest::{Reach, Root};
use tisty_plugin::record::Grant;
use tisty_plugin::trust::Provenance;

const SIX: [Method; 6] = [
    Method::AgentsState,
    Method::AgentsRows,
    Method::AgentsWaiting,
    Method::AgentsReaders,
    Method::AgentsPlan,
    Method::AgentsMeters,
];

struct Lent {
    session: Mutex<Session>,
    homes: Homes,
    home: std::path::PathBuf,
    _tmp: tempfile::TempDir,
}

fn lend(room: Room) -> Lent {
    Lent {
        session: Mutex::new(room.session),
        homes: room.homes,
        home: room.home,
        _tmp: room._tmp,
    }
}

impl Lent {
    fn ask(&self, record: &Installed, method: Method, args: Value) -> Result<Value, Refused> {
        answered(&self.session, record, &self.homes, HERE, method, &args)
    }

    fn said(&self, method: Method, args: Value) -> Value {
        self.ask(&status(), method, args).unwrap()
    }
}

fn grant(id: &str, reach: Reach) -> Grant {
    Grant {
        id: id.to_owned(),
        required: false,
        reach,
        within: None,
    }
}

fn holding(granted: Vec<Grant>) -> Installed {
    Installed {
        id: "agent-board".to_owned(),
        name: "Agent board".to_owned(),
        version: "1.0.0".to_owned(),
        api: "1.0.0".to_owned(),
        print: "abc".to_owned(),
        provenance: Provenance::Loose,
        sealed_by: None,
        declared: granted.clone(),
        granted,
        guides: BTreeMap::new(),
        linked: Vec::new(),
        stated: tisty_plugin::runs::Stated::default(),
    }
}

fn status() -> Installed {
    holding(vec![grant("agents.read", Reach::Everything)])
}

fn status_and_docs(reach: Reach) -> Installed {
    holding(vec![
        grant("agents.read", Reach::Everything),
        grant("docs.read", reach),
    ])
}

fn in_agents() -> Installed {
    status_and_docs(Reach::Root(Root::Agents))
}

fn strings(value: &Value, into: &mut Vec<String>) {
    match value {
        Value::String(one) => into.push(one.clone()),
        Value::Array(all) => all.iter().for_each(|one| strings(one, into)),
        Value::Object(all) => all.values().for_each(|one| strings(one, into)),
        _ => {}
    }
}

fn files_of(rows: &Value) -> Vec<String> {
    let mut files: Vec<String> = rows
        .as_array()
        .unwrap()
        .iter()
        .map(|one| one["file"].as_str().unwrap().to_owned())
        .collect();
    files.sort();
    files
}

fn sorted(mut files: Vec<String>) -> Vec<String> {
    files.sort();
    files
}

fn kiro_room() -> (Room, String) {
    let mut room = room();
    std::fs::create_dir_all(room.home.join(".kiro")).unwrap();
    room.bring(&[]);
    let skill = doc_here(&mut room, "global", Kind::Skill, "x/SKILL.md", "Body.\n");
    (room, skill)
}

fn hide_from_plugins(room: &mut Room, file: &str) {
    let state = std::sync::Arc::make_mut(&mut room.session.state);
    for kept in state.docs.values_mut() {
        kept.kinds = Some(match kept.file == file {
            true => vec!["acme/ticket".to_owned()],
            false => Vec::new(),
        });
    }
    state.apply(&Event::new(
        DeviceId("dev_a".into()),
        POLICY_FROM + jiff::SignedDuration::from_hours(1),
        Op::DocPolicy(Declared {
            kind: "acme/ticket".into(),
            d: Word::from(json!({ "plugins": "hidden" })),
        }),
    ));
}

fn with_three_documents() -> (Lent, [String; 3]) {
    let mut room = room();
    room.bring(&[]);
    let rule = doc_here(&mut room, "claude", Kind::Rule, "rules/a.md", "# Hours\n");
    let skill = doc_here(&mut room, "global", Kind::Skill, "x/SKILL.md", "Body.\n");
    let secret = doc_here(&mut room, "claude", Kind::Rule, "rules/b.md", "# Secret\n");
    hide_from_plugins(&mut room, &secret);
    (lend(room), [rule, skill, secret])
}

#[test]
fn only_the_six_agents_methods_are_answered_here() {
    for method in SIX {
        assert!(answers(method), "{method:?}");
    }
    for method in [Method::DocsList, Method::SyncStatus, Method::LinkedStatus] {
        assert!(!answers(method), "{method:?}");
    }
}

#[test]
fn a_method_that_is_not_an_agents_one_is_unknown_to_it() {
    let lent = lend(room());
    assert_eq!(
        lent.ask(&status(), Method::DocsList, json!({})),
        Err(Refused::Unknown)
    );
}

#[test]
fn without_the_grant_every_agents_method_is_denied() {
    let lent = lend(room());
    let nothing = holding(Vec::new());
    let docs_only = holding(vec![grant("docs.read", Reach::Root(Root::Agents))]);
    let args = json!({ "name": "x", "to": "global" });
    for record in [&nothing, &docs_only] {
        for method in SIX {
            assert_eq!(
                crate::plugin_bridge::call_until(&lent.session, record, method, &args, &|| false),
                Err(Refused::Denied.into()),
                "{method:?}"
            );
        }
    }
}

#[test]
fn state_is_what_the_window_is_told_before_and_after_the_yes() {
    let lent = lend(room());
    assert_eq!(
        lent.said(Method::AgentsState, json!({}))["consented"],
        false
    );

    let lent = lend(room_with_yes());
    let said = lent.said(Method::AgentsState, json!({}));
    let native =
        serde_json::to_value(agents_sync::stance(&held(&lent.session), &lent.homes, HERE)).unwrap();
    assert_eq!(said, native);
    assert_eq!(said["consented"], true);
    assert!(!said["assistants"].as_array().unwrap().is_empty());
}

#[test]
fn waiting_files_are_null_before_the_yes_and_a_list_from_home_after_it() {
    let lent = lend(room());
    let said = lent.said(Method::AgentsWaiting, json!({}));
    assert_eq!(said["files"], Value::Null);
    assert_eq!(said["memories"], json!([]));

    let lent = lend(room_with_yes());
    let said = lent.said(Method::AgentsWaiting, json!({}));
    let files = said["files"].as_array().expect("a list after the yes");
    assert!(!files.is_empty());
    for one in files {
        assert!(one.as_str().unwrap().starts_with('~'), "{one}");
    }
    let native: Vec<String> = agents_takeable::takeable(&held(&lent.session), &lent.homes, HERE)
        .unwrap()
        .iter()
        .map(|at| from_home(&lent.homes, at))
        .collect();
    assert_eq!(said["files"], json!(native));
}

fn room_with_yes() -> Room {
    let mut room = room();
    room.bring(&[".claude/CLAUDE.md"]);
    room
}

#[test]
fn waiting_memories_name_the_same_folders_as_the_window() {
    let lent = lend(gemini_only_room());
    let said = lent.said(Method::AgentsWaiting, json!({}));
    let native: Vec<String> =
        agents_takeable::memory_waiting(&held(&lent.session), &lent.homes, HERE)
            .iter()
            .map(ToString::to_string)
            .collect();
    assert_eq!(native.len(), 1);
    assert_eq!(said["memories"], json!(native));
}

#[test]
fn readers_are_the_ones_the_window_lists_with_their_folder_told_from_home() {
    let (room, _) = kiro_room();
    let lent = lend(room);
    let said = lent
        .ask(&in_agents(), Method::AgentsReaders, json!({}))
        .unwrap();
    let (readers, short) = {
        let session = held(&lent.session);
        let mut readers = agents_readers::readers_said(&session, &lent.homes, HERE);
        for one in &mut readers {
            one.folder = from_home(&lent.homes, &one.folder);
        }
        (
            readers,
            agent_skills::short_here(&session, &lent.homes, HERE),
        )
    };
    assert_eq!(readers.len(), 1);
    assert_eq!(
        said,
        json!({
            "readers": serde_json::to_value(&readers).unwrap(),
            "short": serde_json::to_value(&short).unwrap(),
        })
    );
    let folder = said["readers"][0]["folder"].as_str().unwrap();
    assert!(folder.starts_with('~'), "{folder}");
}

#[test]
fn readers_say_nothing_before_the_yes() {
    let lent = lend(room());
    assert_eq!(
        lent.said(Method::AgentsReaders, json!({})),
        json!({ "readers": [], "short": [] })
    );
}

#[test]
fn plan_is_the_one_the_window_draws_for_the_same_name_and_levels() {
    let (room, _) = kiro_room();
    let lent = lend(room);
    for (from, args) in [
        (None, json!({ "name": "x", "to": "global" })),
        (
            Some("claude"),
            json!({ "name": "x", "from": "claude", "to": "global" }),
        ),
    ] {
        let said = lent.said(Method::AgentsPlan, args);
        let native = agent_skills::planned(&lent.session, &lent.homes, "x", from, "global");
        assert!(!native.is_empty());
        assert_eq!(said, serde_json::to_value(&native).unwrap());
        for row in said.as_array().unwrap() {
            let folder = row["folder"].as_str().unwrap();
            assert!(folder.starts_with('~'), "{folder}");
        }
    }
}

#[test]
fn a_name_the_window_would_not_write_is_planned_as_a_skill() {
    let lent = lend(room());
    let said = lent.said(
        Method::AgentsPlan,
        json!({ "name": "../x", "to": "global" }),
    );
    let native = agent_skills::planned(&lent.session, &lent.homes, "skill", None, "global");
    assert_eq!(said, serde_json::to_value(&native).unwrap());
}

#[test]
fn no_answer_holds_the_path_of_the_home_and_every_path_begins_with_a_tilde() {
    let (mut room, _) = kiro_room();
    room.bring(&[".claude/CLAUDE.md"]);
    let lent = lend(room);
    let home = lent.home.to_string_lossy().into_owned();
    let tmp = lent.home.parent().unwrap().to_string_lossy().into_owned();
    let answers = [
        lent.said(Method::AgentsState, json!({})),
        lent.said(Method::AgentsWaiting, json!({})),
        lent.said(Method::AgentsReaders, json!({})),
        lent.said(Method::AgentsPlan, json!({ "name": "x", "to": "global" })),
    ];
    let mut found = Vec::new();
    for said in &answers {
        strings(said, &mut found);
    }
    assert!(found.len() > 10);
    for one in &found {
        for bare in [&home, &tmp] {
            assert!(!one.contains(bare.as_str()), "{one}");
            assert!(
                !one.replace('\\', "/").contains(&bare.replace('\\', "/")),
                "{one}"
            );
        }
    }
    let mut paths = Vec::new();
    strings(&answers[1]["files"], &mut paths);
    strings(&answers[2]["readers"][0]["folder"], &mut paths);
    strings(&answers[3], &mut paths);
    let told: Vec<&String> = paths.iter().filter(|one| one.contains("skills")).collect();
    assert!(!told.is_empty());
    assert!(told.iter().all(|one| one.starts_with('~')), "{told:?}");
}

#[test]
fn rows_name_the_documents_of_the_folder_to_a_plugin_that_reads_it() {
    let (lent, [rule, skill, _]) = with_three_documents();
    let said = lent
        .ask(&in_agents(), Method::AgentsRows, json!({}))
        .unwrap();
    assert_eq!(files_of(&said), sorted(vec![rule, skill]));
    for row in said.as_array().unwrap() {
        assert!(row["kind"].is_string() && row["name"].is_string(), "{row}");
        assert!(row["everyone"].is_boolean());
    }
}

#[test]
fn rows_give_what_the_window_gives_for_the_documents_reached() {
    let (lent, [rule, skill, _]) = with_three_documents();
    let said = lent
        .ask(&in_agents(), Method::AgentsRows, json!({}))
        .unwrap();
    let native = {
        let session = held(&lent.session);
        let (docs, files) = agent_rows::listed(&session);
        let files: Vec<String> = files
            .into_iter()
            .filter(|one| *one == rule || *one == skill)
            .collect();
        agent_rows::rows(&docs, &files, &agent_rows::shared(&session))
    };
    assert_eq!(said, serde_json::to_value(&native).unwrap());
}

#[test]
fn rows_name_none_without_docs_read_or_with_it_over_another_folder() {
    let (lent, _) = with_three_documents();
    let elsewhere = status_and_docs(Reach::Folder(ulid::Ulid::generate().to_string()));
    for record in [status(), elsewhere] {
        let said = lent.ask(&record, Method::AgentsRows, json!({})).unwrap();
        assert_eq!(said, json!([]));
    }
}

#[test]
fn rows_leave_out_a_document_whose_class_the_policy_hides_from_plugins() {
    let (lent, [_, _, secret]) = with_three_documents();
    let said = lent
        .ask(&in_agents(), Method::AgentsRows, json!({}))
        .unwrap();
    assert!(!files_of(&said).contains(&secret));
    let asked = lent
        .ask(
            &in_agents(),
            Method::AgentsRows,
            json!({ "only": [secret] }),
        )
        .unwrap();
    assert_eq!(asked, json!([]));
}

#[test]
fn only_narrows_the_rows_and_never_widens_them() {
    let (lent, [rule, skill, secret]) = with_three_documents();
    let rows = |record: &Installed, only: Value| {
        files_of(
            &lent
                .ask(record, Method::AgentsRows, json!({ "only": only }))
                .unwrap(),
        )
    };
    assert_eq!(
        rows(&in_agents(), json!([rule])),
        std::slice::from_ref(&rule)
    );
    assert_eq!(rows(&in_agents(), json!([])), Vec::<String>::new());
    assert_eq!(
        rows(&in_agents(), json!(["not-a-file"])),
        Vec::<String>::new()
    );
    assert_eq!(
        rows(&in_agents(), json!([rule, skill, secret.clone()])),
        sorted(vec![rule.clone(), skill])
    );
    assert_eq!(rows(&status(), json!([rule, secret])), Vec::<String>::new());
}

#[test]
fn rows_with_odd_only_are_invalid() {
    let lent = lend(room());
    let many = vec!["a"; MOST_FILES + 1];
    for only in [
        json!("a"),
        json!(7),
        json!({}),
        json!(["a", 2]),
        json!([null]),
        json!(many),
    ] {
        assert_eq!(
            lent.ask(&in_agents(), Method::AgentsRows, json!({ "only": only })),
            Err(Refused::Invalid),
            "{only}"
        );
    }
    let most = vec!["a"; MOST_FILES];
    assert!(
        lent.ask(&in_agents(), Method::AgentsRows, json!({ "only": most }))
            .is_ok()
    );
}

#[test]
fn plan_with_odd_names_or_levels_is_invalid() {
    let lent = lend(room());
    let long = "a".repeat(LONGEST_NAME + 1);
    let wide = "é".repeat(LONGEST_NAME / 2 + 1);
    let cases = [
        json!({ "to": "global" }),
        json!({ "name": "x" }),
        json!({}),
        json!({ "name": "", "to": "global" }),
        json!({ "name": "x", "to": "" }),
        json!({ "name": "x", "from": "", "to": "global" }),
        json!({ "name": 5, "to": "global" }),
        json!({ "name": "x", "to": ["global"] }),
        json!({ "name": "x", "from": 1, "to": "global" }),
        json!({ "name": long, "to": "global" }),
        json!({ "name": "x", "to": long }),
        json!({ "name": wide, "to": "global" }),
    ];
    for args in cases {
        assert_eq!(
            lent.ask(&status(), Method::AgentsPlan, args.clone()),
            Err(Refused::Invalid),
            "{args}"
        );
    }
    let longest = "a".repeat(LONGEST_NAME);
    assert!(
        lent.ask(
            &status(),
            Method::AgentsPlan,
            json!({ "name": longest, "to": "global" })
        )
        .is_ok()
    );
}

fn elsewhere() -> Installed {
    status_and_docs(Reach::Folder(ulid::Ulid::generate().to_string()))
}

fn names_in(lent: &Lent, record: &Installed, key: &str, leaf: &str) -> Vec<String> {
    let said = lent.ask(record, Method::AgentsReaders, json!({})).unwrap();
    let mut found = Vec::new();
    for one in said[key].as_array().unwrap() {
        strings(&one[leaf], &mut found);
    }
    found.sort();
    found
}

fn clashing(hidden: bool) -> Lent {
    let (mut room, file) = kiro_room();
    put(&room.home.join(".kiro/skills/x/SKILL.md"), "By hand.\n");
    let said = reader_let(&room.session, &room.homes, HERE, "kiro", true).unwrap();
    assert_eq!(said[0].clashes, ["x"]);
    if hidden {
        hide_from_plugins(&mut room, &file);
    }
    lend(room)
}

fn falling_short(hidden: bool) -> Lent {
    let mut room = room();
    room.bring(&[]);
    let file = doc_here(&mut room, "codex", Kind::Skill, "x/SKILL.md", "Body.\n");
    assert_eq!(
        agent_skills::short_here(&room.session, &room.homes, HERE).len(),
        1
    );
    if hidden {
        hide_from_plugins(&mut room, &file);
    }
    lend(room)
}

#[test]
fn clashes_name_only_the_skills_whose_document_the_plugin_reads() {
    let lent = clashing(false);
    let clashes = |record: &Installed| names_in(&lent, record, "readers", "clashes");
    assert_eq!(clashes(&in_agents()), ["x"]);
    assert!(clashes(&status()).is_empty());
    assert!(clashes(&elsewhere()).is_empty());
    assert!(names_in(&clashing(true), &in_agents(), "readers", "clashes").is_empty());
}

#[test]
fn the_short_skills_name_only_those_whose_document_the_plugin_reads() {
    let lent = falling_short(false);
    let short = |record: &Installed| names_in(&lent, record, "short", "name");
    assert_eq!(short(&in_agents()), ["x"]);
    assert!(short(&status()).is_empty());
    assert!(short(&elsewhere()).is_empty());
    assert!(names_in(&falling_short(true), &in_agents(), "short", "name").is_empty());
}

#[test]
fn named_holds_the_files_and_skills_of_the_rows_the_plugin_reads() {
    let (lent, [rule, skill, _]) = with_three_documents();
    let named = |record: &Installed| Named::of(&rows(&lent.session, record, None));

    let all = named(&in_agents());
    assert_eq!(
        all.files.iter().cloned().collect::<Vec<_>>(),
        sorted(vec![rule, skill.clone()])
    );
    assert_eq!(all.skills.len(), 1);
    assert!(all.skills.contains("x"));
    for none in [named(&status()), named(&elsewhere())] {
        assert!(none.files.is_empty() && none.skills.is_empty());
    }
    assert!(!all.files.contains("not-a-file") && all.files.contains(&skill));
}

fn hook(file: Option<&str>, name: &str) -> HookMeter {
    let now = "2026-12-08T12:00:00Z".parse::<jiff::Timestamp>().unwrap();
    let runs: Vec<Run> = ["Ubuntu", "Debian"]
        .iter()
        .map(|seat| {
            let mut run = Run::asked(now, name, "claude", "before-tool");
            run.outcome = Outcome::Ran;
            run.took_ms = Some(20);
            run.distro = Some((*seat).to_owned());
            run
        })
        .collect();
    let mut meters = measured(&runs, now);
    assert_eq!(meters.len(), 1);
    let meter = meters.remove(0);
    assert_eq!(meter.seats.len(), 2);
    HookMeter {
        file: file.map(str::to_owned),
        meter,
    }
}

fn named_files(files: &[&str]) -> Named {
    Named {
        files: files.iter().map(|one| (*one).to_owned()).collect(),
        skills: BTreeSet::new(),
    }
}

fn wsl_told() -> Installed {
    let mut record = holding(vec![grant("platform.wsl", Reach::Everything)]);
    record.provenance = Provenance::Reviewed;
    record
}

fn all_hooks() -> Vec<HookMeter> {
    vec![
        hook(Some("a"), "kept"),
        hook(Some("b"), "other"),
        hook(None, "loose"),
    ]
}

#[test]
fn hooks_are_told_only_for_the_documents_named_and_never_without_a_file() {
    let told = hooks_told(all_hooks(), &wsl_told(), &named_files(&["a"]));
    let hooks: Vec<&str> = told.iter().map(|one| one.meter.hook.as_str()).collect();
    assert_eq!(hooks, ["kept"]);
    assert!(hooks_told(all_hooks(), &wsl_told(), &Named::default()).is_empty());
}

#[test]
fn the_seats_of_a_hook_are_told_only_with_platform_wsl_within_its_ceiling() {
    let named = named_files(&["a", "b"]);
    let with = hooks_told(all_hooks(), &wsl_told(), &named);
    assert_eq!(with.len(), 2);
    assert!(with.iter().all(|one| one.meter.seats.len() == 2));

    let loose = holding(vec![grant("platform.wsl", Reach::Everything)]);
    for record in [status(), loose] {
        let without = hooks_told(all_hooks(), &record, &named);
        assert_eq!(without.len(), 2);
        assert!(without.iter().all(|one| one.meter.seats.is_empty()));
    }
}

#[test]
fn a_call_stopped_before_never_runs_and_answers_cancelled() {
    let ran = std::cell::Cell::new(false);
    let said = unless_stopped(&|| true, || {
        ran.set(true);
        Ok(json!(1))
    });
    assert_eq!(said, Err(Refused::Cancelled));
    assert!(!ran.get());
}

#[test]
fn a_call_stopped_while_it_runs_loses_its_answer() {
    let stopped = std::cell::Cell::new(false);
    let said = unless_stopped(&|| stopped.get(), || {
        stopped.set(true);
        Ok(json!(1))
    });
    assert_eq!(said, Err(Refused::Cancelled));
}

#[test]
fn a_call_never_stopped_gives_its_answer_and_a_refusal_passes_through() {
    assert_eq!(unless_stopped(&|| false, || Ok(json!(1))), Ok(json!(1)));
    assert_eq!(
        unless_stopped(&|| false, || Err(Refused::Invalid)),
        Err(Refused::Invalid)
    );
}
