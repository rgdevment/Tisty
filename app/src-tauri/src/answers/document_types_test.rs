use std::collections::BTreeMap;

use serde_json::json;
use tisty_core::event::DeviceKind;
use tisty_core::{DeviceId, Event, Paths, Store};
use tisty_plugin::package::Package;
use tisty_plugin::record::{Installed, PACKAGES};
use tisty_plugin::trust::Provenance;

use super::*;

const KIND: &str = "kanban-board/minutes";
const ID: &str = "kanban-board";

fn cut_passed() -> Timestamp {
    POLICY_FROM + jiff::SignedDuration::from_hours(1)
}

fn paths(tmp: &tempfile::TempDir) -> Paths {
    let paths = Paths::new(tmp.path().join("data"), tmp.path().join("config"));
    std::fs::create_dir_all(paths.docs()).unwrap();
    paths
}

fn written(paths: &Paths, by: &str, op: Op) {
    Store::open(paths.store(), DeviceId(by.into()))
        .unwrap()
        .append_event(&Event::new(DeviceId(by.into()), cut_passed(), op))
        .unwrap();
}

// The log runs past the cut, so what the session writes next is dated past it too.
fn past_the_cut() -> (tempfile::TempDir, Session) {
    let tmp = tempfile::tempdir().unwrap();
    let paths = paths(&tmp);
    let me = tisty_core::Config::load_or_init(&paths)
        .unwrap()
        .device_id
        .0;
    written(&paths, &me, Op::DiaryAgents { open: false });
    let mut session = Session::at(paths).unwrap();
    session.config.plugins_community = Some(true);
    (tmp, session)
}

fn installs(session: &Session, proposes: serde_json::Value) {
    installs_titled(session, proposes, None, &[]);
}

fn installs_titled(
    session: &Session,
    proposes: serde_json::Value,
    title: Option<&str>,
    locales: &[(&str, &str)],
) {
    let mut one = json!({
        "kind": KIND,
            "marker": {"field": "kind", "value": KIND},
            "made_by": "person",
            "write": {"mode": "free", "signed": false, "rewrite": "yes", "attach": false},
            "policy": proposes,
    });
    if let Some(title) = title {
        one["title"] = json!(title);
    }
    let manifest = json!({
        "id": ID, "name": "Kanban", "version": "1.0.0", "api": "1.0.0",
        "description": "A board.",
        "author": {"name": "Ana", "url": "https://example.com"},
        "repository": "https://example.com/kanban", "license": "MIT", "tisty": ">=1.0.0",
        "platforms": ["windows", "macos", "linux"], "permissions": [], "contributes": {},
        "documents": [one],
    });
    let mut files = BTreeMap::from([(
        "manifest.json".to_owned(),
        manifest.to_string().into_bytes(),
    )]);
    for (path, text) in locales {
        files.insert((*path).to_owned(), text.as_bytes().to_vec());
    }
    let record = Installed {
        id: ID.to_owned(),
        name: "Kanban".to_owned(),
        version: "1.0.0".to_owned(),
        api: "1.0.0".to_owned(),
        print: Package::from_contents(files.clone()).unwrap().print(),
        provenance: Provenance::Listed,
        sealed_by: None,
        declared: Vec::new(),
        granted: Vec::new(),
        guides: BTreeMap::new(),
        linked: Vec::new(),
        stated: tisty_plugin::runs::Stated::default(),
    };
    let cache = session.paths.plugins();
    let folder = cache.join(PACKAGES).join(ID);
    std::fs::create_dir_all(&folder).unwrap();
    for (path, bytes) in &files {
        let at = folder.join(path);
        std::fs::create_dir_all(at.parent().unwrap()).unwrap();
        std::fs::write(at, bytes).unwrap();
    }
    let records = cache.join(RECORDS);
    std::fs::create_dir_all(&records).unwrap();
    std::fs::write(
        records.join(format!("{ID}.json")),
        serde_json::to_vec(&record).unwrap(),
    )
    .unwrap();
}

fn decision(agents: Agents) -> Proposal {
    Proposal {
        agents: Some(agents),
        share: Some(Share::Never),
        plugins: Some(Plugins::Own),
        indices: Some(vec!["brain".into(), "review".into()]),
        notes: Some(false),
    }
}

fn policy_words(session: &Session) -> usize {
    Store::open(session.paths.store(), session.config.device_id.clone())
        .unwrap()
        .read_all()
        .unwrap()
        .iter()
        .filter(|one| matches!(one.op, Op::DocPolicy(_)))
        .count()
}

fn read(session: &Session, now: Timestamp) -> DocumentTypes {
    read_by(session, now, &|_, _| true)
}

fn set(session: &mut Session, kind: &str, decided: &Proposal, now: Timestamp) -> Answer<()> {
    set_by(session, kind, decided, now, &|_, _| true)
}

fn row(session: &Session) -> TypeRow {
    read(session, cut_passed())
        .types
        .into_iter()
        .find(|one| one.kind == KIND)
        .unwrap()
}

#[test]
fn what_a_plugin_proposes_is_shown_and_rules_nothing_until_the_person_decides() {
    let (_tmp, session) = past_the_cut();
    installs(&session, json!({ "agents": "closed", "share": "never" }));

    let shown = row(&session);

    assert_eq!(shown.plugin.as_deref(), Some("Kanban"));
    assert_eq!(shown.proposed.unwrap().agents, Some(Agents::Closed));
    assert!(!shown.decided);
    assert_eq!(shown.rules.agents, Some(Agents::Open));
    assert_eq!(shown.rules.share, Some(Share::Yes));
    assert_eq!(policy_words(&session), 0);
}

#[test]
fn a_plugin_nothing_backs_declares_no_type_of_document() {
    let (_tmp, mut session) = past_the_cut();
    installs(&session, json!({ "agents": "closed", "share": "never" }));

    assert_eq!(row(&session).plugin.as_deref(), Some("Kanban"));
    assert!(super::read(&session, cut_passed()).types.is_empty());
    let refused = super::set(&mut session, KIND, &decision(Agents::Closed), cut_passed());
    assert_eq!(refused.unwrap_err().code, "typeGone");
}

#[test]
fn deciding_writes_one_policy_word_with_the_five_axes() {
    let (_tmp, mut session) = past_the_cut();
    installs(&session, json!({}));

    set(&mut session, KIND, &decision(Agents::Closed), cut_passed()).unwrap();

    assert_eq!(policy_words(&session), 1);
    let said = session.state.policies.kinds[KIND];
    assert_eq!(
        said.agents,
        Some(tisty_core::api::documents::policy::Agents::Closed)
    );
    assert_eq!(
        said.share,
        Some(tisty_core::api::documents::policy::Share::Never)
    );
    assert_eq!(
        said.plugins,
        Some(tisty_core::api::documents::policy::Plugins::Own)
    );
    assert_eq!(said.notes, Some(false));
    let indices = said.indices.unwrap();
    assert!(indices.brain && indices.review && !indices.alike && !indices.forgotten);
    let now = row(&session);
    assert!(now.decided);
    assert_eq!(now.rules, decision(Agents::Closed));
}

#[test]
fn saving_the_same_decision_again_writes_nothing() {
    let (_tmp, mut session) = past_the_cut();
    installs(&session, json!({}));
    set(&mut session, KIND, &decision(Agents::Ask), cut_passed()).unwrap();

    set(&mut session, KIND, &decision(Agents::Ask), cut_passed()).unwrap();
    assert_eq!(policy_words(&session), 1);

    set(&mut session, KIND, &decision(Agents::Open), cut_passed()).unwrap();
    assert_eq!(policy_words(&session), 2);
}

#[test]
fn a_decision_that_is_refused_says_why_and_writes_nothing() {
    let (_tmp, mut session) = past_the_cut();
    installs(&session, json!({}));
    let mut no_axis = decision(Agents::Open);
    no_axis.share = None;
    let mut no_indices = decision(Agents::Open);
    no_indices.indices = None;
    let mut unknown = decision(Agents::Open);
    unknown.indices = Some(vec!["brain".into(), "telepathy".into()]);

    let code = |session: &mut Session, kind: &str, said: &Proposal, at: Timestamp| {
        set(session, kind, said, at).unwrap_err().code
    };
    assert_eq!(
        code(
            &mut session,
            "ghost/none",
            &decision(Agents::Open),
            cut_passed()
        ),
        "typeGone"
    );
    assert_eq!(code(&mut session, KIND, &no_axis, cut_passed()), "invalid");
    assert_eq!(
        code(&mut session, KIND, &no_indices, cut_passed()),
        "invalid"
    );
    assert_eq!(code(&mut session, KIND, &unknown, cut_passed()), "invalid");
    let early = POLICY_FROM - jiff::SignedDuration::from_hours(24);
    assert_eq!(
        code(&mut session, KIND, &decision(Agents::Open), early),
        "policyNotYet"
    );
    assert_eq!(policy_words(&session), 0);
}

#[test]
fn a_computer_still_behind_holds_the_decision_back() {
    let tmp = tempfile::tempdir().unwrap();
    let paths = paths(&tmp);
    let me = tisty_core::Config::load_or_init(&paths)
        .unwrap()
        .device_id
        .0;
    written(&paths, &me, Op::DiaryAgents { open: false });
    written(
        &paths,
        "dev_laptop",
        Op::DeviceJoin {
            d: DeviceId("dev_laptop".into()),
            k: Some(DeviceKind::Machine),
            p: None,
        },
    );
    let mut session = Session::at(paths).unwrap();
    session.config.plugins_community = Some(true);
    installs(&session, json!({}));
    assert_eq!(read(&session, cut_passed()).behind.len(), 1);

    let refused = set(&mut session, KIND, &decision(Agents::Open), cut_passed()).unwrap_err();

    assert_eq!(refused.code, "policyBehind");
    assert_eq!(policy_words(&session), 0);
}

#[test]
fn a_type_decided_stays_listed_and_changeable_once_its_plugin_is_gone() {
    let (_tmp, mut session) = past_the_cut();
    installs(&session, json!({ "agents": "open" }));
    set(&mut session, KIND, &decision(Agents::Closed), cut_passed()).unwrap();
    std::fs::remove_file(
        session
            .paths
            .plugins()
            .join(RECORDS)
            .join(format!("{ID}.json")),
    )
    .unwrap();

    let left = row(&session);
    assert_eq!(left.plugin, None);
    assert_eq!(left.proposed, None);
    assert!(left.decided);

    set(&mut session, KIND, &decision(Agents::Ask), cut_passed()).unwrap();
    assert_eq!(row(&session).rules.agents, Some(Agents::Ask));
    assert_eq!(policy_words(&session), 2);
}

#[test]
fn a_type_nobody_decided_and_nobody_declares_is_not_listed() {
    let (_tmp, session) = past_the_cut();
    assert!(read(&session, cut_passed()).types.is_empty());
}

#[test]
fn a_new_proposal_in_the_package_changes_what_is_shown_and_never_what_was_decided() {
    let (_tmp, mut session) = past_the_cut();
    installs(&session, json!({ "agents": "open" }));
    set(&mut session, KIND, &decision(Agents::Closed), cut_passed()).unwrap();

    installs(
        &session,
        json!({ "agents": "open", "share": "yes", "notes": true }),
    );

    let now = row(&session);
    assert_eq!(now.proposed.unwrap().notes, Some(true));
    assert_eq!(now.rules, decision(Agents::Closed));
    assert_eq!(policy_words(&session), 1);
}

#[test]
fn the_cut_is_told_only_before_it() {
    let (_tmp, session) = past_the_cut();
    let early = POLICY_FROM - jiff::SignedDuration::from_hours(24);
    assert_eq!(read(&session, early).from, Some(POLICY_FROM.to_string()));
    assert_eq!(read(&session, cut_passed()).from, None);
}

#[test]
fn a_title_in_the_manifest_and_another_in_a_locale_both_reach_the_row() {
    let (_tmp, session) = past_the_cut();
    let es = format!(r#"{{"documents":{{"{KIND}":"Actas"}}}}"#);
    installs_titled(
        &session,
        json!({}),
        Some("Minutes"),
        &[("locales/es.json", &es)],
    );

    let shown = row(&session);

    assert_eq!(shown.title.as_deref(), Some("Minutes"));
    assert_eq!(shown.titles.len(), 1);
    assert_eq!(shown.titles["es"], "Actas");
}

#[test]
fn a_type_whose_plugin_is_gone_has_no_title_and_no_titles() {
    let (_tmp, mut session) = past_the_cut();
    let es = format!(r#"{{"documents":{{"{KIND}":"Actas"}}}}"#);
    installs_titled(
        &session,
        json!({}),
        Some("Minutes"),
        &[("locales/es.json", &es)],
    );
    set(&mut session, KIND, &decision(Agents::Closed), cut_passed()).unwrap();
    std::fs::remove_file(
        session
            .paths
            .plugins()
            .join(RECORDS)
            .join(format!("{ID}.json")),
    )
    .unwrap();

    let left = row(&session);

    assert_eq!(left.title, None);
    assert!(left.titles.is_empty());
}
