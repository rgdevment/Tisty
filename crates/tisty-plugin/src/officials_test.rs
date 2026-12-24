use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use crate::archive::{LIMITS, weighed};
use crate::bridge::{Kind, NOT_YET, Target, holds, reaches};
use crate::manifest::{self, Manifest};
use crate::package::Package;
use crate::permission::Class;
use crate::runs::{Here, Platform};
use crate::trust::Provenance;
use crate::{Admission, RESERVED_IDS, Refusal, admit_on, api, fences, guide, install};

const IDS: [&str; 4] = ["agents", "brainsty", "diary", "ideas"];
const GUIDED: [&str; 2] = ["agents", "brainsty"];
const GUIDES: [&str; 3] = ["guide.md", "guide.en.md", "guide.fr.md"];
const CARRIED: [&str; 9] = [
    "manifest.json",
    "guide.md",
    "guide.en.md",
    "guide.fr.md",
    "LICENSE",
    "README.md",
    "locales/es.json",
    "locales/en.json",
    "locales/fr.json",
];

fn file(id: &str, name: &str) -> Vec<u8> {
    let path = format!(
        "{}/../../core-plugins/{id}/{name}",
        env!("CARGO_MANIFEST_DIR")
    );
    std::fs::read(&path).unwrap_or_else(|why| panic!("{path}: {why}"))
}

fn plugin_dir(id: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("../../core-plugins/{id}"))
}

fn walk(root: &Path, at: &Path, into: &mut BTreeMap<String, Vec<u8>>) {
    for entry in std::fs::read_dir(at).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            walk(root, &path, into);
            continue;
        }
        let name = path
            .strip_prefix(root)
            .unwrap()
            .to_string_lossy()
            .replace('\\', "/");
        into.insert(name, std::fs::read(&path).unwrap());
    }
}

// A plugin with code ships what its build leaves in package/; one without ships its six files.
fn contents(id: &str) -> BTreeMap<String, Vec<u8>> {
    let built = plugin_dir(id).join("package");
    if built.is_dir() {
        let mut all = BTreeMap::new();
        walk(&built, &built, &mut all);
        return all;
    }
    CARRIED
        .iter()
        .map(|name| ((*name).to_owned(), file(id, name)))
        .collect()
}

fn manifest_of(id: &str) -> Manifest {
    manifest::read(&file(id, "manifest.json")).unwrap()
}

// Not every plugin of Tisty is for the system these tests run on, as Linux, and what they check is not the system.
fn windows() -> Here {
    Here {
        system: Some(Platform::Windows),
        ..Here::now()
    }
}

fn admitted(id: &str, seal: Provenance) -> Result<Admission, Refusal> {
    let package = Package::from_contents(contents(id)).unwrap();
    admit_on(&package, seal, &windows())
}

#[test]
fn each_official_manifest_reads_under_its_own_reserved_id() {
    for id in IDS {
        let manifest = manifest_of(id);

        assert_eq!(manifest.id, id);
        assert!(RESERVED_IDS.contains(&id));
    }
}

#[test]
fn each_official_manifest_asks_for_an_api_tisty_serves() {
    for id in IDS {
        let manifest = manifest_of(id);

        assert!(api::served(&manifest.api.to_string()).is_ok(), "{id}");
    }
}

#[test]
fn each_guided_official_asks_for_the_guide_permission() {
    for id in GUIDED {
        let asked = manifest_of(id)
            .permissions
            .iter()
            .any(|one| one.rule.id == guide::PERMISSION && one.required);

        assert!(asked, "{id}");
    }
}

#[test]
fn each_guided_official_carries_a_base_guide_and_every_guide_reads_within_the_limit() {
    for id in GUIDED {
        assert!(
            std::path::Path::new(&format!(
                "{}/../../core-plugins/{id}/guide.md",
                env!("CARGO_MANIFEST_DIR")
            ))
            .exists(),
            "{id}"
        );
        for name in GUIDES {
            let bytes = file(id, name);
            let text = guide::read(name, &bytes).unwrap_or_else(|why| panic!("{id}/{name}: {why}"));

            assert!(text.chars().count() <= guide::LONGEST_GUIDE, "{id}/{name}");
            assert!(!text.trim().is_empty(), "{id}/{name}");
        }
    }
}

#[test]
fn each_guided_official_builds_into_a_package_that_keeps_its_guides() {
    for id in GUIDED {
        let package = Package::from_contents(contents(id)).unwrap();

        assert_eq!(package.guides().len(), GUIDES.len(), "{id}");
        assert!(
            CARRIED
                .iter()
                .all(|name| package.files().contains_key(*name))
        );
    }
}

#[test]
fn an_official_is_admitted_only_as_tistys_own_and_offered_every_permission() {
    for id in IDS {
        assert_eq!(
            admitted(id, Provenance::Reviewed).unwrap_err(),
            Refusal::ReservedId(id.to_owned())
        );
        let admission = admitted(id, Provenance::ReviewedToChangeTisty).unwrap();

        assert_eq!(admission.offered().len(), manifest_of(id).permissions.len());
        assert!(admission.withheld().is_empty(), "{id}");
        assert!(admission.is_official(), "{id}");
    }
}

#[test]
fn agents_is_admitted_as_tistys_own_with_every_required_permission() {
    let admission = admitted("agents", Provenance::ReviewedToChangeTisty).unwrap();
    let wanted = manifest_of("agents");

    assert_eq!(admission.provenance(), Provenance::ReviewedToChangeTisty);
    assert!(admission.is_official());
    assert!(admission.withheld().is_empty());
    assert_eq!(admission.offered().len(), wanted.permissions.len());
    assert_eq!(
        admission.required().count(),
        wanted.permissions.iter().filter(|one| one.required).count()
    );
}

#[test]
fn agents_laid_down_by_the_installer_reaches_the_agents_folder_with_nothing_chosen() {
    let admission = admitted("agents", Provenance::ReviewedToChangeTisty).unwrap();
    let record = install::choose(&admission, install::Path::RequiredOnly, false, &[])
        .unwrap()
        .expect("the installer's copy is installed");

    let doc = |root| Target::Doc {
        folders: &[],
        root,
        held_back: false,
        kind: Kind::DOC,
    };
    let grant = record.granted.iter().find(|one| one.id == "docs.read");
    assert_eq!(grant.and_then(|one| one.within.clone()), None);
    assert!(reaches(
        &record,
        "docs.read",
        doc(Some(manifest::Root::Agents))
    ));
    assert!(!reaches(&record, "docs.read", doc(None)));
}

#[test]
fn an_official_installs_with_all_it_requires_as_tisty_serves_each_of_them() {
    for id in IDS {
        let admission = admitted(id, Provenance::ReviewedToChangeTisty).unwrap();
        let record = install::choose(&admission, install::Path::RequiredOnly, false, &[])
            .unwrap()
            .expect("the installer's copy is installed");

        for one in admission.required() {
            let named = &one.rule.id;
            assert!(!NOT_YET.contains(named), "{id} requires {named}");
            assert!(holds(&record, named), "{id} was not given {named}");
        }
    }
}

#[test]
fn a_loose_or_listed_copy_of_an_official_id_is_refused() {
    for id in IDS {
        for seal in [Provenance::Loose, Provenance::Listed] {
            assert_eq!(
                admitted(id, seal).unwrap_err(),
                Refusal::ReservedId(id.to_owned()),
                "{id}"
            );
        }
    }
}

#[test]
fn cerebro_asks_for_nothing_critical_and_nothing_that_changes_tisty() {
    for one in &manifest_of("brainsty").permissions {
        assert!(one.rule.class < Class::Critical, "{}", one.rule.id);
        assert!(!one.rule.changes_tisty, "{}", one.rule.id);
    }
}

#[test]
fn agents_leaves_the_files_outside_tisty_the_scripts_and_the_door_to_the_core() {
    let wanted = manifest_of("agents");

    assert!(wanted.linked.is_empty());
    for one in &wanted.permissions {
        let id = one.rule.id;
        assert!(
            !id.starts_with("linked.")
                && !["processes.run", "mcp.guard", "docs.protect"].contains(&id),
            "{id}"
        );
    }
}

#[test]
fn agents_asks_to_read_and_to_resolve_the_agents_files_and_the_second_is_critical() {
    let wanted = manifest_of("agents");
    for id in ["agents.read", "agents.resolve"] {
        let one = wanted
            .permissions
            .iter()
            .find(|one| one.rule.id == id)
            .unwrap_or_else(|| panic!("{id}"));
        assert!(one.required, "{id}");
        assert_eq!(one.reach, manifest::Reach::Everything, "{id}");
    }
    let critical: Vec<&str> = wanted
        .permissions
        .iter()
        .filter(|one| one.rule.class == Class::Critical)
        .map(|one| one.rule.id)
        .collect();
    assert!(critical.contains(&"agents.resolve"), "{critical:?}");
}

#[test]
fn no_official_asks_to_change_tisty() {
    for id in IDS {
        assert!(
            manifest_of(id)
                .permissions
                .iter()
                .all(|one| !one.rule.changes_tisty),
            "{id}"
        );
    }
}

// On a Mac whose WebKit lets a frame hint at a connection these are the only ones that open.
#[test]
fn no_official_asks_for_the_network_nor_hints_at_a_connection() {
    for id in crate::bundled::OFFICIALS {
        let manifest = manifest_of(id);
        assert!(
            manifest
                .permissions
                .iter()
                .all(|one| !one.rule.id.starts_with("network.")),
            "{id}"
        );
        let mut hints = Vec::new();
        let staged = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../app/src-tauri/officials")
            .join(id);
        for part in ["src", "sdk", "package", "staged"] {
            let at = match part {
                "staged" if !staged.is_dir() => continue,
                "staged" => staged.clone(),
                _ => plugin_dir(id).join(part),
            };
            let mut written = BTreeMap::new();
            walk(&at, &at, &mut written);
            assert!(!written.is_empty(), "{id}/{part}");
            for (name, bytes) in written {
                let said = String::from_utf8_lossy(&bytes).to_ascii_lowercase();
                for hint in ["preconnect", "prefetch"] {
                    let times = said.matches(hint).count();
                    if times > 0 {
                        hints.push((format!("{part}/{name}"), hint, times));
                    }
                }
            }
        }
        // React DOM ships both helpers in its bundle; a third mention would be somebody calling one.
        hints.retain(|(at, _, times)| {
            let bundled = id == "diagrams" && at.ends_with("/window.js") && !at.starts_with("src");
            !(bundled && *times == 2)
        });
        assert_eq!(hints, Vec::new(), "{id}");
    }
}

#[test]
fn agents_reads_docs_over_the_agents_root_writes_none_itself_and_names_no_linux() {
    let wanted = manifest_of("agents");
    let asked = |id| wanted.permissions.iter().find(|one| one.rule.id == id);
    let reads = asked("docs.read").unwrap();
    assert_eq!(reads.reach, manifest::Reach::Root(manifest::Root::Agents));
    assert!(asked("docs.write").is_none());
    assert!(!wanted.platforms.contains(&Platform::Linux));
}

#[test]
fn a_built_package_carries_the_same_files_its_plugin_keeps() {
    for id in IDS {
        let built = plugin_dir(id).join("package");
        if !built.is_dir() {
            continue;
        }
        for name in CARRIED
            .into_iter()
            .filter(|name| GUIDED.contains(&id) || !name.starts_with("guide"))
        {
            let shipped = std::fs::read(built.join(name)).unwrap();
            assert_eq!(
                shipped,
                file(id, name),
                "{id}/package/{name} is stale: run its build"
            );
        }
    }
}

#[test]
fn a_built_package_holds_no_seal_and_fits_the_archive_limits() {
    for id in IDS {
        let all = contents(id);
        assert!(
            !all.contains_key("review.json") && !all.contains_key("listing.json"),
            "{id}"
        );
        let total: u64 = all.values().map(|bytes| bytes.len() as u64).sum();
        assert!(all.len() <= LIMITS.files, "{id}");
        assert!(total <= LIMITS.total_bytes, "{id}: {total}");
        for (name, bytes) in &all {
            assert!(bytes.len() as u64 <= LIMITS.file_bytes, "{id}/{name}");
        }
        assert!(Package::from_contents(all).is_ok(), "{id}");
    }
}

#[test]
fn each_view_an_official_contributes_is_a_file_its_package_holds() {
    for id in IDS {
        let all = contents(id);
        for view in &manifest_of(id).contributes.views {
            assert!(all.contains_key(&view.entry), "{id}: {}", view.entry);
        }
    }
}

#[test]
fn each_official_names_itself_and_titles_all_it_adds_in_every_language_tisty_speaks() {
    for id in IDS {
        let manifest = manifest_of(id);
        let admission = admitted(id, Provenance::ReviewedToChangeTisty).unwrap();
        for tongue in crate::guide::TONGUES {
            let said = admission
                .locales()
                .get(*tongue)
                .unwrap_or_else(|| panic!("{id} has no locales/{tongue}.json"));
            assert!(said.name.is_some(), "{id}/{tongue}: name");
            assert!(said.description.is_some(), "{id}/{tongue}: description");
            let adds = &manifest.contributes;
            for (kind, ids, titled) in [
                (
                    "views",
                    adds.views
                        .iter()
                        .map(|one| one.id.as_str())
                        .collect::<Vec<_>>(),
                    &said.views,
                ),
                (
                    "commands",
                    adds.commands.iter().map(|one| one.id.as_str()).collect(),
                    &said.commands,
                ),
                (
                    "bars",
                    adds.bars.iter().map(|one| one.id.as_str()).collect(),
                    &said.bars,
                ),
            ] {
                for one in ids {
                    assert!(titled.contains_key(one), "{id}/{tongue}: {kind}.{one}");
                }
            }
        }
    }
}

#[test]
fn the_english_words_of_each_official_are_its_manifest_s_own() {
    for id in IDS {
        let manifest = manifest_of(id);
        let admission = admitted(id, Provenance::ReviewedToChangeTisty).unwrap();
        let en = &admission.locales()[crate::locale::FALLBACK];
        assert_eq!(en.name.as_deref(), Some(manifest.name.as_str()), "{id}");
        assert_eq!(
            en.description.as_deref(),
            Some(manifest.description.as_str()),
            "{id}"
        );
        for view in &manifest.contributes.views {
            assert_eq!(en.views.get(&view.id), Some(&view.title), "{id}");
        }
    }
}

#[test]
fn each_official_is_under_mit_with_the_reciprocity_terms_and_carries_them() {
    for id in IDS {
        assert_eq!(
            manifest_of(id).license,
            "MIT AND LicenseRef-ART-1.0",
            "{id}"
        );
        assert!(contents(id).contains_key("ART.md"), "{id}");
    }
}

#[test]
fn each_official_says_how_it_is_found_in_every_language() {
    for id in IDS {
        let manifest = manifest_of(id);
        assert!(!manifest.categories.is_empty(), "{id}");
        assert!(
            !manifest.keywords.is_empty() && manifest.about.is_some(),
            "{id}"
        );
        let admission = admitted(id, Provenance::ReviewedToChangeTisty).unwrap();
        for tongue in ["es", "fr"] {
            let said = &admission.locales()[tongue];
            assert!(
                !said.keywords.is_empty() && said.about.is_some(),
                "{id}/{tongue}"
            );
        }
    }
}

#[test]
fn each_official_package_passes_the_weight_limit() {
    for id in IDS {
        assert!(weighed(&contents(id), LIMITS).is_ok(), "{id}");
    }
}

#[test]
fn cerebro_bundles_its_libraries_and_asks_for_the_permission_as_required() {
    let manifest = manifest_of("brainsty");

    assert!(!manifest.bundles.is_empty());
    assert!(
        manifest
            .permissions
            .iter()
            .any(|one| one.rule.id == crate::libraries::PERMISSION && one.required)
    );
    // Its build sews the globe into sigma's own shaders, so no copy of Tisty's could stand in for it.
    let modified: Vec<&str> = manifest
        .bundles
        .iter()
        .filter(|one| one.modified)
        .map(|one| one.name.as_str())
        .collect();
    assert_eq!(modified, ["sigma"]);
}

const DIAGRAMS: &str = "diagrams";
const DIAGRAMS_CARRIED: [&str; 6] = [
    "manifest.json",
    "LICENSE",
    "README.md",
    "locales/es.json",
    "locales/en.json",
    "locales/fr.json",
];

#[test]
fn diagrams_has_a_reserved_id_its_manifest_reads_under() {
    assert!(RESERVED_IDS.contains(&DIAGRAMS));
    assert_eq!(manifest_of(DIAGRAMS).id, DIAGRAMS);
    assert!(api::served(&manifest_of(DIAGRAMS).api.to_string()).is_ok());
}

#[test]
fn diagrams_is_admitted_as_tistys_own_and_offered_every_permission() {
    let admission = admitted(DIAGRAMS, Provenance::ReviewedToChangeTisty).unwrap();

    assert_eq!(admission.provenance(), Provenance::ReviewedToChangeTisty);
    assert_eq!(
        admission.offered().len(),
        manifest_of(DIAGRAMS).permissions.len()
    );
    assert!(admission.withheld().is_empty());
    assert!(admission.is_official());
    assert!(admission.guides().is_empty());
}

#[test]
fn diagrams_is_refused_when_it_is_not_tistys_own() {
    for seal in [Provenance::Loose, Provenance::Listed, Provenance::Reviewed] {
        assert_eq!(
            admitted(DIAGRAMS, seal).unwrap_err(),
            Refusal::ReservedId(DIAGRAMS.to_owned())
        );
    }
}

#[test]
fn diagrams_claims_the_mermaid_fence_which_only_a_review_may_take() {
    let manifest = manifest_of(DIAGRAMS);

    assert!(fences::claims(&manifest.contributes));
    assert!(fences::may_claim(Provenance::Reviewed));
    assert!(fences::may_claim(Provenance::ReviewedToChangeTisty));
    assert!(!fences::may_claim(Provenance::Listed));
    assert!(!fences::may_claim(Provenance::Loose));
}

#[test]
fn diagrams_borrows_mermaid_from_tisty_and_bundles_the_rest_of_what_it_needs() {
    let manifest = manifest_of(DIAGRAMS);

    assert_eq!(manifest.uses, ["mermaid@12"]);
    assert!(manifest.bundles.iter().all(|one| one.name != "mermaid"));
    assert!(
        manifest
            .permissions
            .iter()
            .any(|one| one.rule.id == crate::libraries::PERMISSION && one.required)
    );
    assert!(manifest.bundles.iter().all(|one| !one.modified));
}

#[test]
fn diagrams_asks_for_nothing_critical_and_nothing_that_changes_tisty() {
    for one in &manifest_of(DIAGRAMS).permissions {
        assert!(one.rule.class < Class::Critical, "{}", one.rule.id);
        assert!(!one.rule.changes_tisty, "{}", one.rule.id);
    }
}

#[test]
fn diagrams_names_itself_and_its_block_in_every_language_tisty_speaks() {
    let manifest = manifest_of(DIAGRAMS);
    let admission = admitted(DIAGRAMS, Provenance::ReviewedToChangeTisty).unwrap();

    for tongue in guide::TONGUES {
        let said = admission
            .locales()
            .get(*tongue)
            .unwrap_or_else(|| panic!("no locales/{tongue}.json"));
        assert!(said.name.is_some(), "{tongue}: name");
        assert!(said.description.is_some(), "{tongue}: description");
        for block in &manifest.contributes.blocks {
            assert!(said.blocks.contains_key(&block.language), "{tongue}");
        }
    }
    let en = &admission.locales()[crate::locale::FALLBACK];
    for block in &manifest.contributes.blocks {
        assert_eq!(en.blocks.get(&block.language), Some(&block.title));
    }
}

#[test]
fn diagrams_package_holds_every_page_it_contributes_and_the_files_its_plugin_keeps() {
    let all = contents(DIAGRAMS);
    for block in &manifest_of(DIAGRAMS).contributes.blocks {
        for page in [
            Some(&block.entry),
            block.window.as_ref(),
            block.picture.as_ref(),
        ]
        .into_iter()
        .flatten()
        {
            assert!(all.contains_key(page), "{page}");
        }
    }
    for name in DIAGRAMS_CARRIED {
        assert_eq!(
            all.get(name),
            Some(&file(DIAGRAMS, name)),
            "package/{name} is stale: run its build"
        );
    }
    assert!(!all.keys().any(|name| guide::is_guide(name)));
}

#[test]
fn diagrams_package_holds_no_seal_and_fits_the_archive_limits() {
    let all = contents(DIAGRAMS);
    let total: u64 = all.values().map(|bytes| bytes.len() as u64).sum();

    assert!(!all.contains_key("review.json") && !all.contains_key("listing.json"));
    assert!(all.len() <= LIMITS.files);
    assert!(total <= LIMITS.total_bytes, "{total}");
    assert!(
        all.values()
            .all(|bytes| bytes.len() as u64 <= LIMITS.file_bytes)
    );
    assert!(weighed(&all, LIMITS).is_ok());
    assert!(Package::from_contents(all).is_ok());
}

fn probe_contents() -> BTreeMap<String, Vec<u8>> {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../app/e2e/plugins/probe");
    let mut all = BTreeMap::new();
    walk(&folder, &folder, &mut all);
    all
}

#[test]
fn the_probe_of_the_end_to_end_checks_is_admitted_under_the_seal_its_permissions_need() {
    let package = Package::from_contents(probe_contents()).unwrap();
    let manifest = manifest::read(package.manifest()).unwrap();
    assert!(
        manifest
            .permissions
            .iter()
            .all(|one| one.rule.class <= Class::Risky)
    );

    let admission = admit_on(&package, Provenance::Listed, &windows());

    assert!(admission.is_ok(), "{admission:?}");
    assert!(weighed(&probe_contents(), LIMITS).is_ok());
}

#[test]
fn the_diary_opens_one_type_and_reads_no_other_document() {
    let narrowed = |permission: &str| {
        manifest_of("diary")
            .permissions
            .into_iter()
            .filter(|one| one.rule.id == permission)
            .map(|one| one.reach)
            .collect::<Vec<_>>()
    };
    let diary = manifest::Reach::Type("diary".to_owned());

    assert_eq!(narrowed("docs.private"), [diary]);
    assert!(narrowed("docs.read").is_empty());
    assert_eq!(narrowed("docs.write"), [manifest::Reach::Diary]);
}

#[test]
fn ideas_only_writes_in_the_diary_and_never_reads_it() {
    let asked = manifest_of("ideas").permissions;

    assert!(asked.iter().all(|one| one.rule.id != "docs.private"));
    assert!(
        asked
            .iter()
            .any(|one| one.rule.id == "docs.write" && one.reach == manifest::Reach::Diary)
    );
}
