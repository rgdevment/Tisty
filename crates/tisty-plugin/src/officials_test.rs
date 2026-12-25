use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use crate::archive::{LIMITS, weighed};
use crate::bridge::{Kind, NOT_YET, Target, holds, reaches};
use crate::bundled::OFFICIALS;
use crate::manifest::{self, Manifest};
use crate::package::Package;
use crate::permission::Class;
use crate::runs::{Here, Platform};
use crate::trust::Provenance;
use crate::{Admission, RESERVED_IDS, Refusal, admit_on, api, fences, guide, install};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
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

type Official = (String, BTreeMap<String, Vec<u8>>);

// The ones this build carries: none until they are published, and the five in a version that goes out.
fn carried() -> Vec<Official> {
    crate::published::brought(&root().join("app/src-tauri"))
        .unwrap()
        .into_iter()
        .collect()
}

fn samples() -> Vec<Official> {
    let folder = root().join("fixtures/officials");
    OFFICIALS
        .into_iter()
        .map(|id| {
            let (home, mut all) = (folder.join(id), BTreeMap::new());
            walk(&home, &home, &mut all);
            (id.to_owned(), all)
        })
        .collect()
}

fn each() -> Vec<Official> {
    [samples(), carried()].concat()
}

fn manifest_in(contents: &BTreeMap<String, Vec<u8>>) -> Manifest {
    manifest::read(&contents["manifest.json"]).unwrap()
}

fn carried_as(id: &str) -> Option<Manifest> {
    let (_, contents) = carried().into_iter().find(|(one, _)| one == id)?;
    Some(manifest_in(&contents))
}

// Not every plugin of Tisty is for the system these tests run on, as Linux, and what they check is not the system.
fn windows() -> Here {
    Here {
        system: Some(Platform::Windows),
        ..Here::now()
    }
}

fn admitted(contents: BTreeMap<String, Vec<u8>>, seal: Provenance) -> Result<Admission, Refusal> {
    let package = Package::from_contents(contents).unwrap();
    admit_on(&package, seal, &windows())
}

#[test]
fn each_official_reads_under_its_own_reserved_id_for_an_api_tisty_serves() {
    for (id, contents) in each() {
        let manifest = manifest_in(&contents);

        assert_eq!(manifest.id, id);
        assert!(RESERVED_IDS.contains(&&*id));
        assert!(api::served(&manifest.api.to_string()).is_ok(), "{id}");
    }
}

#[test]
fn an_official_is_admitted_only_as_tistys_own_and_offered_every_permission() {
    for (id, contents) in each() {
        for seal in [Provenance::Loose, Provenance::Listed, Provenance::Reviewed] {
            assert_eq!(
                admitted(contents.clone(), seal).unwrap_err(),
                Refusal::ReservedId(id.clone())
            );
        }
        let wanted = manifest_in(&contents).permissions.len();
        let admission = admitted(contents, Provenance::ReviewedToChangeTisty).unwrap();

        assert_eq!(admission.provenance(), Provenance::ReviewedToChangeTisty);
        assert_eq!(admission.offered().len(), wanted);
        assert!(admission.withheld().is_empty(), "{id}");
        assert!(admission.is_official(), "{id}");
    }
}

#[test]
fn agents_laid_down_by_the_installer_reaches_the_agents_folder_with_nothing_chosen() {
    for (_, contents) in each().into_iter().filter(|(id, _)| id == "agents") {
        let admission = admitted(contents, Provenance::ReviewedToChangeTisty).unwrap();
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
}

#[test]
fn an_official_installs_with_all_it_requires_as_tisty_serves_each_of_them() {
    for (id, contents) in each() {
        let admission = admitted(contents, Provenance::ReviewedToChangeTisty).unwrap();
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
fn an_official_that_explains_itself_to_agents_asks_for_it_and_its_guides_read_within_the_limit() {
    for (id, contents) in each() {
        let asked = manifest_in(&contents)
            .permissions
            .iter()
            .any(|one| one.rule.id == guide::PERMISSION && one.required);
        assert_eq!(asked, contents.contains_key("guide.md"), "{id}");
        assert_eq!(asked, ["agents", "brainsty"].contains(&&*id), "{id}");

        for (name, bytes) in contents.iter().filter(|(name, _)| guide::is_guide(name)) {
            let text = guide::read(name, bytes).unwrap_or_else(|why| panic!("{id}/{name}: {why}"));

            assert!(text.chars().count() <= guide::LONGEST_GUIDE, "{id}/{name}");
            assert!(!text.trim().is_empty(), "{id}/{name}");
        }
    }
}

#[test]
fn no_official_asks_to_change_tisty_and_only_agents_asks_for_anything_critical() {
    for (id, contents) in each() {
        for one in &manifest_in(&contents).permissions {
            assert!(!one.rule.changes_tisty, "{id}: {}", one.rule.id);
            assert!(
                id == "agents" || one.rule.class < Class::Critical,
                "{id}: {}",
                one.rule.id
            );
        }
    }
}

#[test]
fn agents_leaves_the_files_outside_tisty_the_scripts_and_the_door_to_the_core() {
    let Some(wanted) = carried_as("agents") else {
        return;
    };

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
    let Some(wanted) = carried_as("agents") else {
        return;
    };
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

// On a Mac whose WebKit lets a frame hint at a connection these are the only ones that open.
#[test]
fn no_official_asks_for_the_network_nor_hints_at_a_connection() {
    for (id, contents) in each() {
        let asks = manifest_in(&contents)
            .permissions
            .iter()
            .any(|one| one.rule.id.starts_with("network."));
        assert!(!asks, "{id}");
        let mut hints = Vec::new();
        for (name, bytes) in contents {
            let said = String::from_utf8_lossy(&bytes).to_ascii_lowercase();
            for hint in ["preconnect", "prefetch"] {
                let times = said.matches(hint).count();
                if times > 0 {
                    hints.push((name.clone(), hint, times));
                }
            }
        }
        // React DOM ships both helpers in its bundle; a third mention would be somebody calling one.
        hints.retain(|(at, _, times)| !(id == "diagrams" && at == "window.js" && *times == 2));
        assert_eq!(hints, Vec::new(), "{id}");
    }
}

#[test]
fn agents_reads_docs_over_the_agents_root_writes_none_itself_and_names_no_linux() {
    let Some(wanted) = carried_as("agents") else {
        return;
    };
    let asked = |id| wanted.permissions.iter().find(|one| one.rule.id == id);
    let reads = asked("docs.read").unwrap();
    assert_eq!(reads.reach, manifest::Reach::Root(manifest::Root::Agents));
    assert!(asked("docs.write").is_none());
    assert!(!wanted.platforms.contains(&Platform::Linux));
}

#[test]
fn an_official_holds_no_seal_and_every_page_it_contributes_within_the_archive_limits() {
    for (id, all) in each() {
        assert!(!all.contains_key("review.json") && !all.contains_key("listing.json"));
        assert!(weighed(&all, LIMITS).is_ok(), "{id}");
        assert!(Package::from_contents(all.clone()).is_ok(), "{id}");
        let adds = manifest_in(&all).contributes;
        let of_blocks = adds
            .blocks
            .iter()
            .flat_map(|one| [Some(&one.entry), one.window.as_ref(), one.picture.as_ref()]);
        for page in adds
            .views
            .iter()
            .map(|one| &one.entry)
            .chain(of_blocks.flatten())
        {
            assert!(all.contains_key(page), "{id}: {page}");
        }
    }
}

#[test]
fn each_official_names_itself_and_titles_all_it_adds_in_every_language_tisty_speaks() {
    for (id, contents) in carried() {
        let manifest = manifest_in(&contents);
        let admission = admitted(contents, Provenance::ReviewedToChangeTisty).unwrap();
        let adds = &manifest.contributes;
        for tongue in guide::TONGUES {
            let said = admission
                .locales()
                .get(*tongue)
                .unwrap_or_else(|| panic!("{id} has no locales/{tongue}.json"));
            assert!(said.name.is_some(), "{id}/{tongue}: name");
            assert!(said.description.is_some(), "{id}/{tongue}: description");
            for one in &adds.views {
                assert!(
                    said.views.contains_key(&one.id),
                    "{id}/{tongue}: {}",
                    one.id
                );
            }
            for one in &adds.commands {
                assert!(
                    said.commands.contains_key(&one.id),
                    "{id}/{tongue}: {}",
                    one.id
                );
            }
            for one in &adds.bars {
                assert!(said.bars.contains_key(&one.id), "{id}/{tongue}: {}", one.id);
            }
            for one in &adds.blocks {
                assert!(said.blocks.contains_key(&one.language), "{id}/{tongue}");
            }
        }
        let en = &admission.locales()[crate::locale::FALLBACK];
        assert_eq!(en.name.as_deref(), Some(&*manifest.name), "{id}");
        assert_eq!(
            en.description.as_deref(),
            Some(&*manifest.description),
            "{id}"
        );
        for one in &adds.views {
            assert_eq!(en.views.get(&one.id), Some(&one.title), "{id}");
        }
        for one in &adds.blocks {
            assert_eq!(en.blocks.get(&one.language), Some(&one.title), "{id}");
        }
    }
}

#[test]
fn each_official_is_under_mit_with_the_reciprocity_terms_and_carries_them() {
    for (id, contents) in carried() {
        let license = manifest_in(&contents).license;
        assert_eq!(license, "MIT AND LicenseRef-ART-1.0", "{id}");
        for one in ["ART.md", "LICENSE", "README.md"] {
            assert!(contents.contains_key(one), "{id}: {one}");
        }
    }
}

#[test]
fn each_official_says_how_it_is_found_in_every_language() {
    for (id, contents) in carried() {
        let manifest = manifest_in(&contents);
        assert!(!manifest.categories.is_empty(), "{id}");
        assert!(
            !manifest.keywords.is_empty() && manifest.about.is_some(),
            "{id}"
        );
        let admission = admitted(contents, Provenance::ReviewedToChangeTisty).unwrap();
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
fn an_official_that_bundles_libraries_requires_the_permission_and_only_brainsty_changes_one() {
    for (id, contents) in carried() {
        let manifest = manifest_in(&contents);
        let asked = manifest
            .permissions
            .iter()
            .any(|one| one.rule.id == crate::libraries::PERMISSION && one.required);
        assert_eq!(asked, !manifest.bundles.is_empty(), "{id}");
        // Its build sews the globe into sigma's own shaders, so no copy of Tisty's could stand in for it.
        for one in manifest.bundles.iter().filter(|one| one.modified) {
            assert_eq!((&*id, &*one.name), ("brainsty", "sigma"));
        }
    }
}

#[test]
fn diagrams_claims_the_mermaid_fence_which_only_a_review_may_take() {
    let (_, sample) = samples()
        .into_iter()
        .find(|(id, _)| id == "diagrams")
        .unwrap();

    assert!(fences::claims(&manifest_in(&sample).contributes));
    assert!(carried_as("diagrams").is_none_or(|one| fences::claims(&one.contributes)));
    assert!(fences::may_claim(Provenance::Reviewed));
    assert!(fences::may_claim(Provenance::ReviewedToChangeTisty));
    assert!(!fences::may_claim(Provenance::Listed));
    assert!(!fences::may_claim(Provenance::Loose));
}

#[test]
fn diagrams_borrows_mermaid_from_tisty_instead_of_bundling_it() {
    let Some(manifest) = carried_as("diagrams") else {
        return;
    };

    assert_eq!(manifest.uses, ["mermaid@12"]);
    assert!(manifest.bundles.iter().all(|one| one.name != "mermaid"));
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
    let Some(wanted) = carried_as("diary") else {
        return;
    };
    let narrowed = |permission: &str| {
        wanted
            .permissions
            .iter()
            .filter(|one| one.rule.id == permission)
            .map(|one| one.reach.clone())
            .collect::<Vec<_>>()
    };
    let diary = manifest::Reach::Type("diary".to_owned());

    assert_eq!(narrowed("docs.private"), [diary]);
    assert!(narrowed("docs.read").is_empty());
    assert_eq!(narrowed("docs.write"), [manifest::Reach::Diary]);
}

#[test]
fn ideas_only_writes_in_the_diary_and_never_reads_it() {
    let Some(manifest::Manifest {
        permissions: asked, ..
    }) = carried_as("ideas")
    else {
        return;
    };

    assert!(asked.iter().all(|one| one.rule.id != "docs.private"));
    assert!(
        asked
            .iter()
            .any(|one| one.rule.id == "docs.write" && one.reach == manifest::Reach::Diary)
    );
}
