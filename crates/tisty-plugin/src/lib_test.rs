use std::collections::BTreeMap;

use super::*;

fn manifest_bytes(id: &str, permissions: &str) -> Vec<u8> {
    format!(
        r#"{{"id":"{id}","name":"Kanban","version":"1.0.0","api":"1.0.0","description":"A board.","author":{{"name":"Ana","url":"https://example.com"}},"repository":"https://example.com/kanban","license":"MIT","tisty":">=1.0.0","platforms":["windows","macos","linux"],"permissions":[{permissions}],"contributes":{{}}}}"#
    )
    .into_bytes()
}

fn one(id: &str, required: bool) -> String {
    format!(r#"{{"id":"{id}","why":"It needs it.","required":{required}}}"#)
}

fn contents(id: &str, permissions: &str) -> BTreeMap<String, Vec<u8>> {
    let mut all = BTreeMap::new();
    all.insert("manifest.json".to_owned(), manifest_bytes(id, permissions));
    all.insert("app.js".to_owned(), b"x".to_vec());
    all
}

fn admitted(permissions: &[String], seal: Provenance) -> Result<Admission, Refusal> {
    admitted_as("kanban-board", permissions, seal)
}

fn admitted_as(id: &str, permissions: &[String], seal: Provenance) -> Result<Admission, Refusal> {
    let package = Package::from_contents(contents(id, &permissions.join(","))).unwrap();
    admit(&package, seal)
}

fn ids<'a>(permissions: impl Iterator<Item = &'a Permission>) -> Vec<&'static str> {
    permissions.map(|one| one.rule.id).collect()
}

fn over(id: &str, class: Class, provenance: Provenance) -> Refusal {
    Refusal::OverCeiling {
        id: id.to_owned(),
        class,
        provenance,
    }
}

#[test]
fn a_loose_plugin_with_medium_permissions_is_offered_all_of_them() {
    let admission = admitted(
        &[one("tasks.write", true), one("sync.read", false)],
        Provenance::Loose,
    )
    .unwrap();

    assert_eq!(admission.provenance(), Provenance::Loose);
    assert_eq!(ids(admission.required()), ["tasks.write"]);
    assert_eq!(ids(admission.optional()), ["sync.read"]);
    assert!(admission.withheld().is_empty());
    assert_eq!(admission.manifest().id, "kanban-board");
}

#[test]
fn a_loose_plugin_may_require_risky_and_critical_permissions() {
    let admission = admitted(
        &[one("sync.run", true), one("platform.wsl", true)],
        Provenance::Loose,
    )
    .unwrap();

    assert_eq!(admission.provenance(), Provenance::Loose);
    assert_eq!(ids(admission.required()), ["sync.run", "platform.wsl"]);
}

#[test]
fn a_loose_plugin_requiring_to_change_tisty_is_over_the_ceiling() {
    for id in ["settings.tisty", "docs.protect"] {
        assert_eq!(
            admitted(&[one(id, true)], Provenance::Loose),
            Err(over(id, Class::Critical, Provenance::Loose))
        );
    }
}

#[test]
fn an_optional_change_to_tisty_is_refused_to_everyone_while_tisty_offers_none() {
    for id in ["settings.tisty", "docs.protect"] {
        for provenance in [Provenance::Loose, Provenance::Listed, Provenance::Reviewed] {
            assert_eq!(
                admitted(&[one("store.own", true), one(id, false)], provenance),
                Err(Refusal::NotYet(id.to_owned()))
            );
        }
    }
}

#[test]
fn a_listed_plugin_may_require_critical_but_not_to_change_tisty() {
    let wanted = [one("sync.run", true), one("platform.wsl", true)];
    let admission = admitted(&wanted, Provenance::Listed).unwrap();

    assert_eq!(admission.provenance(), Provenance::Listed);
    assert_eq!(ids(admission.required()), ["sync.run", "platform.wsl"]);
    assert_eq!(
        admitted(&[one("docs.protect", true)], Provenance::Listed),
        Err(over("docs.protect", Class::Critical, Provenance::Listed))
    );
}

#[test]
fn a_reviewed_plugin_may_require_critical_but_not_to_change_tisty() {
    let admission = admitted(&[one("platform.wsl", true)], Provenance::Reviewed).unwrap();

    assert_eq!(admission.provenance(), Provenance::Reviewed);
    assert_eq!(
        admitted(&[one("settings.tisty", true)], Provenance::Reviewed),
        Err(over(
            "settings.tisty",
            Class::Critical,
            Provenance::Reviewed
        ))
    );
}

#[test]
fn what_tisty_serves_nothing_under_yet_is_refused_required_or_optional() {
    for rule in permission::TABLE
        .iter()
        .filter(|rule| !bridge::served(rule.id))
    {
        let most = Provenance::ReviewedToChangeTisty;
        for required in [true, false] {
            if required && rule.optional_only {
                continue;
            }
            let refused = Refusal::NotYet(rule.id.to_owned());
            assert!(refused.to_string().contains(rule.id), "{refused}");
            assert_eq!(
                admitted(&[one("store.own", true), one(rule.id, required)], most),
                Err(refused),
                "{} required: {required}",
                rule.id
            );
        }
    }
}

#[test]
fn past_the_ceiling_is_said_before_not_served_yet() {
    assert_eq!(
        admitted(&[one("docs.protect", true)], Provenance::Listed),
        Err(over("docs.protect", Class::Critical, Provenance::Listed))
    );
    assert_eq!(
        admitted(&[one("mcp.guard", false)], Provenance::Listed),
        Err(Refusal::NotYet("mcp.guard".to_owned()))
    );
}

#[test]
fn a_bad_manifest_is_refused_before_any_seal_is_read() {
    let mut all = BTreeMap::new();
    all.insert("manifest.json".to_owned(), b"nope".to_vec());
    let package = Package::from_contents(all).unwrap();

    assert!(matches!(
        admit(&package, Provenance::Loose),
        Err(Refusal::Unreadable(_))
    ));
}

#[test]
fn the_offered_permissions_keep_the_manifest_order() {
    let admission = admitted(
        &[
            one("tasks.write", true),
            one("store.own", false),
            one("docs.read", true),
            one("links.read", false),
            one("settings.own", true),
        ],
        Provenance::Loose,
    )
    .unwrap();

    assert_eq!(
        ids(admission.required()),
        ["tasks.write", "docs.read", "settings.own"]
    );
    assert_eq!(ids(admission.optional()), ["store.own", "links.read"]);
}

#[test]
fn an_official_id_is_admitted_only_as_tistys_own() {
    for id in [
        "agents",
        "brainsty",
        "tisty",
        "diary",
        "ideas",
        "diagrams",
        "tisty-notes",
    ] {
        for seal in [Provenance::Loose, Provenance::Listed, Provenance::Reviewed] {
            assert_eq!(
                admitted_as(id, &[], seal).map(|one| one.provenance()),
                Err(Refusal::ReservedId(id.to_owned())),
                "{id}"
            );
        }
        assert_eq!(
            admitted_as(id, &[], Provenance::ReviewedToChangeTisty).map(|one| one.is_official()),
            Ok(true)
        );
    }
}

fn admitted_guided(
    id: &str,
    permissions: &[String],
    extra: &[(&str, &[u8])],
    seal: Provenance,
) -> Result<Admission, Refusal> {
    let mut all = contents(id, &permissions.join(","));
    for (path, bytes) in extra {
        all.insert((*path).to_owned(), bytes.to_vec());
    }
    let package = Package::from_contents(all).unwrap();
    admit(&package, seal)
}

fn bad_guide(file: &str, why: &'static str) -> Refusal {
    Refusal::BadGuide {
        file: file.to_owned(),
        why,
    }
}

#[test]
fn asking_for_a_guide_without_a_guide_md_is_refused() {
    assert_eq!(
        admitted_guided(
            "kanban-board",
            &[one("mcp.guide", false)],
            &[],
            Provenance::Listed
        )
        .map(|one| one.provenance()),
        Err(Refusal::GuideMissing)
    );
}

#[test]
fn a_guide_md_without_asking_for_mcp_guide_is_refused() {
    assert_eq!(
        admitted_guided(
            "kanban-board",
            &[],
            &[("guide.md", b"# Hi".as_slice())],
            Provenance::Listed
        )
        .map(|one| one.provenance()),
        Err(Refusal::GuideUnasked)
    );
}

#[test]
fn only_a_tongue_guide_with_mcp_guide_is_missing_the_base_guide() {
    assert_eq!(
        admitted_guided(
            "kanban-board",
            &[one("mcp.guide", false)],
            &[("guide.es.md", b"# Hola".as_slice())],
            Provenance::Listed
        )
        .map(|one| one.provenance()),
        Err(Refusal::GuideMissing)
    );
}

#[test]
fn a_guide_with_a_hidden_character_is_refused() {
    assert_eq!(
        admitted_guided(
            "kanban-board",
            &[one("mcp.guide", false)],
            &[("guide.md", "a\u{202e}b".as_bytes())],
            Provenance::Listed
        )
        .map(|one| one.provenance()),
        Err(bad_guide("guide.md", "control or hidden characters"))
    );
}

#[test]
fn a_good_guide_is_kept_with_its_print_and_so_is_a_tongue_one() {
    let admission = admitted_guided(
        "kanban-board",
        &[one("mcp.guide", false)],
        &[
            ("guide.md", b"# Hi".as_slice()),
            ("guide.es.md", b"# Hola".as_slice()),
        ],
        Provenance::Listed,
    )
    .unwrap();

    let mut want = BTreeMap::new();
    want.insert("guide.md".to_owned(), crate::package::sha256(b"# Hi"));
    want.insert("guide.es.md".to_owned(), crate::package::sha256(b"# Hola"));
    assert_eq!(admission.guides(), &want);
}

#[test]
fn a_plugin_without_a_guide_holds_none() {
    assert!(
        admitted(&[], Provenance::Loose)
            .unwrap()
            .guides()
            .is_empty()
    );
}

#[test]
fn a_loose_plugin_and_a_listed_one_may_require_mcp_guide() {
    let extra = [("guide.md", b"# Hi".as_slice())];
    assert_eq!(
        admitted_guided(
            "kanban-board",
            &[one("mcp.guide", true)],
            &extra,
            Provenance::Loose
        )
        .map(|one| one.provenance()),
        Ok(Provenance::Loose)
    );
    assert_eq!(
        admitted_guided(
            "kanban-board",
            &[one("mcp.guide", true)],
            &extra,
            Provenance::Listed
        )
        .map(|one| one.provenance()),
        Ok(Provenance::Listed)
    );
}

#[test]
fn a_package_built_from_parts_cannot_carry_a_guide() {
    let manifest = manifest_bytes("kanban-board", &one("mcp.guide", false));
    let mut files = BTreeMap::new();
    files.insert(
        "manifest.json".to_owned(),
        crate::package::sha256(&manifest),
    );
    files.insert("guide.md".to_owned(), crate::package::sha256(b"# Hi"));
    let package = Package::from_parts(files, manifest).unwrap();

    assert_eq!(
        admit(&package, Provenance::Loose).map(|one| one.provenance()),
        Err(bad_guide("guide.md", "not read with the package"))
    );
}

const OPENING: &str = r#"{"id":"kanban-board","name":"Kanban","version":"1.0.0","api":"1.0.0",
    "description":"A board.","author":{"name":"Ana","url":"https://example.com"},"repository":"https://example.com/kanban","license":"MIT","tisty":">=1.0.0","platforms":["windows","macos","linux"],
    "permissions":[{"id":"ui.commands","why":"It needs it.","required":true},{"id":"ui.views","why":"It needs it.","required":true}],
    "contributes":{"commands":[{"id":"go","title":"Go"}],
    "views":[{"id":"board","title":"Board","icon":"kanban","entry":"ui/board.html"}]}}"#;

fn admitted_opening(pages: &[&str]) -> Result<Admission, Refusal> {
    let mut all = BTreeMap::new();
    all.insert("manifest.json".to_owned(), OPENING.as_bytes().to_vec());
    for page in pages {
        all.insert((*page).to_owned(), b"<html></html>".to_vec());
    }
    let package = Package::from_contents(all).unwrap();
    admit(&package, Provenance::Loose)
}

#[test]
fn an_entry_the_manifest_opens_and_the_package_lacks_is_refused() {
    assert_eq!(
        admitted_opening(&["ui/board.html"]).map(|one| one.provenance()),
        Err(Refusal::EntryMissing("index.html".to_owned()))
    );
    assert_eq!(
        admitted_opening(&["index.html"]).map(|one| one.provenance()),
        Err(Refusal::EntryMissing("ui/board.html".to_owned()))
    );
    assert_eq!(
        admitted_opening(&[]).map(|one| one.provenance()),
        Err(Refusal::EntryMissing("index.html".to_owned()))
    );
}

#[test]
fn a_package_with_every_entry_the_manifest_opens_is_admitted() {
    let admission = admitted_opening(&["index.html", "ui/board.html"]).unwrap();

    assert_eq!(admission.provenance(), Provenance::Loose);
    assert_eq!(ids(admission.offered.iter()), ["ui.commands", "ui.views"]);
}

fn admitted_on(systems: &str) -> Result<Admission, Refusal> {
    let mut all = contents("kanban-board", "");
    let said = String::from_utf8(manifest_bytes("kanban-board", ""))
        .unwrap()
        .replace(
            r#""platforms":["windows","macos","linux"]"#,
            &format!(r#""platforms":[{systems}]"#),
        );
    all.insert("manifest.json".to_owned(), said.into_bytes());
    admit(&Package::from_contents(all).unwrap(), Provenance::Loose)
}

#[test]
fn a_plugin_for_another_system_only_is_refused() {
    let other = ["windows", "macos", "linux"]
        .into_iter()
        .find(|one| *one != std::env::consts::OS)
        .unwrap();
    let shown = match other {
        "windows" => "Windows",
        "macos" => "macOS",
        _ => "Linux",
    };

    assert_eq!(
        admitted_on(&format!(r#""{other}""#)).map(|one| one.provenance()),
        Err(Refusal::OtherSystem(shown.to_owned()))
    );
}

#[test]
fn a_plugin_that_lists_this_system_among_others_is_admitted() {
    let this = std::env::consts::OS;
    let other = ["windows", "macos", "linux"]
        .into_iter()
        .find(|one| *one != this)
        .unwrap();

    assert!(admitted_on(&format!(r#""{this}""#)).is_ok());
    assert!(admitted_on(&format!(r#""{other}","{this}""#)).is_ok());
}

#[test]
fn a_plugin_is_judged_for_the_system_it_is_given() {
    let mut all = contents("kanban-board", "");
    let said = String::from_utf8(manifest_bytes("kanban-board", ""))
        .unwrap()
        .replace(
            r#""platforms":["windows","macos","linux"]"#,
            r#""platforms":["macos"]"#,
        );
    all.insert("manifest.json".to_owned(), said.into_bytes());
    let package = Package::from_contents(all).unwrap();
    let on = |system| Here {
        system: Some(system),
        ..Here::now()
    };

    assert!(admit_on(&package, Provenance::Loose, &on(runs::Platform::Macos)).is_ok());
    assert_eq!(
        admit_on(&package, Provenance::Loose, &on(runs::Platform::Linux))
            .map(|one| one.provenance()),
        Err(Refusal::OtherSystem("macOS".to_owned()))
    );
}

fn drawing(id: &str, language: &str) -> Vec<u8> {
    let manifest = String::from_utf8(manifest_bytes(id, &one("ui.blocks", true))).unwrap();
    manifest
        .replace(
            r#""contributes":{}"#,
            &format!(
                r#""contributes":{{"blocks":[{{"language":"{language}","title":"Chart","entry":"chart.html"}}]}}"#
            ),
        )
        .into_bytes()
}

fn admitted_drawing(
    id: &str,
    language: &str,
    provenance: Provenance,
) -> Result<Admission, Refusal> {
    let manifest = drawing(id, language);
    admitted_guided(
        id,
        &[one("ui.blocks", true)],
        &[("manifest.json", &manifest), ("chart.html", b"<p>x</p>")],
        provenance,
    )
}

#[test]
fn a_loose_or_listed_plugin_claiming_the_mermaid_fence_is_refused_for_it() {
    for provenance in [Provenance::Loose, Provenance::Listed] {
        assert_eq!(
            admitted_drawing("kanban-board", "mermaid", provenance).map(|one| one.provenance()),
            Err(Refusal::ReviewedFence("mermaid"))
        );
    }
}

#[test]
fn a_reviewed_plugin_claiming_the_mermaid_fence_is_admitted() {
    for provenance in [Provenance::Reviewed, Provenance::ReviewedToChangeTisty] {
        let admission = admitted_drawing("kanban-board", "mermaid", provenance).unwrap();
        assert!(admission.provenance() >= Provenance::Reviewed);
        assert_eq!(admission.manifest().contributes.blocks.len(), 1);
    }
}

#[test]
fn a_plugin_whose_own_id_is_mermaid_is_under_the_same_rule() {
    assert_eq!(
        admitted_drawing("mermaid", "mermaid", Provenance::Listed).map(|one| one.provenance()),
        Err(Refusal::ReviewedFence("mermaid"))
    );
    assert!(admitted_drawing("mermaid", "mermaid", Provenance::Reviewed).is_ok());
}

fn admitted_called(
    id: &str,
    name: &str,
    said: &str,
    seal: Provenance,
) -> Result<Admission, Refusal> {
    let mut all = contents(id, "");
    let mut manifest: serde_json::Value = serde_json::from_slice(&manifest_bytes(id, "")).unwrap();
    manifest["name"] = name.into();
    all.insert(
        "manifest.json".to_owned(),
        serde_json::to_vec(&manifest).unwrap(),
    );
    let words = serde_json::json!({ "name": said });
    all.insert(
        "locales/es.json".to_owned(),
        serde_json::to_vec(&words).unwrap(),
    );
    admit(&Package::from_contents(all).unwrap(), seal)
}

#[test]
fn a_name_that_passes_for_tistys_is_refused_in_the_manifest_and_in_a_translation() {
    for provenance in [Provenance::Loose, Provenance::Listed, Provenance::Reviewed] {
        for (name, said, taken) in [("Tisty", "Tablero", "Tisty"), ("Board", "Diario", "Diario")] {
            assert_eq!(
                admitted_called("kanban-board", name, said, provenance).map(|one| one.provenance()),
                Err(Refusal::TistysName(taken.to_owned()))
            );
        }
    }
}

#[test]
fn an_official_goes_by_its_own_name() {
    let own = Provenance::ReviewedToChangeTisty;

    assert!(admitted_called("diary", "Diary", "Diario", own).is_ok());
}

#[test]
fn a_plugin_may_be_named_after_a_code_language_and_draws_only_under_its_name() {
    for id in ["json", "python", "toml", "shell"] {
        let own = format!("{id}:{id}");
        assert_eq!(
            manifest::read(&drawing(id, &own)).map(|one| one.id),
            Ok(id.to_owned())
        );
        assert!(
            matches!(
                manifest::read(&drawing(id, id)),
                Err(Refusal::BadContribution { .. })
            ),
            "{id}"
        );
    }
}

#[test]
fn a_plugin_never_draws_the_blocks_of_a_bare_language() {
    for language in ["json", "py", "kanban-board", "kanban-board:json"] {
        let read = manifest::read(&drawing("kanban-board", language));
        assert_eq!(read.is_ok(), language.contains(':'), "{language}");
    }
}

#[test]
fn the_fences_tisty_keeps_are_refused_to_a_plugin_whatever_its_review_or_id() {
    for language in ["mmd", "widget", "math"] {
        for id in ["kanban-board", language] {
            assert!(
                matches!(
                    manifest::read(&drawing(id, language)),
                    Err(Refusal::BadContribution { .. })
                ),
                "{id} {language}"
            );
        }
    }
}

#[test]
fn an_update_without_the_review_its_older_version_had_is_refused_by_admit() {
    assert!(admitted_drawing("kanban-board", "mermaid", Provenance::Reviewed).is_ok());
    assert_eq!(
        admitted_drawing("kanban-board", "mermaid", Provenance::Loose).map(|one| one.provenance()),
        Err(Refusal::ReviewedFence("mermaid"))
    );
}

fn admitted_titling(title: &str, said: &str, seal: Provenance) -> Result<Admission, Refusal> {
    let manifest = String::from_utf8(drawing("kanban-board", "kanban-board:chart"))
        .unwrap()
        .replace(r#""title":"Chart""#, &format!(r#""title":"{title}""#));
    let words = serde_json::json!({ "blocks": { "kanban-board:chart": said } });
    admitted_guided(
        "kanban-board",
        &[one("ui.blocks", true)],
        &[
            ("manifest.json", manifest.as_bytes()),
            ("chart.html", b"<p>x</p>"),
            ("locales/es.json", &serde_json::to_vec(&words).unwrap()),
        ],
        seal,
    )
}

#[test]
fn a_block_titled_as_tisty_is_refused_in_the_manifest_and_in_a_translation() {
    for provenance in [Provenance::Loose, Provenance::Listed, Provenance::Reviewed] {
        for (title, said) in [("Tisty", "Grafico"), ("Chart", "Tisty")] {
            assert_eq!(
                admitted_titling(title, said, provenance).map(|one| one.provenance()),
                Err(Refusal::TistysName("Tisty".to_owned()))
            );
        }
        assert!(admitted_titling("Chart", "Grafico", provenance).is_ok());
    }
}

#[test]
fn a_license_of_a_later_tisty_says_that_this_one_is_old_and_no_other_does() {
    let judged = |license: &str, first: &str| {
        let mut all = contents("kanban-board", "");
        let said = String::from_utf8(manifest_bytes("kanban-board", ""))
            .unwrap()
            .replace(r#""license":"MIT""#, &format!(r#""license":"{license}""#))
            .replace(">=1.0.0", first);
        all.insert("manifest.json".to_owned(), said.into_bytes());
        let here = Here {
            version: semver::Version::new(1, 61, 0),
            system: Some(crate::runs::Platform::Windows),
        };
        admit_on(
            &Package::from_contents(all).unwrap(),
            Provenance::Loose,
            &here,
        )
        .map(|_| ())
    };

    assert_eq!(
        judged("0BSD", ">=1.62.0"),
        Err(Refusal::OtherTisty("1.62.0".to_owned()))
    );
    assert_eq!(
        judged("0BSD", ">=1.61.0"),
        Err(Refusal::BadLicense("0BSD".to_owned()))
    );
    assert_eq!(judged("MIT AND LicenseRef-ART-1.0", ">=1.61.0"), Ok(()));
}
