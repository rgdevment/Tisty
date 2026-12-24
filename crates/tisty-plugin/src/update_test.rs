use std::collections::BTreeMap;

use super::*;
use crate::admit;
use crate::manifest::Reach;
use crate::package::Package;
use crate::trust::Provenance;

fn contents_with(
    id: &str,
    version: &str,
    permissions: &str,
    extra: &str,
) -> BTreeMap<String, Vec<u8>> {
    let kinds: Vec<&str> = permissions
        .split(r#""kind":""#)
        .skip(1)
        .filter_map(|rest| rest.split('"').next())
        .collect();
    let sheets: Vec<String> = kinds
        .iter()
        .map(|kind| format!(r#"{{"kind":"{kind}","entry":"sheet.html","layout":"own"}}"#))
        .collect();
    let contributes = format!(r#"{{"sheets":[{}]}}"#, sheets.join(","));
    let manifest = format!(
        r#"{{"id":"{id}","name":"Kanban","version":"{version}","api":"1.0.0","description":"A board.","author":{{"name":"Ana","url":"https://example.com"}},"repository":"https://example.com/kanban","license":"MIT","tisty":">=1.0.0","platforms":["windows","macos","linux"],"permissions":[{permissions}],"contributes":{contributes}{extra}}}"#
    );
    let mut all = BTreeMap::new();
    all.insert("manifest.json".to_owned(), manifest.into_bytes());
    all.insert("app.js".to_owned(), b"x".to_vec());
    if !kinds.is_empty() {
        all.insert("sheet.html".to_owned(), b"x".to_vec());
    }
    all
}

fn admitted(id: &str, version: &str, permissions: &[&str], seal: Provenance) -> Admission {
    admitted_with(id, version, permissions, seal, "")
}

fn admitted_with(
    id: &str,
    version: &str,
    permissions: &[&str],
    seal: Provenance,
    extra: &str,
) -> Admission {
    let contents = contents_with(id, version, &permissions.join(","), extra);
    admit(&Package::from_contents(contents).unwrap(), seal).unwrap()
}

fn perm(id: &str, required: bool) -> String {
    format!(r#"{{"id":"{id}","why":"It needs it.","required":{required}}}"#)
}

use crate::install::{Path, choose};

fn ids(grants: &[Grant]) -> Vec<&str> {
    grants.iter().map(|one| one.id.as_str()).collect()
}

fn loose(version: &str, permissions: &[&str]) -> Admission {
    admitted("kanban-board", version, permissions, Provenance::Loose)
}

fn listed_at(version: &str, permissions: &[&str]) -> Admission {
    admitted("kanban-board", version, permissions, Provenance::Listed)
}

fn installed(admission: &Admission, path: Path) -> Installed {
    choose(admission, path, true, &[]).unwrap().unwrap()
}

fn paused(result: Result<Update, Refusal>) -> Paused {
    match result.unwrap() {
        Update::Paused(paused) => paused,
        Update::Ready(_) => panic!("expected the update to pause"),
    }
}

fn ready(result: Result<Update, Refusal>) -> Installed {
    match result.unwrap() {
        Update::Ready(record) => record,
        Update::Paused(_) => panic!("expected the update to be ready"),
    }
}

#[test]
fn the_same_permissions_update_straight_away_keeping_what_was_granted() {
    let (a, b) = (perm("store.own", true), perm("tasks.write", false));
    let was = installed(&loose("1.0.0", &[&a, &b]), Path::All);
    let incoming = loose("1.1.0", &[&a, &b]);

    let record = ready(update(&was, &incoming));

    assert_eq!(ids(&record.granted), ["store.own", "tasks.write"]);
    assert_eq!(record.version, "1.1.0");
    assert_eq!(record.print, incoming.print());
    assert_ne!(record.print, was.print);
}

#[test]
fn a_new_optional_permission_pauses_with_that_ask() {
    let (a, b) = (perm("store.own", true), perm("tasks.write", false));
    let was = installed(&loose("1.0.0", &[&a]), Path::All);

    let paused = paused(update(&was, &loose("1.1.0", &[&a, &b])));

    assert_eq!(ids(&paused.asks), ["tasks.write"]);
    assert!(!paused.asks[0].required);
    assert_eq!(ids(&paused.record.granted), ["store.own"]);
}

#[test]
fn a_new_required_permission_pauses_with_that_ask() {
    let (a, b) = (perm("store.own", true), perm("tasks.write", true));
    let was = installed(&loose("1.0.0", &[&a]), Path::All);

    let paused = paused(update(&was, &loose("1.1.0", &[&a, &b])));

    assert_eq!(ids(&paused.asks), ["tasks.write"]);
    assert!(paused.asks[0].required);
}

#[test]
fn an_optional_refused_at_install_stays_refused_without_asking() {
    let (a, b) = (perm("store.own", true), perm("tasks.write", false));
    let was = installed(&loose("1.0.0", &[&a, &b]), Path::RequiredOnly);

    let record = ready(update(&was, &loose("1.1.0", &[&a, &b])));

    assert_eq!(ids(&record.granted), ["store.own"]);
}

#[test]
fn an_optional_refused_at_install_that_turns_required_is_asked() {
    let (a, b) = (perm("store.own", true), perm("tasks.write", false));
    let was = installed(&loose("1.0.0", &[&a, &b]), Path::RequiredOnly);
    let now = perm("tasks.write", true);

    let paused = paused(update(&was, &loose("1.1.0", &[&a, &now])));

    assert_eq!(ids(&paused.asks), ["tasks.write"]);
}

#[test]
fn a_folder_widened_to_the_whole_workspace_is_asked() {
    let narrow = r#"{"id":"docs.read","why":"It needs it.","required":true,"folder":"A"}"#;
    let wide = perm("docs.read", true);
    let was = installed(&loose("1.0.0", &[narrow]), Path::All);

    let paused = paused(update(&was, &loose("1.1.0", &[&wide])));

    assert_eq!(ids(&paused.asks), ["docs.read"]);
    assert!(paused.record.granted.is_empty());
}

#[test]
fn an_optional_folder_widened_to_the_whole_workspace_is_asked_too() {
    let narrow = r#"{"id":"docs.read","why":"It needs it.","required":false,"folder":"A"}"#;
    let wide = perm("docs.read", false);
    let was = installed(&loose("1.0.0", &[narrow]), Path::All);

    let paused = paused(update(&was, &loose("1.1.0", &[&wide])));

    assert_eq!(ids(&paused.asks), ["docs.read"]);
    assert!(paused.record.granted.is_empty());
}

#[test]
fn more_network_hosts_are_asked() {
    let few = r#"{"id":"network.fetch","why":"It needs it.","required":true,"hosts":["a.com"]}"#;
    let more =
        r#"{"id":"network.fetch","why":"It needs it.","required":true,"hosts":["a.com","b.com"]}"#;
    let was = installed(&listed_at("1.0.0", &[few]), Path::All);

    let paused = paused(update(&was, &listed_at("1.1.0", &[more])));

    assert_eq!(ids(&paused.asks), ["network.fetch"]);
}

#[test]
fn a_permission_dropped_in_the_update_is_no_longer_granted() {
    let (a, b) = (perm("store.own", true), perm("tasks.write", false));
    let was = installed(&loose("1.0.0", &[&a, &b]), Path::All);

    let record = ready(update(&was, &loose("1.1.0", &[&a])));

    assert_eq!(ids(&record.granted), ["store.own"]);
    assert_eq!(ids(&record.declared), ["store.own"]);
}

#[test]
fn an_optional_permission_turned_required_keeps_its_grant_without_asking() {
    let (a, b) = (perm("store.own", true), perm("tasks.write", false));
    let was = installed(&loose("1.0.0", &[&a, &b]), Path::All);
    let now = perm("tasks.write", true);

    let record = ready(update(&was, &loose("1.1.0", &[&a, &now])));

    assert_eq!(ids(&record.granted), ["store.own", "tasks.write"]);
}

#[test]
fn an_update_for_another_plugin_is_refused() {
    let a = perm("store.own", true);
    let was = installed(&loose("1.0.0", &[&a]), Path::All);
    let other = admitted("other-board", "2.0.0", &[&a], Provenance::Loose);

    assert_eq!(
        update(&was, &other),
        Err(Refusal::OtherPlugin("other-board".to_owned()))
    );
}

#[test]
fn the_same_or_a_lower_version_is_not_newer() {
    let a = perm("store.own", true);
    let was = installed(&loose("1.2.0", &[&a]), Path::All);

    assert_eq!(
        update(&was, &loose("1.2.0", &[&a])),
        Err(Refusal::NotNewer("1.2.0".to_owned()))
    );
    assert_eq!(
        update(&was, &loose("1.1.0", &[&a])),
        Err(Refusal::NotNewer("1.1.0".to_owned()))
    );
    assert_eq!(
        update(&was, &loose("1.2.0+again", &[&a])),
        Err(Refusal::NotNewer("1.2.0+again".to_owned()))
    );
}

#[test]
fn a_loose_update_over_a_listed_install_is_refused() {
    let a = perm("store.own", true);
    let was = installed(&listed_at("1.0.0", &[&a]), Path::All);

    assert_eq!(
        update(&was, &loose("1.1.0", &[&a])),
        Err(Refusal::LowerProvenance {
            installed: Provenance::Listed,
            incoming: Provenance::Loose,
        })
    );
}

#[test]
fn an_optional_left_off_can_be_allowed_later_within_the_ceiling() {
    let (a, b) = (perm("store.own", true), perm("tasks.write", false));
    let record = installed(&listed_at("1.0.0", &[&a, &b]), Path::RequiredOnly);
    let off = record.off()[0].clone();

    let record = allow(record, &off, false).unwrap();

    assert_eq!(ids(&record.granted), ["store.own", "tasks.write"]);
    assert!(record.off().is_empty());
    assert_eq!(
        allow(record, &off, false),
        Err(Refusal::NotOffered("tasks.write".to_owned()))
    );
}

#[test]
fn an_optional_over_the_ceiling_cannot_be_allowed() {
    let (a, b) = (perm("store.own", true), perm("sync.run", false));
    let mut admission = loose("1.0.0", &[&a, &b]);
    admission.withheld.extend(admission.offered.pop());
    let mut record = installed(&admission, Path::All);
    record.declared[1].id = "docs.protect".to_owned();
    let over = record.declared[1].clone();

    assert!(record.off().is_empty());
    assert_eq!(
        allow(record, &over, true),
        Err(Refusal::NotOffered("docs.protect".to_owned()))
    );
}

#[test]
fn allowing_a_risky_optional_needs_the_warning() {
    let (a, b) = (perm("store.own", true), perm("sync.run", false));
    let record = installed(&listed_at("1.0.0", &[&a, &b]), Path::RequiredOnly);
    let off = record.off()[0].clone();

    assert_eq!(
        allow(record.clone(), &off, false),
        Err(Refusal::WarningUnread("sync.run".to_owned()))
    );
    assert!(allow(record, &off, true).is_ok());
}

fn changing_tisty(version: &str, permissions: &[&str]) -> Admission {
    admitted(
        "kanban-board",
        version,
        permissions,
        Provenance::ReviewedToChangeTisty,
    )
}

#[test]
fn a_new_required_permission_still_pauses_a_plugin_reviewed_to_change_tisty() {
    let (a, b) = (perm("store.own", true), perm("platform.wsl", true));
    let was = installed(&changing_tisty("1.0.0", &[&a]), Path::All);
    assert_eq!(was.provenance, Provenance::ReviewedToChangeTisty);

    let paused = paused(update(&was, &changing_tisty("1.1.0", &[&a, &b])));

    assert_eq!(ids(&paused.asks), ["platform.wsl"]);
    assert_eq!(ids(&paused.record.granted), ["store.own"]);
}

#[test]
fn one_more_network_host_pauses_a_plugin_reviewed_to_change_tisty() {
    let few = r#"{"id":"network.fetch","why":"It needs it.","required":true,"hosts":["a.com"]}"#;
    let more =
        r#"{"id":"network.fetch","why":"It needs it.","required":true,"hosts":["a.com","b.com"]}"#;
    let was = installed(&changing_tisty("1.0.0", &[few]), Path::All);

    let paused = paused(update(&was, &changing_tisty("1.1.0", &[more])));

    assert_eq!(ids(&paused.asks), ["network.fetch"]);
}

const SKILLS: &str = "{home}/.claude/skills/**";
const AGENTS: &str = "{env:CODEX_HOME}/skills/**";
const PROMPTS: &str = "{env:CODEX_HOME}/prompts/**";

fn linking(version: &str, named: &[&str]) -> Admission {
    let list = named
        .iter()
        .map(|one| format!("\"{one}\""))
        .collect::<Vec<_>>()
        .join(",");
    admitted_with(
        "kanban-board",
        version,
        &[&perm("linked.read", true)],
        Provenance::ReviewedToChangeTisty,
        &format!(r#","linked":[{list}]"#),
    )
}

fn approved(named: &[&str], approve: &[&str]) -> Installed {
    let mut record = installed(&linking("1.0.0", named), Path::All);
    let named: Vec<String> = named.iter().map(|one| (*one).to_owned()).collect();
    let approve: Vec<String> = approve.iter().map(|one| (*one).to_owned()).collect();
    record.approve_linked(&named, &approve).unwrap();
    record
}

#[test]
fn an_update_keeps_the_approved_linked_patterns_the_new_manifest_still_names() {
    let was = approved(&[SKILLS, AGENTS], &[SKILLS, AGENTS]);

    let record = ready(update(&was, &linking("1.1.0", &[SKILLS, AGENTS])));

    assert_eq!(record.linked, was.linked);
    assert_eq!(record.linked.len(), 2);
}

#[test]
fn an_update_drops_the_approved_linked_patterns_the_new_manifest_no_longer_names() {
    let was = approved(&[SKILLS, AGENTS], &[SKILLS, AGENTS]);

    let record = ready(update(&was, &linking("1.1.0", &[AGENTS])));

    assert_eq!(record.linked, [AGENTS]);
}

#[test]
fn an_update_does_not_approve_a_linked_pattern_it_newly_adds() {
    let was = approved(&[SKILLS], &[SKILLS]);

    let record = ready(update(&was, &linking("1.1.0", &[SKILLS, PROMPTS])));

    assert_eq!(record.linked, [SKILLS]);
}

#[test]
fn an_update_of_a_plugin_with_nothing_approved_approves_nothing() {
    let was = approved(&[SKILLS], &[]);

    let record = ready(update(&was, &linking("1.1.0", &[SKILLS, PROMPTS])));

    assert!(record.linked.is_empty());
}

#[test]
fn an_update_keeps_the_list_or_folder_the_person_chose_for_a_grant() {
    let (a, b) = (perm("store.own", true), perm("tasks.write", false));
    let mut was = installed(&loose("1.0.0", &[&a, &b]), Path::All);
    was.granted[1].within = Some("list-7".to_owned());

    let record = ready(update(&was, &loose("1.1.0", &[&a, &b])));

    assert_eq!(record.granted[0].within, None);
    assert_eq!(record.granted[1].within.as_deref(), Some("list-7"));
}

#[test]
fn an_optional_grant_that_turned_required_keeps_its_choice_and_takes_the_new_required() {
    let (a, b) = (perm("store.own", true), perm("tasks.write", false));
    let mut was = installed(&loose("1.0.0", &[&a, &b]), Path::All);
    was.granted[1].within = Some("list-7".to_owned());
    let now = perm("tasks.write", true);

    let record = ready(update(&was, &loose("1.1.0", &[&a, &now])));

    assert_eq!(record.granted[1].within.as_deref(), Some("list-7"));
    assert!(record.granted[1].required);
}

#[test]
fn a_grant_whose_reach_changed_does_not_inherit_the_old_choice() {
    let narrow = r#"{"id":"docs.read","why":"It needs it.","required":true,"folder":"A"}"#;
    let other = r#"{"id":"docs.read","why":"It needs it.","required":true,"folder":"B"}"#;
    let mut was = installed(&loose("1.0.0", &[narrow]), Path::All);
    was.granted[0].within = Some("folder-a".to_owned());

    let paused = paused(update(&was, &loose("1.1.0", &[other])));

    assert_eq!(ids(&paused.asks), ["docs.read"]);
    assert_eq!(paused.asks[0].within, None);
    assert!(paused.record.granted.is_empty());
}

#[test]
fn an_update_keeps_what_the_new_manifest_states_and_drops_the_old_whys() {
    let was_says = r#"{"id":"store.own","why":"Old reason.","required":true}"#;
    let now_says = r#"{"id":"store.own","why":"New reason.","required":true}"#;
    let was = installed(&loose("1.0.0", &[was_says]), Path::All);
    assert_eq!(was.stated.whys[0].why, "Old reason.");

    let record = ready(update(&was, &loose("1.1.0", &[now_says])));

    assert_eq!(record.stated.whys.len(), 1);
    assert_eq!(record.stated.whys[0].why, "New reason.");
    assert_eq!(record.stated.why(&record.granted[0]), Some("New reason."));
}

#[test]
fn a_paused_update_carries_the_whys_of_the_new_version() {
    let a = perm("store.own", true);
    let asked = r#"{"id":"tasks.write","why":"To add your tasks.","required":true}"#;
    let was = installed(&loose("1.0.0", &[&a]), Path::All);

    let paused = paused(update(&was, &loose("1.1.0", &[&a, asked])));

    assert_eq!(
        paused.record.stated.why(&paused.asks[0]),
        Some("To add your tasks.")
    );
}

fn showing(id: &str, kind: &str, required: bool) -> String {
    format!(r#"{{"id":"{id}","why":"It shows them.","required":{required},"kind":"{kind}"}}"#)
}

#[test]
fn an_update_that_starts_asking_to_show_a_kind_of_tisty_is_held_for_approval() {
    let was = installed(&listed_at("1.0.0", &[]), Path::All);
    let asked = showing("ui.sheets-others", "diary", true);

    let paused = paused(update(&was, &listed_at("1.1.0", &[&asked])));

    assert_eq!(ids(&paused.asks), ["ui.sheets-others"]);
    assert_eq!(paused.asks[0].reach, Reach::Type("diary".to_owned()));
    assert!(paused.record.granted.is_empty());
}

#[test]
fn an_update_asking_for_the_other_kind_of_tisty_is_held_though_the_first_was_granted() {
    let diary = showing("ui.sheets-others", "diary", true);
    let ideas = showing("ui.sheets-others", "ideas", true);
    let was = installed(&listed_at("1.0.0", &[&diary]), Path::All);

    let paused = paused(update(&was, &listed_at("1.1.0", &[&diary, &ideas])));

    assert_eq!(paused.asks.len(), 1);
    assert_eq!(paused.asks[0].reach, Reach::Type("ideas".to_owned()));
    assert_eq!(paused.record.granted.len(), 1);
    assert_eq!(
        paused.record.granted[0].reach,
        Reach::Type("diary".to_owned())
    );
}

#[test]
fn an_update_keeping_the_kind_of_tisty_it_held_goes_straight_through() {
    let diary = showing("ui.sheets-others", "diary", true);
    let was = installed(&listed_at("1.0.0", &[&diary]), Path::All);

    let record = ready(update(&was, &listed_at("1.1.0", &[&diary])));

    assert_eq!(record.granted.len(), 1);
}

#[test]
fn a_required_permission_the_person_took_back_stays_so_through_an_update() {
    let mut before = installed(&loose("1.0.0", &[&perm("tasks.read", true)]), Path::All);
    before.granted.clear();

    let after = ready(update(
        &before,
        &loose("1.1.0", &[&perm("tasks.read", true)]),
    ));

    assert!(after.granted.is_empty());
    assert_eq!(after.version, "1.1.0");
}

#[test]
fn a_required_permission_given_back_is_required_as_before() {
    let whole = installed(&loose("1.0.0", &[&perm("tasks.read", true)]), Path::All);
    let mut short = whole.clone();
    let taken = short.granted.remove(0);

    assert_eq!(allow(short, &taken, false), Ok(whole));
}

fn hosts(all: &[&str], required: bool) -> String {
    let all = serde_json::to_string(all).unwrap();
    format!(r#"{{"id":"network.fetch","why":"It needs it.","required":{required},"hosts":{all}}}"#)
}

fn news(was: &Installed, next: &Admission) -> Incoming {
    incoming(was, "Ana", next).unwrap()
}

#[test]
fn the_same_or_less_asks_nothing_of_the_person_and_keeps_what_was_given() {
    let (own, two) = (perm("store.own", true), hosts(&["a.com", "b.com"], true));
    let was = installed(&loose("1.0.0", &[&own, &two]), Path::All);

    for less in [
        &two,
        &hosts(&["b.com", "a.com"], true),
        &hosts(&["b.com"], true),
    ] {
        let news = news(&was, &loose("1.1.0", &[&own, less]));

        assert!(news.asks.is_empty() && news.offers.is_empty(), "{less}");
        assert_eq!(ids(&news.record.granted), ["store.own", "network.fetch"]);
    }
}

#[test]
fn one_more_host_is_asked_for_whether_it_is_needed_or_not() {
    let (own, one) = (perm("store.own", true), hosts(&["a.com"], true));
    let was = installed(&loose("1.0.0", &[&own, &one]), Path::All);
    let more = |required| {
        news(
            &was,
            &loose("1.1.0", &[&own, &hosts(&["a.com", "b.com"], required)]),
        )
    };

    assert_eq!(ids(&more(true).asks), ["network.fetch"]);
    assert_eq!(ids(&more(false).offers), ["network.fetch"]);
}

#[test]
fn a_new_optional_is_offered_and_one_already_left_off_is_not_asked_again() {
    let (own, write) = (perm("store.own", true), perm("tasks.write", false));
    let was = installed(&loose("1.0.0", &[&own, &write]), Path::RequiredOnly);
    let read = perm("tasks.read", false);

    let news = news(&was, &loose("1.1.0", &[&own, &write, &read]));

    assert!(news.asks.is_empty());
    assert_eq!(ids(&news.offers), ["tasks.read"]);
    let record = news.answered(&[], &[]).unwrap();
    assert_eq!(ids(&record.granted), ["store.own"]);
}

#[test]
fn what_is_new_is_answered_one_by_one_and_each_risk_accepted() {
    let own = perm("store.own", true);
    let was = installed(&loose("1.0.0", &[&own]), Path::All);
    let next = loose(
        "1.1.0",
        &[&own, &hosts(&["a.com"], true), &perm("tasks.read", false)],
    );
    let news = news(&was, &next);
    let (net, read) = (news.asks.clone(), news.offers.clone());
    let answered = |taken: &[Grant], accepted: &[Grant]| news.clone().answered(taken, accepted);

    assert_eq!(
        answered(&[], &[]),
        Err(Refusal::NotOffered("network.fetch".to_owned()))
    );
    assert_eq!(
        answered(&net, &[]),
        Err(Refusal::WarningUnread("network.fetch".to_owned()))
    );
    let strange = Grant {
        id: "processes.run".to_owned(),
        ..read[0].clone()
    };
    assert_eq!(
        answered(&[net[0].clone(), strange], &net),
        Err(Refusal::NotOffered("processes.run".to_owned()))
    );
    let both = [net.clone(), read].concat();
    assert_eq!(
        ids(&answered(&both, &net).unwrap().granted),
        ["store.own", "network.fetch", "tasks.read"]
    );
}

#[test]
fn one_by_another_author_never_takes_its_place() {
    let own = perm("store.own", true);
    let was = installed(&loose("1.0.0", &[&own]), Path::All);

    assert_eq!(
        incoming(&was, "Leo", &loose("1.1.0", &[&own])),
        Err(Refusal::OtherAuthor("Ana".to_owned()))
    );
}

fn own(version: &str, permissions: &[&str], sealed: bool) -> Admission {
    let mut admission = admitted(
        "agents",
        version,
        permissions,
        Provenance::ReviewedToChangeTisty,
    );
    admission.sealed_by = sealed.then(|| "a".repeat(64));
    admission
}

#[test]
fn one_of_tistys_own_goes_back_only_where_neither_has_a_seal() {
    let a = perm("store.own", true);
    for (was, next, goes_back) in [
        (false, false, true),
        (false, true, false),
        (true, false, false),
        (true, true, false),
    ] {
        let was = installed(&own("2.0.0", &[&a], was), Path::All);
        let back = update(&was, &own("1.0.0", &[&a], next));
        let same = update(&was, &own("2.0.0", &[&a], next));
        let ahead = update(&was, &own("3.0.0", &[&a], next));

        assert_eq!(back.is_ok(), goes_back, "{was:?}");
        assert_eq!(same, Err(Refusal::NotNewer("2.0.0".to_owned())));
        assert_eq!(ready(ahead).version, "3.0.0");
    }
}

#[test]
fn one_of_tistys_own_from_the_index_waits_for_an_answer_to_what_it_newly_asks() {
    let (a, b) = (perm("store.own", true), perm("tasks.write", true));
    let was = installed(&own("1.0.0", &[&a], false), Path::All);
    let next = own("1.1.0", &[&a, &b], true);

    assert_eq!(ids(&paused(update(&was, &next)).asks), ["tasks.write"]);
    assert!(news(&was, &next).answered(&[], &[]).is_err());
}
