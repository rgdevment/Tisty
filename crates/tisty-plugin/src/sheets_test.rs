use std::collections::BTreeMap;

use serde_json::{Value, json};

use super::*;
use crate::manifest::{self, Manifest};
use crate::record::Grant;
use crate::trust::Provenance;

fn permission(id: &str, kind: &str) -> Value {
    json!({"id": id, "why": "It shows them.", "required": true, "type": kind})
}

fn sheet(kind: &str) -> Value {
    json!({"kind": kind, "entry": "sheet.html", "layout": "own"})
}

fn manifest_with(
    permissions: &[Value],
    sheets: &[Value],
    commands: &[&str],
) -> Result<Manifest, Refusal> {
    let mut all = permissions.to_vec();
    all.push(json!({"id": "ui.commands", "why": "It runs.", "required": true}));
    let commands: Vec<Value> = commands
        .iter()
        .map(|id| json!({"id": id, "title": "Do"}))
        .collect();
    let bytes = json!({
        "id": "notebook", "name": "Notebook", "version": "1.0.0", "api": "1.0.0",
        "description": "A notebook.",
        "author": {"name": "Ana", "url": "https://example.com"},
        "repository": "https://example.com/notebook", "license": "MIT", "tisty": ">=1.0.0",
        "platforms": ["windows"], "permissions": all,
        "contributes": {"sheets": sheets, "commands": commands},
        "documents": [{
            "kind": "notebook/page",
            "marker": {"field": "kind", "value": "notebook/page"},
            "made_by": "person",
            "write": {"mode": "free", "signed": false, "rewrite": "yes", "attach": true},
        }],
    });
    manifest::read(bytes.to_string().as_bytes())
}

fn read_sheets(
    permissions: &[Value],
    sheets: &[Value],
    commands: &[&str],
) -> Result<Vec<Sheet>, Refusal> {
    manifest_with(permissions, sheets, commands).map(|one| one.contributes.sheets)
}

fn own_permission() -> Value {
    permission(OWN, "notebook/page")
}

fn read_own(one: Value) -> Result<Vec<Sheet>, Refusal> {
    read_sheets(
        &[own_permission()],
        &[one],
        &["open", "add", "find", "tidy"],
    )
}

fn others(kind: &str) -> Value {
    permission(OTHERS, kind)
}

fn unfitting(got: Result<impl std::fmt::Debug, Refusal>) {
    assert!(
        matches!(got, Err(Refusal::Unfitting { field: "type", .. })),
        "{got:?}"
    );
}

fn bad_one(result: Result<Vec<Sheet>, Refusal>) {
    match result {
        Err(Refusal::BadContribution { kind, .. }) => assert_eq!(kind, "sheets"),
        other => panic!("expected a bad sheet, got {other:?}"),
    }
}

fn with(field: &str, value: Value) -> Value {
    let mut one = sheet("notebook/page");
    one[field] = value;
    one
}

fn grant(id: &str, kind: &str) -> Grant {
    Grant {
        id: id.to_owned(),
        required: true,
        reach: Reach::Type(kind.to_owned()),
        within: None,
    }
}

fn holding(provenance: Provenance, granted: Vec<Grant>) -> Installed {
    Installed {
        id: "notebook".to_owned(),
        name: "Notebook".to_owned(),
        version: "1.0.0".to_owned(),
        api: "1.0.0".to_owned(),
        print: "abc".to_owned(),
        provenance,
        sealed_by: None,
        declared: granted.clone(),
        granted,
        guides: BTreeMap::new(),
        linked: Vec::new(),
        stated: crate::runs::Stated::default(),
    }
}

#[test]
fn a_sheet_for_the_diary_is_read_when_the_others_permission_names_it() {
    let got = read_sheets(
        &[others("diary")],
        &[json!({"kind": "diary", "entry": "diary.html", "layout": "days"})],
        &[],
    )
    .unwrap();

    assert_eq!(got.len(), 1);
    assert_eq!(got[0].kind, "diary");
    assert_eq!(got[0].layout, Layout::Days);
    assert_eq!(got[0].entry, "diary.html");
    assert!(got[0].menu.is_empty());
}

#[test]
fn a_sheet_for_the_ideas_is_read_when_the_others_permission_names_it() {
    let got = read_sheets(&[others("ideas")], &[sheet("ideas")], &[]).unwrap();

    assert_eq!(got[0].kind, "ideas");
    assert_eq!(got[0].layout, Layout::Own);
}

#[test]
fn a_sheet_for_the_type_of_another_plugin_is_read_under_the_others_permission() {
    let got = read_sheets(
        &[others("kanban-board/minutes")],
        &[sheet("kanban-board/minutes")],
        &[],
    )
    .unwrap();

    assert_eq!(got[0].kind, "kanban-board/minutes");
}

#[test]
fn a_sheet_for_a_type_the_plugin_declares_is_read_with_its_menu() {
    let one = with("menu", json!(["open", "add"]));

    let got = read_own(one).unwrap();

    assert_eq!(got[0].kind, "notebook/page");
    assert_eq!(got[0].menu, ["open", "add"]);
}

#[test]
fn a_sheet_for_a_kind_of_its_own_name_that_it_does_not_declare_is_refused() {
    let got = read_sheets(
        &[permission(OWN, "notebook/other")],
        &[sheet("notebook/other")],
        &[],
    );

    bad_one(got);
}

#[test]
fn a_sheet_without_any_permission_for_its_kind_is_refused_naming_the_one_it_needs() {
    for (kind, permission) in [("notebook/page", OWN), ("diary", OTHERS)] {
        let got = read_sheets(&[], &[sheet(kind)], &[]);

        assert!(
            matches!(
                got,
                Err(Refusal::ContributionUnasked { kind: "sheets", permission: wanted })
                    if wanted == permission
            ),
            "{kind}"
        );
    }
}

#[test]
fn a_permission_for_a_kind_with_no_sheet_declared_for_it_is_unfitting() {
    unfitting(read_sheets(&[others("diary")], &[sheet("ideas")], &[]));
    unfitting(read_sheets(&[others("diary")], &[], &[]));
    unfitting(read_sheets(&[own_permission()], &[], &[]));
}

#[test]
fn a_permission_under_the_wrong_one_of_the_two_ids_is_unfitting() {
    unfitting(read_sheets(
        &[permission(OWN, "diary")],
        &[sheet("diary")],
        &[],
    ));
    unfitting(read_sheets(
        &[permission(OTHERS, "notebook/page")],
        &[sheet("notebook/page")],
        &[],
    ));
    unfitting(read_sheets(
        &[permission(OWN, "kanban-board/minutes")],
        &[sheet("kanban-board/minutes")],
        &[],
    ));
}

#[test]
fn a_sheet_permission_without_a_kind_is_unfitting() {
    for id in [OWN, OTHERS] {
        let bare = json!({"id": id, "why": "It shows them.", "required": true});

        unfitting(manifest_with(&[bare], &[], &[]));
    }
}

#[test]
fn a_kind_that_is_not_the_name_of_a_type_is_refused_in_the_permission_and_in_the_sheet() {
    for kind in ["Not A Kind", "a/b/c", "UPPER", "", "kanban-board/"] {
        unfitting(manifest_with(&[others(kind)], &[], &[]));
    }
    unfitting(read_sheets(
        &[others("diary")],
        &[with("kind", json!("Not A Kind"))],
        &[],
    ));
}

#[test]
fn the_permission_to_read_a_private_type_asks_for_no_sheet() {
    let private = permission("docs.private", "diary");

    assert!(manifest_with(std::slice::from_ref(&private), &[], &[]).is_ok());
    assert!(manifest_with(&[private, others("diary")], &[sheet("diary")], &[]).is_ok());
}

#[test]
fn a_kind_on_a_permission_that_takes_none_is_unfitting() {
    let wrong = json!({"id": "ui.views", "why": "It shows.", "required": true, "type": "diary"});

    assert!(matches!(
        manifest_with(&[wrong], &[], &[]),
        Err(Refusal::Unfitting { .. })
    ));
}

#[test]
fn a_type_of_its_own_is_never_drawn_by_days_because_none_is_written_by_them() {
    bad_one(read_own(with("layout", json!("days"))));
}

#[test]
fn a_menu_of_three_commands_is_read_and_of_four_is_refused() {
    let three = with("menu", json!(["open", "add", "find"]));
    let four = with("menu", json!(["open", "add", "find", "tidy"]));

    assert_eq!(read_own(three).unwrap()[0].menu.len(), 3);
    bad_one(read_own(four));
}

#[test]
fn a_menu_naming_a_command_the_plugin_does_not_declare_is_refused() {
    bad_one(read_own(with("menu", json!(["open", "ghost"]))));
}

#[test]
fn an_entry_that_is_not_an_html_file_is_refused() {
    bad_one(read_own(with("entry", json!("sheet.js"))));
}

#[test]
fn a_kind_declared_in_two_sheets_is_refused() {
    let got = read_sheets(
        &[own_permission()],
        &[sheet("notebook/page"), sheet("notebook/page")],
        &[],
    );

    bad_one(got);
}

#[test]
fn a_field_the_manifest_does_not_know_in_a_sheet_is_refused() {
    assert!(read_own(with("color", json!("red"))).is_err());
}

#[test]
fn a_layout_other_than_own_or_days_is_refused() {
    assert!(read_own(with("layout", json!("grid"))).is_err());
}

#[test]
fn the_entry_of_a_sheet_is_among_the_files_the_plugin_ships() {
    let one = manifest_with(
        &[own_permission()],
        &[with("entry", json!("pages/one.html"))],
        &[],
    )
    .unwrap();

    assert!(one.contributes.entries().contains("pages/one.html"));
}

#[test]
fn a_manifest_with_a_sheet_is_not_empty() {
    let one = manifest_with(&[own_permission()], &[sheet("notebook/page")], &[]).unwrap();

    assert!(!one.contributes.is_empty());
}

#[test]
fn a_plugin_may_show_only_the_kind_it_was_granted() {
    let record = holding(
        Provenance::Listed,
        vec![grant(OTHERS, "diary"), grant(OWN, "notebook/page")],
    );

    assert!(may_show(&record, "diary"));
    assert!(may_show(&record, "notebook/page"));
    assert!(!may_show(&record, "ideas"));
    assert!(!may_show(&record, "notebook/other"));
}

#[test]
fn a_grant_under_the_wrong_id_does_not_let_it_show_the_kind() {
    let record = holding(
        Provenance::Listed,
        vec![grant(OWN, "diary"), grant(OTHERS, "notebook/page")],
    );

    assert!(!may_show(&record, "diary"));
    assert!(!may_show(&record, "notebook/page"));
}

#[test]
fn a_loose_plugin_never_holds_the_others_permission_though_a_grant_says_so() {
    let record = holding(
        Provenance::Loose,
        vec![grant(OTHERS, "diary"), grant(OWN, "notebook/page")],
    );

    assert!(!may_show(&record, "diary"));
    assert!(may_show(&record, "notebook/page"));
}

#[test]
fn the_permission_a_kind_needs_depends_on_who_asks_for_it() {
    assert_eq!(permission_for("notebook", "notebook/page"), OWN);
    assert_eq!(permission_for("notebook", "kanban-board/minutes"), OTHERS);
    assert_eq!(permission_for("notebook", "diary"), OTHERS);
    assert_eq!(owner_of("notebook/page"), Some("notebook"));
    assert_eq!(owner_of("diary"), None);
}
