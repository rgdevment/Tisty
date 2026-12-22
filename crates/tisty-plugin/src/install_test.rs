use std::collections::BTreeMap;

use jiff::Timestamp;
use tisty_share_proto::identity::{Root, ShareKey};

use super::*;
use crate::package::{LISTING, Package, REVIEW};
use crate::trust::{Level, Provenance, Roots, listed, reviewed};
use crate::{admit, manifest};

fn root(n: u8) -> Root {
    Root::from_bytes(&[n; 32])
}

fn share() -> ShareKey {
    ShareKey::from_bytes(&[2; 32])
}

fn contents(id: &str, version: &str, permissions: &str) -> BTreeMap<String, Vec<u8>> {
    let manifest = format!(
        r#"{{"id":"{id}","name":"Kanban","version":"{version}","api":"1.0.0","description":"A board.","author":{{"name":"Ana","url":"https://example.com"}},"repository":"https://example.com/kanban","license":"MIT","tisty":">=1.0.0","platforms":["windows","macos","linux"],"permissions":[{permissions}],"contributes":{{}}}}"#
    );
    let mut all = BTreeMap::new();
    all.insert("manifest.json".to_owned(), manifest.into_bytes());
    all.insert("app.js".to_owned(), b"x".to_vec());
    all
}

#[derive(Clone, Copy)]
enum Seal {
    None,
    Listing,
    Review,
    ReviewedToChangeTisty,
}

fn admitted(id: &str, version: &str, permissions: &[&str], seal: Seal) -> Admission {
    let permissions = permissions.join(",");
    let bare = Package::from_contents(contents(id, version, &permissions)).unwrap();
    let parsed = manifest::read(bare.manifest()).unwrap();
    let mut all = contents(id, version, &permissions);
    let at = Timestamp::from_second(1_000).unwrap();
    match seal {
        Seal::None => {}
        Seal::Listing => {
            let certificate = root(5).certify(&share().public(), at);
            let seal = listed(&share(), &certificate, &parsed, &bare).unwrap();
            all.insert(LISTING.to_owned(), serde_json::to_vec(&seal).unwrap());
        }
        Seal::Review => {
            let certificate = root(1).certify(&share().public(), at);
            let seal = reviewed(&share(), &certificate, Level::Reviewed, &parsed, &bare).unwrap();
            all.insert(REVIEW.to_owned(), serde_json::to_vec(&seal).unwrap());
        }
        Seal::ReviewedToChangeTisty => {
            let certificate = root(1).certify(&share().public(), at);
            let level = Level::ReviewedToChangeTisty;
            let seal = reviewed(&share(), &certificate, level, &parsed, &bare).unwrap();
            all.insert(REVIEW.to_owned(), serde_json::to_vec(&seal).unwrap());
        }
    }
    let package = Package::from_contents(all).unwrap();
    let (maker, directory) = (root(1).person().shown(), root(5).person().shown());
    admit(
        &package,
        Roots {
            maker: &maker,
            directory: &directory,
        },
        &[],
    )
    .unwrap()
}

fn perm(id: &str, required: bool) -> String {
    format!(r#"{{"id":"{id}","why":"It needs it.","required":{required}}}"#)
}

fn ids(grants: &[Grant]) -> Vec<&str> {
    grants.iter().map(|one| one.id.as_str()).collect()
}

fn loose(permissions: &[&str]) -> Admission {
    admitted("kanban-board", "1.0.0", permissions, Seal::None)
}

fn listed_with(permissions: &[&str]) -> Admission {
    admitted("kanban-board", "1.0.0", permissions, Seal::Listing)
}

#[test]
fn all_grants_every_offered_permission_and_declares_the_withheld_too() {
    let (a, b, c) = (
        perm("store.own", true),
        perm("tasks.write", false),
        perm("sync.round", false),
    );
    let admission = loose(&[&a, &b, &c]);
    assert_eq!(admission.withheld().len(), 1);

    let record = choose(&admission, Path::All, false, &[]).unwrap().unwrap();

    assert_eq!(ids(&record.granted), ["store.own", "tasks.write"]);
    assert_eq!(
        ids(&record.declared),
        ["store.own", "tasks.write", "sync.round"]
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
    let (a, b) = (perm("store.own", true), perm("sync.round", true));
    assert_eq!(
        choose(&listed_with(&[&a, &b]), Path::All, false, &[]),
        Err(Refusal::WarningUnread("sync.round".to_owned()))
    );
}

#[test]
fn a_critical_permission_chosen_without_the_warning_is_refused() {
    let a = perm("platform.wsl", false);
    let admission = admitted("kanban-board", "1.0.0", &[&a], Seal::Review);
    assert_eq!(
        choose(&admission, Path::All, false, &[]),
        Err(Refusal::WarningUnread("platform.wsl".to_owned()))
    );
}

#[test]
fn a_risky_permission_installs_once_the_warning_is_read() {
    let a = perm("sync.round", true);
    let record = choose(&listed_with(&[&a]), Path::All, true, &[])
        .unwrap()
        .unwrap();
    assert_eq!(ids(&record.granted), ["sync.round"]);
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
    let (a, b) = (perm("store.own", true), perm("sync.round", false));
    let record = choose(&listed_with(&[&a, &b]), Path::RequiredOnly, false, &[])
        .unwrap()
        .unwrap();
    assert_eq!(ids(&record.granted), ["store.own"]);
}

#[test]
fn an_official_plugin_installs_critical_permissions_without_the_warning() {
    let a = perm("platform.wsl", true);
    let admission = admitted("agents", "1.0.0", &[&a], Seal::Review);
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
    let admission = admitted("kanban-board", "1.0.0", &[&a], Seal::ReviewedToChangeTisty);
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
    let admission = admitted("agents", "1.0.0", &[&a], Seal::ReviewedToChangeTisty);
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
    let (a, b) = (perm("store.own", true), perm("sync.round", false));
    let admission = loose(&[&a, &b]);
    assert_eq!(admission.withheld().len(), 1);

    let record = choose(&admission, Path::All, false, &[]).unwrap().unwrap();

    assert_eq!(record.stated.whys.len(), 2);
    assert_eq!(record.stated.why(&record.declared[1]), Some("It needs it."));
}

#[test]
fn each_risky_permission_taken_is_accepted_on_its_own() {
    let admission = listed_with(&[
        &perm("store.own", true),
        &perm("sync.round", false),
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
