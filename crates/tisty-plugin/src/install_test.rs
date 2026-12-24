use std::collections::BTreeMap;

use super::*;
use crate::admit;
use crate::package::Package;
use crate::trust::Provenance;

fn contents(id: &str, version: &str, permissions: &str) -> BTreeMap<String, Vec<u8>> {
    let manifest = format!(
        r#"{{"id":"{id}","name":"Kanban","version":"{version}","api":"1.0.0","description":"A board.","author":{{"name":"Ana","url":"https://example.com"}},"repository":"https://example.com/kanban","license":"MIT","tisty":">=1.0.0","platforms":["windows","macos","linux"],"permissions":[{permissions}],"contributes":{{}}}}"#
    );
    let mut all = BTreeMap::new();
    all.insert("manifest.json".to_owned(), manifest.into_bytes());
    all.insert("app.js".to_owned(), b"x".to_vec());
    all.insert("index.html".to_owned(), b"<html>".to_vec());
    all
}

fn admitted(id: &str, version: &str, permissions: &[&str], seal: Provenance) -> Admission {
    let package = Package::from_contents(contents(id, version, &permissions.join(","))).unwrap();
    admit(&package, seal).unwrap()
}

fn perm(id: &str, required: bool) -> String {
    format!(r#"{{"id":"{id}","why":"It needs it.","required":{required}}}"#)
}

fn ids(grants: &[Grant]) -> Vec<&str> {
    grants.iter().map(|one| one.id.as_str()).collect()
}

fn loose(permissions: &[&str]) -> Admission {
    admitted("kanban-board", "1.0.0", permissions, Provenance::Loose)
}

/// As one that changes Tisty stands once Tisty offers it: none does yet, so no package gets here on its own.
fn last_withheld(mut admission: Admission) -> Admission {
    let last = admission.offered.pop().unwrap();
    admission.withheld.push(last);
    admission
}

fn listed_with(permissions: &[&str]) -> Admission {
    admitted("kanban-board", "1.0.0", permissions, Provenance::Listed)
}

#[test]
fn all_grants_every_offered_permission_and_declares_the_withheld_too() {
    let (a, b, c) = (
        perm("store.own", true),
        perm("tasks.write", false),
        perm("sync.run", false),
    );
    let admission = last_withheld(loose(&[&a, &b, &c]));

    let record = choose(&admission, Path::All, false, &[]).unwrap().unwrap();

    assert_eq!(ids(&record.granted), ["store.own", "tasks.write"]);
    assert_eq!(
        ids(&record.declared),
        ["store.own", "tasks.write", "sync.run"]
    );
}

#[test]
fn a_loose_plugin_installs_only_once_each_risk_is_accepted_on_its_own() {
    let (a, b, c) = (
        perm("store.own", true),
        perm("sync.run", true),
        perm("platform.wsl", true),
    );
    let admission = loose(&[&a, &b, &c]);
    let every: Vec<Grant> = admission.offered().iter().map(Grant::of).collect();
    let accepting = |some: &[usize]| {
        let accepted: Vec<Grant> = some.iter().map(|at| every[*at].clone()).collect();
        choose_each(&admission, &every, &accepted, &[]).map(|one| one.granted.len())
    };
    let unread = |id: &str| Err(Refusal::WarningUnread(id.to_owned()));

    assert_eq!(accepting(&[]), unread("sync.run"));
    assert_eq!(accepting(&[1]), unread("platform.wsl"));
    assert_eq!(accepting(&[2]), unread("sync.run"));
    assert_eq!(accepting(&[1, 2]), Ok(3));
}

#[test]
fn leaving_out_a_required_risk_does_not_install_a_loose_plugin_without_it() {
    let (a, b) = (perm("store.own", true), perm("platform.wsl", true));
    let admission = loose(&[&a, &b]);
    let marked: Vec<Grant> = admission.offered().iter().take(1).map(Grant::of).collect();

    assert_eq!(
        choose_each(&admission, &marked, &marked, &[]),
        Err(Refusal::WarningUnread("platform.wsl".to_owned()))
    );
}

#[test]
fn required_only_grants_just_the_required_ones() {
    let (a, b) = (perm("store.own", true), perm("tasks.write", false));
    let record = choose(&loose(&[&a, &b]), Path::RequiredOnly, false, &[])
        .unwrap()
        .unwrap();

    assert_eq!(ids(&record.granted), ["store.own"]);
    assert_eq!(ids(&record.declared), ["store.own", "tasks.write"]);
}

#[test]
fn dont_install_returns_nothing() {
    let a = perm("store.own", true);
    assert_eq!(
        choose(&loose(&[&a]), Path::DontInstall, false, &[]),
        Ok(None)
    );
}

#[test]
fn a_risky_permission_chosen_without_the_warning_is_refused() {
    let (a, b) = (perm("store.own", true), perm("sync.run", true));
    assert_eq!(
        choose(&listed_with(&[&a, &b]), Path::All, false, &[]),
        Err(Refusal::WarningUnread("sync.run".to_owned()))
    );
}

#[test]
fn a_critical_permission_chosen_without_the_warning_is_refused() {
    let a = perm("platform.wsl", false);
    let admission = admitted("kanban-board", "1.0.0", &[&a], Provenance::Reviewed);
    assert_eq!(
        choose(&admission, Path::All, false, &[]),
        Err(Refusal::WarningUnread("platform.wsl".to_owned()))
    );
}

#[test]
fn a_risky_permission_installs_once_the_warning_is_read() {
    let a = perm("sync.run", true);
    let record = choose(&listed_with(&[&a]), Path::All, true, &[])
        .unwrap()
        .unwrap();
    assert_eq!(ids(&record.granted), ["sync.run"]);
}

#[test]
fn medium_and_minimal_permissions_need_no_warning() {
    let (a, b) = (perm("store.own", true), perm("tasks.write", true));
    assert!(
        choose(&loose(&[&a, &b]), Path::All, false, &[])
            .unwrap()
            .is_some()
    );
}

#[test]
fn required_only_with_just_a_risky_optional_needs_no_warning() {
    let (a, b) = (perm("store.own", true), perm("sync.run", false));
    let record = choose(&listed_with(&[&a, &b]), Path::RequiredOnly, false, &[])
        .unwrap()
        .unwrap();
    assert_eq!(ids(&record.granted), ["store.own"]);
}

#[test]
fn an_official_plugin_installs_critical_permissions_without_the_warning() {
    let a = perm("platform.wsl", true);
    let admission = admitted("agents", "1.0.0", &[&a], Provenance::ReviewedToChangeTisty);
    assert!(admission.is_official());

    let record = choose(&admission, Path::All, false, &[]).unwrap().unwrap();

    assert_eq!(ids(&record.granted), ["platform.wsl"]);
}

#[test]
fn the_record_carries_the_identity_of_what_was_admitted() {
    let a = perm("store.own", true);
    let admission = listed_with(&[&a]);

    let record = choose(&admission, Path::All, false, &[]).unwrap().unwrap();

    assert_eq!(record.id, "kanban-board");
    assert_eq!(record.name, "Kanban");
    assert_eq!(record.version, "1.0.0");
    assert_eq!(record.api, "1.0.0");
    assert_eq!(record.print, admission.print());
    assert_eq!(record.provenance, Provenance::Listed);
}

#[test]
fn a_plugin_already_installed_is_refused_so_it_goes_through_an_update() {
    let a = perm("store.own", true);
    let first = choose(&loose(&[&a]), Path::All, false, &[])
        .unwrap()
        .unwrap();

    assert_eq!(
        choose(&loose(&[&a]), Path::All, false, &[first]),
        Err(Refusal::AlreadyInstalled("kanban-board".to_owned()))
    );
}

#[test]
fn a_third_party_plugin_reviewed_to_change_tisty_still_needs_the_critical_warning() {
    let a = perm("platform.wsl", true);
    let admission = admitted(
        "kanban-board",
        "1.0.0",
        &[&a],
        Provenance::ReviewedToChangeTisty,
    );
    assert_eq!(admission.provenance(), Provenance::ReviewedToChangeTisty);
    assert!(!admission.is_official());

    let refused = choose(&admission, Path::All, false, &[]).unwrap_err();
    let record = choose(&admission, Path::All, true, &[]).unwrap().unwrap();

    assert_eq!(refused, Refusal::WarningUnread("platform.wsl".to_owned()));
    assert_eq!(ids(&record.granted), ["platform.wsl"]);
}

#[test]
fn an_official_plugin_reviewed_to_change_tisty_installs_critical_permissions_without_the_warning() {
    let a = perm("platform.wsl", true);
    let admission = admitted("agents", "1.0.0", &[&a], Provenance::ReviewedToChangeTisty);
    assert!(admission.is_official());

    let record = choose(&admission, Path::All, false, &[]).unwrap().unwrap();

    assert_eq!(ids(&record.granted), ["platform.wsl"]);
}

#[test]
fn a_fresh_install_approves_no_linked_files() {
    let a = perm("store.own", true);
    let admission = loose(&[&a]);

    let all = choose(&admission, Path::All, false, &[]).unwrap().unwrap();
    let required = choose(&admission, Path::RequiredOnly, false, &[])
        .unwrap()
        .unwrap();

    assert!(all.linked.is_empty());
    assert!(required.linked.is_empty());
}

#[test]
fn a_fresh_install_keeps_what_the_manifest_states() {
    let why = r#"{"id":"docs.read","why":"To read your notes.","required":true,"folder":"A"}"#;
    let record = choose(&loose(&[why]), Path::All, false, &[])
        .unwrap()
        .unwrap();

    assert_eq!(
        record.stated.tisty,
        Some(semver::VersionReq::parse(">=1.0.0").unwrap())
    );
    assert_eq!(record.stated.platforms.len(), 3);
    assert_eq!(record.stated.whys.len(), 1);
    assert_eq!(record.stated.whys[0].why, "To read your notes.");
    assert_eq!(
        record.stated.why(&record.granted[0]),
        Some("To read your notes.")
    );
}

#[test]
fn a_withheld_permission_keeps_its_why_too() {
    let (a, b) = (perm("store.own", true), perm("sync.run", false));
    let admission = last_withheld(loose(&[&a, &b]));

    let record = choose(&admission, Path::All, false, &[]).unwrap().unwrap();

    assert_eq!(record.stated.whys.len(), 2);
    assert_eq!(record.stated.why(&record.declared[1]), Some("It needs it."));
}

#[test]
fn each_risky_permission_taken_is_accepted_on_its_own() {
    let admission = listed_with(&[
        &perm("store.own", true),
        &perm("sync.run", false),
        &perm("share.provider", false),
    ]);
    let risky: Vec<Grant> = admission
        .offered()
        .iter()
        .map(Grant::of)
        .filter(|one| !one.required)
        .collect();
    let install = |marked: &[Grant], accepted: &[Grant]| {
        choose_each(&admission, marked, accepted, &[]).map(|one| one.granted.len())
    };

    assert_eq!(
        install(&[], &[]),
        Ok(1),
        "the required come without marking"
    );
    assert_eq!(install(&risky[..1], &risky[..1]), Ok(2));
    assert_eq!(
        install(&risky, &risky[..1]),
        Err(Refusal::WarningUnread(risky[1].id.clone())),
        "one accepted says nothing of the other"
    );
    assert_eq!(install(&risky, &risky), Ok(3));
}

#[test]
fn a_permission_the_manifest_does_not_ask_for_cannot_be_marked() {
    let admission = loose(&[&perm("store.own", true)]);
    let other = Grant {
        id: "tasks.read".to_owned(),
        required: false,
        reach: crate::manifest::Reach::Everything,
        within: None,
    };
    assert_eq!(
        choose_each(&admission, &[other], &[], &[]),
        Err(Refusal::NotOffered("tasks.read".to_owned()))
    );
}
