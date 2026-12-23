//! Random runs of document work against the real store and the files beside it, set against a
//! plain model: make, edit in place, annotate, and arrange in folders. An act the model calls
//! invalid is sent all the same, and must change nothing.
//!
//! A document filed under a folder that is not there is read as unfiled, so that is how it is
//! compared; the store does not refuse the move.

use crate::rig;

use std::collections::BTreeMap;

use proptest::prelude::*;
use rig::Rig;
use tisty_core::docs::{self, Change};
use tisty_core::event::{DocAdd, Filed, Flag, FolderAdd, Said};
use tisty_core::history::Writer;
use tisty_core::model::DEEPEST;
use tisty_core::{Op, State};
use ulid::Ulid;

const SLOTS: usize = 6;
const FOLDER_SLOTS: usize = 9;

fn folder_id(n: usize) -> Ulid {
    Ulid::from_parts(4_000 + n as u64, 3)
}

fn doc_id(n: usize) -> Ulid {
    Ulid::from_parts(5_000 + n as u64, 3)
}

fn ghost() -> Ulid {
    Ulid::from_parts(9_999, 3)
}

#[derive(Debug, Clone)]
enum Act {
    Write,
    Edit { d: usize, stale: bool },
    Flag { d: usize, note: String },
    Unflag { d: usize },
    Folder,
    Nest { f: usize, under: Option<usize> },
    File { d: usize, into: Option<usize> },
    Remove { f: usize },
}

fn slot() -> impl Strategy<Value = usize> {
    0..SLOTS
}

fn folder_slot() -> impl Strategy<Value = usize> {
    0..FOLDER_SLOTS
}

fn act() -> impl Strategy<Value = Act> {
    prop_oneof![
        4 => Just(Act::Write),
        4 => (slot(), any::<bool>()).prop_map(|(d, stale)| Act::Edit { d, stale }),
        2 => (slot(), "[a-z]{1,8}( [a-z]{1,8}){0,2}").prop_map(|(d, note)| Act::Flag { d, note }),
        1 => slot().prop_map(|d| Act::Unflag { d }),
        4 => Just(Act::Folder),
        5 => (folder_slot(), proptest::option::of(folder_slot())).prop_map(|(f, under)| Act::Nest { f, under }),
        4 => (slot(), proptest::option::of(folder_slot())).prop_map(|(d, into)| Act::File { d, into }),
        1 => folder_slot().prop_map(|f| Act::Remove { f }),
    ]
}

#[derive(Debug, Clone, PartialEq)]
struct Paper {
    title: String,
    text: String,
    folder: Option<Ulid>,
    note: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Default)]
struct Seen {
    papers: BTreeMap<String, Paper>,
    folders: BTreeMap<Ulid, Option<Ulid>>,
}

fn read(state: &State, root: &std::path::Path) -> Seen {
    let mut seen = Seen::default();
    for kept in state.docs.values() {
        let body = docs::read(root, &kept.file).unwrap();
        let text = body.lines().nth(2).unwrap_or_default().to_string();
        let paper = Paper {
            title: kept.title.clone().unwrap_or_default(),
            text,
            folder: kept.folder.filter(|at| state.folders.contains_key(at)),
            note: kept.flagged.as_ref().map(|one| one.body.clone()),
        };
        seen.papers.insert(kept.file.clone(), paper);
    }
    for folder in state.folders.values() {
        seen.folders.insert(folder.id, folder.parent);
    }
    seen
}

fn body_of(paper: &Paper) -> String {
    format!("# {}\n\n{}\n", paper.title, paper.text)
}

#[derive(Default)]
struct Model {
    seen: Seen,
    files: Vec<String>,
    folders_made: usize,
    counter: u64,
}

impl Model {
    fn file(&self, d: usize) -> (String, bool) {
        match self.files.get(d) {
            Some(file) => (file.clone(), true),
            None => ("ghost-000001".to_string(), false),
        }
    }

    fn folder(&self, f: usize) -> (Ulid, bool) {
        let id = if f < self.folders_made {
            folder_id(f)
        } else {
            ghost()
        };
        (id, self.seen.folders.contains_key(&id))
    }

    fn depth(&self, at: Option<Ulid>) -> usize {
        let mut walk = at;
        let mut deep = 0;
        while let Some(one) = walk {
            deep += 1;
            walk = self.seen.folders.get(&one).copied().flatten();
        }
        deep
    }

    fn tallest(&self, at: Ulid) -> usize {
        1 + self
            .seen
            .folders
            .iter()
            .filter(|(_, parent)| **parent == Some(at))
            .map(|(child, _)| self.tallest(*child))
            .max()
            .unwrap_or(0)
    }

    fn may_nest(&self, folder: Ulid, under: Option<Ulid>) -> bool {
        let Some(up) = under else { return true };
        let mut walk = Some(up);
        while let Some(one) = walk {
            if one == folder {
                return false;
            }
            walk = self.seen.folders.get(&one).copied().flatten();
        }
        self.seen.folders.contains_key(&up) && self.depth(under) + self.tallest(folder) <= DEEPEST
    }
}

struct Run {
    rig: Rig,
    model: Model,
}

impl Run {
    fn write(&mut self) -> bool {
        let n = self.model.counter;
        self.model.counter += 1;
        let paper = Paper {
            title: format!("doc {n}"),
            text: format!("n{n} first words"),
            folder: None,
            note: None,
        };
        let body = body_of(&paper);
        let made = docs::create(&self.rig.paths.docs(), &self.rig.device, &body).unwrap();
        let id = doc_id(self.model.files.len());
        let add = DocAdd {
            file: made.id.clone(),
            order: format!("{n:06}"),
            said: Some(Said::of(&body)),
            ..DocAdd::default()
        };
        self.rig.write(vec![Op::DocAdd { id, d: add }]);
        self.model.files.push(made.id.clone());
        self.model.seen.papers.insert(made.id, paper);
        true
    }

    fn edit(&mut self, d: usize, stale: bool) -> bool {
        let (file, exists) = self.model.file(d);
        let n = self.model.counter;
        self.model.counter += 1;
        let (old, new) = (
            self.model.seen.papers.get(&file).map(|p| p.text.clone()),
            format!("n{n} reworded"),
        );
        let old = match (&old, stale) {
            (Some(text), false) => text.clone(),
            _ => "nowhere to be seen".to_string(),
        };
        let data = self.rig.paths.data().to_path_buf();
        let by = Writer::now(&data, None);
        let said = docs::edit(&self.rig.paths.docs(), &by, &file, &old, &new);
        let Ok(Change::Made { whole, .. }) = said else {
            return false;
        };
        let paper = self.model.seen.papers.get_mut(&file).unwrap();
        paper.text = new;
        let id = doc_id(d);
        self.rig.write(vec![Op::DocSaid {
            id,
            d: Said::of(&whole),
        }]);
        exists && !stale
    }

    fn flag(&mut self, d: usize, note: Option<&str>) -> bool {
        let (file, exists) = self.model.file(d);
        let id = if exists { doc_id(d) } else { ghost() };
        let op = match note {
            Some(note) => Op::DocFlag {
                id,
                d: Flag::new(note),
            },
            None => Op::DocUnflag { id },
        };
        self.rig.write(vec![op]);
        if exists {
            self.model.seen.papers.get_mut(&file).unwrap().note = note.map(str::to_string);
        }
        exists
    }

    fn folder(&mut self) -> bool {
        let n = self.model.folders_made;
        self.model.folders_made += 1;
        let add = FolderAdd {
            name: format!("folder {n}"),
            order: format!("{n:06}"),
            parent: None,
            icon: None,
            color: None,
            computer: None,
        };
        self.rig.write(vec![Op::FolderAdd {
            id: folder_id(n),
            d: add,
        }]);
        self.model.seen.folders.insert(folder_id(n), None);
        true
    }

    fn nest(&mut self, f: usize, under: Option<usize>) -> bool {
        let (id, exists) = self.model.folder(f);
        let up = under.map(|u| self.model.folder(u).0);
        let valid = exists && self.model.may_nest(id, up);
        let d = Filed {
            folder: Some(up),
            ..Filed::default()
        };
        self.rig.write(vec![Op::FolderMove { id, d }]);
        if valid {
            self.model.seen.folders.insert(id, up);
        }
        valid
    }

    fn file(&mut self, d: usize, into: Option<usize>) -> bool {
        let (file, exists) = self.model.file(d);
        let target = into.map(|f| self.model.folder(f));
        let valid = exists;
        let id = if exists { doc_id(d) } else { ghost() };
        // A folder that is not there holds nothing: the document reads as unfiled, as it does
        // while the folder it names is still on its way from another machine.
        let into = target.filter(|(_, there)| *there).map(|(at, _)| at);
        let d = Filed {
            folder: Some(target.map(|(at, _)| at)),
            ..Filed::default()
        };
        self.rig.write(vec![Op::DocMove { id, d }]);
        if valid {
            self.model.seen.papers.get_mut(&file).unwrap().folder = into;
        }
        valid
    }

    fn remove(&mut self, f: usize) -> bool {
        let (id, exists) = self.model.folder(f);
        self.rig.write(vec![Op::FolderDelete { id }]);
        if exists {
            self.model.seen.folders.remove(&id);
            for parent in self
                .model
                .seen
                .folders
                .values_mut()
                .filter(|p| **p == Some(id))
            {
                *parent = None;
            }
            for paper in self
                .model
                .seen
                .papers
                .values_mut()
                .filter(|p| p.folder == Some(id))
            {
                paper.folder = None;
            }
        }
        exists
    }

    fn play(&mut self, act: &Act) -> bool {
        match act {
            Act::Write => self.write(),
            Act::Edit { d, stale } => self.edit(*d, *stale),
            Act::Flag { d, note } => self.flag(*d, Some(note)),
            Act::Unflag { d } => self.flag(*d, None),
            Act::Folder => self.folder(),
            Act::Nest { f, under } => self.nest(*f, *under),
            Act::File { d, into } => self.file(*d, *into),
            Act::Remove { f } => self.remove(*f),
        }
    }
}

/// Every folder has a parent that is there, none is its own ancestor, and none sits too deep.
fn well_arranged(seen: &Seen) -> Result<(), String> {
    for (id, parent) in &seen.folders {
        let mut walk = *parent;
        for level in 1.. {
            let Some(up) = walk else { break };
            if up == *id || level >= DEEPEST + seen.folders.len() {
                return Err(format!("{id} is its own ancestor"));
            }
            let Some(next) = seen.folders.get(&up) else {
                return Err(format!("{id} sits under {up}, which is not there"));
            };
            walk = *next;
        }
    }
    for (file, paper) in &seen.papers {
        if let Some(at) = paper.folder.filter(|at| !seen.folders.contains_key(at)) {
            return Err(format!("{file} sits in {at}, which is not there"));
        }
    }
    Ok(())
}

fn run(acts: &[Act]) -> Result<(), TestCaseError> {
    let mut run = Run {
        rig: Rig::new(),
        model: Model::default(),
    };
    for (at, act) in acts.iter().enumerate() {
        let root = run.rig.paths.docs();
        let before = read(&run.rig.live, &root);
        let valid = run.play(act);
        let now = read(&run.rig.live, &root);
        if !valid {
            prop_assert_eq!(
                &now,
                &before,
                "act {} {:?} was refused and still changed something",
                at,
                act
            );
        }
        prop_assert_eq!(&now, &run.model.seen, "after act {} {:?}", at, act);
    }
    let (mut rig, model) = (run.rig, run.model);
    let root = rig.paths.docs();
    let well = well_arranged(&read(&rig.live, &root));
    prop_assert!(well.is_ok(), "{:?}", well);
    let kept: std::collections::BTreeSet<String> = model.files.iter().cloned().collect();
    prop_assert_eq!(
        docs::names(&root),
        kept,
        "files in the documents folder are not the ones made"
    );
    prop_assert_eq!(
        read(&rig.on_disk(), &root),
        model.seen.clone(),
        "the disk says something else"
    );
    rig.stays_inside();
    prop_assert_eq!(
        read(&rig.reopened(), &root),
        model.seen,
        "it reads differently once opened again"
    );
    Ok(())
}

proptest! {
    #![proptest_config(rig::cases())]

    #[test]
    fn the_store_keeps_what_the_model_keeps(acts in proptest::collection::vec(act(), 20..=60)) {
        run(&acts)?;
    }
}

/// Random runs seldom stack folders past the limit, so one run does it on purpose.
#[test]
fn a_chain_of_folders_stops_at_the_limit() {
    let mut acts: Vec<Act> = (0..=DEEPEST).map(|_| Act::Folder).collect();
    acts.extend((1..=DEEPEST).map(|f| Act::Nest {
        f,
        under: Some(f - 1),
    }));
    acts.push(Act::Nest {
        f: 0,
        under: Some(DEEPEST),
    });
    run(&acts).unwrap();
}
