use serde_json::json;
use tisty_core::agents::Kind;
use tisty_core::model::Folder;
use tisty_plugin::manifest::Reach;
use tisty_plugin::package::Package;
use tisty_plugin::record::{Grant, PACKAGES};
use tisty_plugin::trust::Provenance;

use super::*;
use crate::answers::agents_sync::tests::{Room, doc_here, room};
use crate::plugin_agents::tests::hide_from_plugins;

fn grant(id: &str, reach: Reach) -> Grant {
    Grant {
        id: id.to_owned(),
        required: false,
        reach,
        within: None,
    }
}

fn installed(cache: &Path, id: &str, reach: Option<Reach>) -> Installed {
    let asked = json!([{ "id": PERMISSION, "why": "It shows them.", "required": true }]);
    let manifest = json!({
        "id": id, "name": "Helpers", "version": "1.0.0", "api": "1.0.0", "description": "Rows.",
        "author": { "name": "Ana", "url": "https://example.com" },
        "repository": "https://example.com/helpers", "license": "MIT", "tisty": ">=1.0.0",
        "platforms": ["windows", "macos", "linux"], "permissions": asked,
        "contributes": { "trees": [{
            "id": "agents", "root": "agents",
            "sections": [{ "id": "rules", "title": "Rules" }],
            "states": [{ "id": "synced", "title": "Up to date", "tone": "ok" }],
        }] },
    });
    let files = BTreeMap::from([
        (
            "manifest.json".to_owned(),
            manifest.to_string().into_bytes(),
        ),
        ("index.html".to_owned(), b"<p>main</p>".to_vec()),
    ]);
    let folder = cache.join(PACKAGES).join(id);
    std::fs::create_dir_all(&folder).unwrap();
    for (name, bytes) in &files {
        std::fs::write(folder.join(name), bytes).unwrap();
    }
    let granted: Vec<Grant> = [
        Some(grant(PERMISSION, Reach::Everything)),
        reach.map(|reach| grant("docs.read", reach)),
    ]
    .into_iter()
    .flatten()
    .collect();
    Installed {
        id: id.to_owned(),
        name: "Helpers".to_owned(),
        version: "1.0.0".to_owned(),
        api: "1.0.0".to_owned(),
        print: Package::from_contents(files).unwrap().print(),
        provenance: Provenance::Loose,
        declared: granted.clone(),
        granted,
        guides: BTreeMap::new(),
        linked: Vec::new(),
        stated: tisty_plugin::runs::Stated::default(),
        sealed_by: None,
    }
}

struct Stage {
    room: Room,
    rule: String,
    skill: String,
    trees: Trees,
    approved: Approved,
    record: Installed,
    at: Instant,
    said: std::cell::Cell<u32>,
}

fn stage() -> Stage {
    reaching(Some(Reach::Root(Root::Agents)))
}

fn reaching(reach: Option<Reach>) -> Stage {
    let mut room = room();
    room.bring(&[]);
    let rule = doc_here(&mut room, "claude", Kind::Rule, "rules/a.md", "# Hours\n");
    let skill = doc_here(&mut room, "global", Kind::Skill, "x/SKILL.md", "Body.\n");
    let record = installed(&room.session.paths.plugins(), "helpers", reach);
    let approved = Approved::default();
    assert!(approved.open(record.clone()));
    Stage {
        room,
        rule,
        skill,
        trees: Trees::default(),
        approved,
        record,
        at: Instant::now(),
        said: std::cell::Cell::new(0),
    }
}

impl Stage {
    fn private(&self) -> std::path::PathBuf {
        self.room.session.paths.private()
    }

    fn show_at(&self, record: &Installed, rows: &Value, at: Instant) -> Result<bool, Fault> {
        let paths = &self.room.session.paths;
        let here = Here {
            cache: &paths.plugins(),
            private: &paths.private(),
            state: &self.room.session.state,
        };
        let args = json!({ "tree": "agents", "rows": rows });
        show(&self.trees, &here, record, &args, at, &|| false)
    }

    fn show(&self, rows: &Value) -> Result<bool, Fault> {
        self.said.set(self.said.get() + 1);
        self.show_at(&self.record, rows, self.at + A_SECOND * self.said.get())
    }

    fn now(&self) -> Vec<Standing> {
        standing(
            &self.private(),
            &self.approved,
            &self.record.id,
            &self.room.session.state,
        )
    }

    fn rows(&self) -> Value {
        serde_json::to_value(&self.now()[0].rows).unwrap()
    }

    fn write(&mut self, file: &str) {
        let state = Arc::make_mut(&mut self.room.session.state);
        let kept = state
            .docs
            .values_mut()
            .find(|kept| kept.file == file)
            .unwrap();
        kept.print = Some("another".to_owned());
    }

    fn root(&self) -> String {
        let kept = doc_named(&self.room.session.state, &self.rule).unwrap();
        kept.folder.unwrap().to_string()
    }

    /// One folder in the root of the agents and another beside it.
    fn folders(&mut self) -> [String; 2] {
        let root = self.root().parse().unwrap();
        let state = Arc::make_mut(&mut self.room.session.state);
        [Some(root), None].map(|parent| {
            let id = ulid::Ulid::generate();
            let mut one = Folder::new(id, "Notes", "a1");
            one.parent = parent;
            state.folders.insert(id, one);
            id.to_string()
        })
    }
}

#[test]
fn what_a_plugin_shows_is_kept_and_told_as_it_said_it() {
    let stage = stage();
    let rows = json!([{ "kind": "section", "id": "rules", "rows": [{ "kind": "doc", "id": stage.rule, "state": "synced" }] }]);
    assert_eq!(stage.show(&rows), Ok(true));
    let now = stage.now();
    assert_eq!(
        (now[0].plugin.as_str(), now[0].tree.as_str()),
        ("helpers", "agents")
    );
    assert_eq!(stage.rows(), rows);
    assert!(now[0].unsure.is_empty());
}

#[test]
fn the_same_tree_again_writes_nothing_and_another_takes_its_place() {
    let stage = stage();
    let rows = json!([{ "kind": "doc", "id": stage.rule }]);
    assert_eq!(stage.show(&rows), Ok(true));
    assert_eq!(stage.show(&rows), Ok(false));
    assert_eq!(stage.show(&json!([])), Ok(true));
    assert_eq!(stage.rows(), json!([]));
}

#[test]
fn a_row_the_plugin_may_not_read_is_left_out_and_it_is_not_told() {
    let mut stage = stage();
    hide_from_plugins(&mut stage.room, &stage.rule.clone());
    let rows = json!([{ "kind": "doc", "id": stage.rule }, { "kind": "doc", "id": "nothing-of-the-sort" }, { "kind": "doc", "id": stage.skill }]);
    assert_eq!(stage.show(&rows), Ok(true));
    assert_eq!(stage.rows(), json!([{ "kind": "doc", "id": stage.skill }]));
    let kept = std::fs::read_to_string(stage.private().join(FILE)).unwrap();
    assert!(!kept.contains(&stage.rule), "{kept}");
}

#[test]
fn without_the_right_to_read_documents_every_document_and_folder_is_left_out() {
    let mut stage = reaching(None);
    let [folder, _] = stage.folders();
    let rows = json!([{ "kind": "doc", "id": stage.rule }, { "kind": "folder", "id": folder, "rows": [] }, { "kind": "section", "id": "rules", "rows": [] }]);
    stage.show(&rows).unwrap();
    assert_eq!(
        stage.rows(),
        json!([{ "kind": "section", "id": "rules", "rows": [] }])
    );
}

#[test]
fn what_stops_being_readable_leaves_what_was_kept() {
    let mut stage = stage();
    stage
        .show(&json!([{ "kind": "doc", "id": stage.rule }, { "kind": "doc", "id": stage.skill }]))
        .unwrap();
    hide_from_plugins(&mut stage.room, &stage.rule.clone());
    assert_eq!(stage.rows(), json!([{ "kind": "doc", "id": stage.skill }]));
}

#[test]
fn the_folder_itself_and_one_outside_it_are_no_rows_of_it() {
    let mut stage = reaching(Some(Reach::Everything));
    let [folder, outside] = stage.folders();
    let rows = json!([
        { "kind": "folder", "id": stage.root(), "rows": [] },
        { "kind": "folder", "id": folder, "rows": [] },
        { "kind": "folder", "id": outside, "rows": [] },
        { "kind": "folder", "id": "not an id", "rows": [] },
    ]);
    stage.show(&rows).unwrap();
    assert_eq!(
        stage.rows(),
        json!([{ "kind": "folder", "id": folder, "rows": [] }])
    );
}

#[test]
fn a_document_that_changed_is_unsure_until_the_plugin_speaks_again() {
    let mut stage = stage();
    let rows = json!([{ "kind": "doc", "id": stage.rule, "state": "synced" }, { "kind": "doc", "id": stage.skill }]);
    stage.show(&rows).unwrap();
    let (rule, skill) = (stage.rule.clone(), stage.skill.clone());
    stage.write(&rule);
    stage.write(&skill);
    assert_eq!(stage.now()[0].unsure, [rule]);
    assert_eq!(
        stage.show(&rows),
        Ok(true),
        "the same rows over newer words are news"
    );
    assert!(stage.now()[0].unsure.is_empty());
}

#[test]
fn a_fifth_tree_in_a_second_waits() {
    let stage = stage();
    for _ in 0..MOST_IN_A_SECOND {
        stage.show_at(&stage.record, &json!([]), stage.at).unwrap();
    }
    let again = |at| stage.show_at(&stage.record, &json!([]), at);
    assert_eq!(again(stage.at), Err(Refused::Busy.into()));
    again(stage.at + A_SECOND).unwrap();
}

#[test]
fn a_tree_the_manifest_does_not_declare_is_missing() {
    let stage = stage();
    let paths = &stage.room.session.paths;
    let here = Here {
        cache: &paths.plugins(),
        private: &paths.private(),
        state: &stage.room.session.state,
    };
    let args = json!({ "tree": "other", "rows": [] });
    assert_eq!(
        show(&stage.trees, &here, &stage.record, &args, stage.at, &|| {
            false
        }),
        Err(Refused::Missing.into())
    );
}

#[test]
fn a_call_let_go_meanwhile_keeps_nothing() {
    let stage = stage();
    let paths = &stage.room.session.paths;
    let here = Here {
        cache: &paths.plugins(),
        private: &paths.private(),
        state: &stage.room.session.state,
    };
    let args = json!({ "tree": "agents", "rows": [] });
    assert_eq!(
        show(&stage.trees, &here, &stage.record, &args, stage.at, &|| {
            true
        }),
        Err(Refused::Cancelled.into())
    );
    assert!(stage.now().is_empty());
}

#[test]
fn a_plugin_not_open_yet_shows_nothing_and_loses_nothing() {
    let stage = stage();
    stage
        .show(&json!([{ "kind": "doc", "id": stage.rule }]))
        .unwrap();
    let waiting = Approved::default();
    let state = &stage.room.session.state;
    assert!(standing(&stage.private(), &waiting, "helpers", state).is_empty());
    assert_eq!(stage.now().len(), 1);
}

#[test]
fn turned_off_removed_or_updated_a_plugin_takes_its_rows_with_it() {
    let stage = stage();
    let rows = json!([{ "kind": "doc", "id": stage.rule }]);
    let kept = || Shelf::read(&stage.private()).0.len();

    stage.show(&rows).unwrap();
    forget_all_but(&stage.private(), [&stage.record].into_iter());
    assert_eq!(kept(), 1);
    forget_all_but(&stage.private(), std::iter::empty());
    assert_eq!(kept(), 0);

    stage.show(&rows).unwrap();
    let updated = Installed {
        print: "newer".to_owned(),
        ..stage.record.clone()
    };
    forget_all_but(&stage.private(), [&updated].into_iter());
    assert_eq!(kept(), 0);

    stage.show(&rows).unwrap();
    let without = Installed {
        granted: Vec::new(),
        ..stage.record.clone()
    };
    forget_all_but(&stage.private(), [&without].into_iter());
    assert_eq!(kept(), 0);

    stage.show(&rows).unwrap();
    forget(&stage.private(), "another");
    assert_eq!(kept(), 1);
    forget(&stage.private(), "helpers");
    assert_eq!(kept(), 0);
}

#[test]
fn only_the_rows_of_the_keeper_are_given_be_it_tistys_own_or_another() {
    let stage = stage();
    let cache = stage.room.session.paths.plugins();
    let own = Installed {
        provenance: Provenance::ReviewedToChangeTisty,
        ..installed(&cache, "agents", Some(Reach::Root(Root::Agents)))
    };
    assert!(own.is_official());
    assert!(stage.approved.open(own.clone()));
    stage.show(&json!([])).unwrap();
    stage.show_at(&own, &json!([]), stage.at).unwrap();

    for keeper in ["helpers", "agents"] {
        let now = standing(
            &stage.private(),
            &stage.approved,
            keeper,
            &stage.room.session.state,
        );
        let plugins: Vec<&str> = now.iter().map(|one| one.plugin.as_str()).collect();
        assert_eq!(plugins, [keeper]);
    }
}

#[test]
fn a_keeper_that_has_shown_nothing_gives_no_rows_though_another_has() {
    let stage = stage();
    let cache = stage.room.session.paths.plugins();
    let quiet = installed(&cache, "quiet", Some(Reach::Root(Root::Agents)));
    assert!(stage.approved.open(quiet));
    stage.show(&json!([])).unwrap();

    let state = &stage.room.session.state;

    assert!(standing(&stage.private(), &stage.approved, "quiet", state).is_empty());
}
