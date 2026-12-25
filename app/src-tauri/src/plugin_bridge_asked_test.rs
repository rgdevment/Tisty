use std::path::{Path, PathBuf};

use super::*;
use crate::plugin_bridge::lacks::testing::{in_tisty, letting, missing, open};
use serde_json::json;
use tisty_plugin::calls::linked::LinkedAsk;
use tisty_plugin::targets::{Case, MOST};
use tisty_plugin::trust::Provenance;

const SKILLS: &str = "{home}/.claude/skills/**";
const NOTES: &str = "{home}/.claude/CLAUDE.md";
const CODEX: &str = "{wsl}/.codex/skills/*";

fn said(list: &[&str]) -> Vec<String> {
    list.iter().map(|one| (*one).to_owned()).collect()
}

fn home() -> PathBuf {
    std::env::temp_dir().join("tisty-asked").join("home")
}

fn told(
    named: &[&str],
    approved: &[&str],
    asked: Option<&[&str]>,
    wsl: &[PathBuf],
) -> Result<Vec<Target>, Refused> {
    let home = home();
    let env = |_: &str| None;
    let asked = asked.map(said);
    targets(
        &said(named),
        &said(approved),
        asked.as_deref(),
        &Bases {
            home: Some(&home),
            wsl,
            env: &env,
            own: &in_tisty,
            case: Case::Kept,
        },
        &open(),
    )
}

fn target(pattern: &str, at: &Path, approved: bool) -> Target {
    Target {
        pattern: pattern.to_owned(),
        at: at.to_string_lossy().into_owned(),
        approved,
        inside: Vec::new(),
    }
}

fn patterns(args: &serde_json::Value) -> Result<Option<Vec<String>>, Refused> {
    let asked = tisty_plugin::calls::read::<LinkedAsk>(args).map_err(|fault| fault.why)?;
    Ok(asked.patterns.0.map(|all| all.into_iter().collect()))
}

#[test]
fn patterns_that_are_absent_ask_for_nothing_in_particular() {
    assert_eq!(patterns(&json!({})), Ok(None));
}

#[test]
fn patterns_that_are_an_array_of_strings_are_read() {
    assert_eq!(
        patterns(&json!({"patterns": [SKILLS, NOTES]})),
        Ok(Some(said(&[SKILLS, NOTES])))
    );
}

#[test]
fn patterns_that_are_an_empty_array_ask_for_none() {
    assert_eq!(patterns(&json!({"patterns": []})), Ok(Some(Vec::new())));
}

#[test]
fn patterns_that_are_not_an_array_are_invalid() {
    for bad in [
        json!("x"),
        json!(3),
        json!(true),
        json!(null),
        json!({"a": 1}),
    ] {
        assert_eq!(patterns(&json!({"patterns": bad})), Err(Refused::Invalid));
    }
}

#[test]
fn a_pattern_that_is_not_a_string_makes_them_invalid() {
    for bad in [json!(3), json!(null), json!(["x"]), json!({})] {
        assert_eq!(
            patterns(&json!({"patterns": [SKILLS, bad]})),
            Err(Refused::Invalid)
        );
    }
}

#[test]
fn more_patterns_than_the_most_are_invalid() {
    let many = vec!["a"; MOST + 1];
    let few = vec!["a"; MOST];

    assert_eq!(patterns(&json!({"patterns": many})), Err(Refused::Invalid));
    assert_eq!(
        patterns(&json!({"patterns": few})).unwrap().unwrap().len(),
        MOST
    );
}

#[test]
fn every_named_pattern_is_told_when_none_is_asked() {
    let got = told(&[SKILLS, NOTES], &[NOTES], None, &[]).unwrap();

    assert_eq!(
        got,
        vec![
            target(
                SKILLS,
                &home().join(".claude").join("skills").join("**"),
                false
            ),
            target(NOTES, &home().join(".claude").join("CLAUDE.md"), true),
        ]
    );
}

#[test]
fn only_the_patterns_asked_are_told_in_the_order_of_the_manifest() {
    let got = told(&[SKILLS, NOTES], &[], Some(&[NOTES, SKILLS]), &[]).unwrap();
    let only = told(&[SKILLS, NOTES], &[], Some(&[NOTES]), &[]).unwrap();

    let order: Vec<&str> = got.iter().map(|one| one.pattern.as_str()).collect();
    assert_eq!(order, [SKILLS, NOTES]);
    assert_eq!(only.len(), 1);
    assert_eq!(only[0].pattern, NOTES);
}

#[test]
fn a_pattern_the_manifest_does_not_name_is_invalid_and_nothing_is_told() {
    let got = told(
        &[SKILLS, NOTES],
        &[],
        Some(&[NOTES, "{home}/.claude/other/**"]),
        &[],
    );

    assert_eq!(got, Err(Refused::Invalid));
}

#[test]
fn a_pattern_with_no_place_on_this_computer_is_left_out() {
    let got = told(&[SKILLS, CODEX, "nope"], &[], None, &[]).unwrap();

    let names: Vec<&str> = got.iter().map(|one| one.pattern.as_str()).collect();
    assert_eq!(names, [SKILLS]);
}

#[test]
fn a_pattern_with_a_place_here_is_told_even_when_asked_among_ones_with_none() {
    let wsl = vec![home().join("distro")];

    let got = told(&[SKILLS, CODEX], &[], Some(&[CODEX]), &wsl).unwrap();

    assert_eq!(
        got,
        vec![target(
            CODEX,
            &home()
                .join("distro")
                .join(".codex")
                .join("skills")
                .join("*"),
            false
        )]
    );
}

#[test]
fn a_pattern_asked_that_has_no_place_here_is_left_out_without_refusing() {
    let got = told(&[SKILLS, CODEX], &[], Some(&[CODEX]), &[]).unwrap();

    assert!(got.is_empty());
}

#[test]
fn a_pattern_is_approved_only_when_the_record_holds_it() {
    let got = told(
        &[SKILLS, NOTES],
        &[SKILLS, "{home}/.claude/gone/**"],
        None,
        &[],
    )
    .unwrap();

    let flags: Vec<(&str, bool)> = got
        .iter()
        .map(|one| (one.pattern.as_str(), one.approved))
        .collect();
    assert_eq!(flags, [(SKILLS, true), (NOTES, false)]);
}

#[test]
fn asking_for_an_empty_list_tells_an_empty_list() {
    let got = told(&[SKILLS, NOTES], &[SKILLS], Some(&[]), &[]).unwrap();

    assert!(got.is_empty());
}

const ONE: &str = "{home}/.claude/skills/one/SKILL.md";

#[test]
fn a_file_inside_a_folder_asked_with_it_says_so() {
    let told = told(&[SKILLS, ONE, NOTES], &[], None, &[]).unwrap();

    let inside: Vec<_> = told.iter().map(|one| one.inside.clone()).collect();
    assert_eq!(inside, [vec![], said(&[SKILLS]), vec![]]);
}

#[test]
fn a_folder_that_is_not_asked_for_now_is_not_named() {
    let told = told(&[SKILLS, ONE], &[], Some(&[ONE]), &[]).unwrap();

    assert!(told[0].inside.is_empty());
}

#[test]
fn a_file_inside_an_approved_folder_is_already_approved() {
    let told = told(&[SKILLS, ONE, NOTES], &[SKILLS], None, &[]).unwrap();

    let approved: Vec<_> = told.iter().map(|one| one.approved).collect();
    assert_eq!(approved, [true, true, false]);
}

fn kept(linked: &[&str]) -> Installed {
    Installed {
        id: "acme.tidy".to_owned(),
        name: "Tidy".to_owned(),
        version: "1.0.0".to_owned(),
        api: "1".to_owned(),
        print: String::new(),
        provenance: Provenance::Loose,
        sealed_by: None,
        declared: Vec::new(),
        granted: Vec::new(),
        guides: std::collections::BTreeMap::new(),
        linked: said(linked),
        stated: tisty_plugin::runs::Stated::default(),
    }
}

fn shown_inside(linked: &[&str], wsl: &[PathBuf]) -> Vec<Approval> {
    let home = home();
    let env = |_: &str| None;
    approved(
        &kept(linked),
        &Bases {
            home: Some(&home),
            wsl,
            env: &env,
            own: &in_tisty,
            case: Case::Kept,
        },
    )
}

#[test]
fn an_approved_file_inside_an_approved_folder_names_the_folder() {
    let got = shown_inside(&[SKILLS, ONE], &[]);

    let inside: Vec<_> = got.iter().map(|one| one.inside.clone()).collect();
    assert_eq!(inside, [vec![], said(&[SKILLS])]);
}

#[test]
fn an_approved_folder_and_an_unrelated_file_name_nothing_inside() {
    let got = shown_inside(&[SKILLS, NOTES], &[]);

    assert!(got.iter().all(|one| one.inside.is_empty()));
}

#[test]
fn a_file_no_longer_names_a_folder_that_is_gone_from_the_record() {
    let got = shown_inside(&[ONE], &[]);

    assert!(got[0].inside.is_empty());
}

#[test]
fn an_approved_name_with_no_place_here_has_no_place_and_keeps_its_inside() {
    let got = shown_inside(&["{wsl}/.codex/skills/**", "{wsl}/.codex/skills/one"], &[]);

    assert_eq!(got[1].at, None);
    assert_eq!(got[1].inside, said(&["{wsl}/.codex/skills/**"]));
}

#[test]
fn an_approved_name_the_system_was_never_asked_for_is_asked_again() {
    let room = tempfile::tempdir().unwrap();
    let env = |_: &str| None;
    let bases = Bases {
        home: Some(room.path()),
        wsl: &[],
        env: &env,
        own: &in_tisty,
        case: Case::Kept,
    };
    let notes = vec!["{home}/Documents/notes/**".to_owned()];
    let approved =
        |doors: &Doors| targets(&notes, &notes, None, &bases, doors).unwrap()[0].approved;

    assert!(!approved(&letting(room.path())));
    assert!(
        approved(&missing(room.path())),
        "with its folder away there is nothing to ask"
    );

    letting(room.path()).knock(Some(room.path()), [room.path().join("Documents/notes")]);
    assert!(approved(&letting(room.path())));
}

#[test]
fn a_pattern_that_names_only_what_is_tistys_is_never_asked_about() {
    let own = "{home}/.tisty/data/**";

    let all = told(&[SKILLS, own], &[], None, &[]).unwrap();

    let names: Vec<&str> = all.iter().map(|one| one.pattern.as_str()).collect();
    assert_eq!(names, [SKILLS]);
    assert_eq!(told(&[SKILLS, own], &[], Some(&[own]), &[]), Ok(Vec::new()));
}
