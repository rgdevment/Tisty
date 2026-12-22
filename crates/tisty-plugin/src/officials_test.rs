use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use jiff::Timestamp;
use tisty_share_proto::identity::{Root, ShareKey};

use crate::archive::{LIMITS, weighed};
use crate::bridge::{Kind, NOT_YET, Target, holds, reaches};
use crate::manifest::{self, Manifest};
use crate::package::{LISTING, Package, REVIEW};
use crate::permission::Class;
use crate::runs::{Here, Platform};
use crate::trust::{Level, Provenance, Roots, listed, reviewed};
use crate::{Admission, RESERVED_IDS, Refusal, admit_on, api, guide, install};

const IDS: [&str; 2] = ["agents", "brain"];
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

enum Seal {
    None,
    Listing,
    Review(Level),
}

fn root(n: u8) -> Root {
    Root::from_bytes(&[n; 32])
}

fn share() -> ShareKey {
    ShareKey::from_bytes(&[2; 32])
}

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

fn package(id: &str, seal: Seal) -> Package {
    let bare = Package::from_contents(contents(id)).unwrap();
    let manifest = manifest_of(id);
    let at = Timestamp::from_second(1_000).unwrap();
    let mut all = contents(id);
    match seal {
        Seal::None => {}
        Seal::Listing => {
            let certificate = root(5).certify(&share().public(), at);
            let seal = listed(&share(), &certificate, &manifest, &bare).unwrap();
            all.insert(LISTING.to_owned(), serde_json::to_vec(&seal).unwrap());
        }
        Seal::Review(level) => {
            let certificate = root(1).certify(&share().public(), at);
            let seal = reviewed(&share(), &certificate, level, &manifest, &bare).unwrap();
            all.insert(REVIEW.to_owned(), serde_json::to_vec(&seal).unwrap());
        }
    }
    Package::from_contents(all).unwrap()
}

// Not every plugin of Tisty is for the system these tests run on, as Linux, and what they check is not the system.
fn windows() -> Here {
    Here {
        system: Some(Platform::Windows),
        ..Here::now()
    }
}

fn admitted(id: &str, seal: Seal) -> Result<Admission, Refusal> {
    let (maker, directory) = (root(1).person().shown(), root(5).person().shown());
    admit_on(
        &package(id, seal),
        Roots {
            maker: &maker,
            directory: &directory,
        },
        &[],
        &windows(),
    )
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
fn each_official_manifest_asks_for_the_guide_permission() {
    for id in IDS {
        let asked = manifest_of(id)
            .permissions
            .iter()
            .any(|one| one.rule.id == guide::PERMISSION && one.required);

        assert!(asked, "{id}");
    }
}

#[test]
fn each_official_plugin_carries_a_base_guide_and_every_guide_reads_within_the_limit() {
    for id in IDS {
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
fn each_official_folder_builds_into_a_package_that_keeps_its_guides() {
    for id in IDS {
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
fn cerebro_is_admitted_with_a_review_and_offered_every_permission() {
    let admission = admitted("brain", Seal::Review(Level::Reviewed)).unwrap();

    assert_eq!(admission.provenance(), Provenance::Reviewed);
    assert_eq!(
        admission.offered().len(),
        manifest_of("brain").permissions.len()
    );
    assert!(admission.withheld().is_empty());
    assert!(admission.is_official());
}

#[test]
fn cerebro_is_also_admitted_with_the_review_that_may_change_tisty() {
    let admission = admitted("brain", Seal::Review(Level::ReviewedToChangeTisty)).unwrap();

    assert!(admission.is_official());
    assert!(admission.withheld().is_empty());
}

#[test]
fn agents_is_admitted_with_a_plain_review_and_offered_every_permission() {
    let admission = admitted("agents", Seal::Review(Level::Reviewed)).unwrap();
    let wanted = manifest_of("agents");

    assert_eq!(admission.provenance(), Provenance::Reviewed);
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
    let admission = admitted("agents", Seal::Review(Level::Reviewed)).unwrap();
    let record = install::choose(&admission, install::Path::RequiredOnly, false, &[])
        .unwrap()
        .expect("the installer's copy is installed");

    let doc = |root| Target::Doc {
        folders: &[],
        root,
        held_back: false,
        kind: Kind::DOC,
    };
    for permission in ["docs.read", "docs.write"] {
        let grant = record.granted.iter().find(|one| one.id == permission);
        assert_eq!(grant.and_then(|one| one.within.clone()), None);
        assert!(
            reaches(&record, permission, doc(Some(manifest::Root::Agents))),
            "{permission}"
        );
        assert!(!reaches(&record, permission, doc(None)), "{permission}");
    }
}

#[test]
fn an_official_installs_with_all_it_requires_as_tisty_serves_each_of_them() {
    for id in IDS {
        let admission = admitted(id, Seal::Review(Level::Reviewed)).unwrap();
        let record = install::choose(&admission, install::Path::RequiredOnly, false, &[])
            .unwrap()
            .expect("the installer's copy is installed");

        for one in admission.required() {
            let named = &one.rule.id;
            assert!(!NOT_YET.contains(named), "{id} requires {named}");
            assert!(holds(&record, named), "{id} was not given {named}");
        }
    }
    let agents = manifest_of("agents");
    let writes = agents
        .permissions
        .iter()
        .find(|one| one.rule.id == "docs.write");
    assert!(writes.is_some_and(|one| one.required));
}

#[test]
fn a_loose_or_listed_copy_of_an_official_id_is_refused() {
    for id in IDS {
        for seal in [Seal::None, Seal::Listing] {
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
    for one in &manifest_of("brain").permissions {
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

#[test]
fn agents_reads_and_writes_docs_over_the_agents_root_and_names_no_linux() {
    let wanted = manifest_of("agents");
    for id in ["docs.read", "docs.write"] {
        let one = wanted
            .permissions
            .iter()
            .find(|one| one.rule.id == id)
            .unwrap();
        assert_eq!(one.reach, manifest::Reach::Root(manifest::Root::Agents));
    }
    assert!(!wanted.platforms.contains(&Platform::Linux));
}

#[test]
fn a_built_package_carries_the_same_files_its_plugin_keeps() {
    for id in IDS {
        let built = plugin_dir(id).join("package");
        if !built.is_dir() {
            continue;
        }
        for name in CARRIED {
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
            !all.contains_key(REVIEW) && !all.contains_key(LISTING),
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
        let admission = admitted(id, Seal::Review(Level::ReviewedToChangeTisty)).unwrap();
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
        let admission = admitted(id, Seal::Review(Level::ReviewedToChangeTisty)).unwrap();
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
fn each_official_manifest_is_under_the_license_of_tisty() {
    for id in IDS {
        assert_eq!(manifest_of(id).license, "AGPL-3.0-only", "{id}");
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
    let manifest = manifest_of("brain");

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

fn probe_contents() -> BTreeMap<String, Vec<u8>> {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../app/e2e/plugins/probe");
    let mut all = BTreeMap::new();
    walk(&folder, &folder, &mut all);
    all
}

#[test]
fn the_probe_of_the_end_to_end_checks_is_admitted_under_the_seal_its_permissions_need() {
    let bare = Package::from_contents(probe_contents()).unwrap();
    let manifest = manifest::read(bare.manifest()).unwrap();
    assert!(
        manifest
            .permissions
            .iter()
            .all(|one| one.rule.class <= Class::Risky)
    );
    let certificate = root(5).certify(&share().public(), Timestamp::from_second(1_000).unwrap());
    let seal = listed(&share(), &certificate, &manifest, &bare).unwrap();
    let mut all = probe_contents();
    all.insert(LISTING.to_owned(), serde_json::to_vec(&seal).unwrap());
    let (maker, directory) = (root(1).person().shown(), root(5).person().shown());

    let admission = admit_on(
        &Package::from_contents(all).unwrap(),
        Roots {
            maker: &maker,
            directory: &directory,
        },
        &[],
        &windows(),
    );

    assert!(admission.is_ok(), "{admission:?}");
    assert!(weighed(&probe_contents(), LIMITS).is_ok());
}
