use super::*;
use crate::cache::fingerprint;
use crate::event::{DeviceId, DocAdd, TaskAdd};
use crate::{Op, Store};
use ulid::Ulid;

fn task_op() -> Op {
    Op::TaskAdd {
        id: Ulid::generate(),
        d: TaskAdd::new("write the report", "a0"),
    }
}

fn task_named(id: Ulid) -> Op {
    Op::TaskAdd {
        id,
        d: TaskAdd::new("write the report", "a0"),
    }
}

fn tasks_written(ids: &[Ulid]) -> Written {
    Written {
        layers: layers(&[Layer::Tasks]),
        tasks: ids.iter().copied().collect(),
        ..Written::default()
    }
}

fn doc_written(id: Ulid) -> Written {
    Written {
        layers: layers(&[Layer::Docs]),
        docs: [id].into(),
        ..Written::default()
    }
}

fn unread() -> Written {
    Written {
        layers: layers(&[Layer::Tasks, Layer::Docs]),
        unnamed: true,
        unread: true,
        ..Written::default()
    }
}

fn doc_op() -> Op {
    doc_named(Ulid::generate())
}

fn doc_named(id: Ulid) -> Op {
    Op::DocAdd {
        id,
        d: DocAdd {
            file: "notes.md".into(),
            order: "a0".into(),
            ..Default::default()
        },
    }
}

fn folder_op() -> Op {
    Op::FolderDelete {
        id: Ulid::generate(),
    }
}

fn device_op() -> Op {
    Op::DeviceNamed {
        d: DeviceId("dev_a".into()),
        name: "laptop".into(),
        os: None,
    }
}

fn sharing_op() -> Op {
    Op::DeviceRemove {
        d: DeviceId("dev_b".into()),
    }
}

struct Fixture {
    _tmp: tempfile::TempDir,
    root: std::path::PathBuf,
    store: Store,
}

fn fixture() -> Fixture {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().join("store");
    let store = Store::open(&root, DeviceId("dev_a".into())).unwrap();
    Fixture {
        _tmp: tmp,
        root,
        store,
    }
}

fn layers(of: &[Layer]) -> BTreeSet<Layer> {
    of.iter().copied().collect()
}

#[test]
fn an_unchanged_print_wrote_nothing() {
    assert_eq!(
        written_between("a.tisty:3", "a.tisty:3"),
        Written::default()
    );
}

#[test]
fn an_unchanged_real_store_wrote_nothing() {
    let mut fx = fixture();
    fx.store.append(task_op()).unwrap();
    let print = fingerprint(&fx.root);
    assert_eq!(written_between(&print, &print), Written::default());
}

#[test]
fn a_task_op_between_two_prints_wrote_the_tasks_layer() {
    let mut fx = fixture();
    fx.store.append(device_op()).unwrap();
    let before = fingerprint(&fx.root);
    let id = Ulid::generate();
    fx.store.append(task_named(id)).unwrap();
    let now = fingerprint(&fx.root);
    assert_eq!(written_between(&before, &now), tasks_written(&[id]));
}

#[test]
fn a_doc_op_between_two_prints_names_its_document() {
    let mut fx = fixture();
    fx.store.append(device_op()).unwrap();
    let before = fingerprint(&fx.root);
    let id = Ulid::generate();
    fx.store.append(doc_named(id)).unwrap();
    let now = fingerprint(&fx.root);
    assert_eq!(written_between(&before, &now), doc_written(id));
}

#[test]
fn a_folder_op_between_two_prints_names_its_folder() {
    let mut fx = fixture();
    fx.store.append(device_op()).unwrap();
    let before = fingerprint(&fx.root);
    let id = Ulid::generate();
    fx.store.append(Op::FolderDelete { id }).unwrap();
    let now = fingerprint(&fx.root);
    let folder = Written {
        layers: layers(&[Layer::Docs]),
        folders: [id].into(),
        ..Written::default()
    };
    assert_eq!(written_between(&before, &now), folder);
}

#[test]
fn a_task_and_a_doc_between_two_prints_wrote_both_layers() {
    let mut fx = fixture();
    fx.store.append(device_op()).unwrap();
    let before = fingerprint(&fx.root);
    fx.store.append(task_op()).unwrap();
    fx.store.append(doc_op()).unwrap();
    let now = fingerprint(&fx.root);
    assert_eq!(
        written_between(&before, &now).layers,
        layers(&[Layer::Tasks, Layer::Docs])
    );
}

#[test]
fn device_and_sharing_ops_between_two_prints_wrote_no_layer() {
    let mut fx = fixture();
    fx.store.append(task_op()).unwrap();
    let before = fingerprint(&fx.root);
    fx.store.append(device_op()).unwrap();
    fx.store.append(sharing_op()).unwrap();
    let now = fingerprint(&fx.root);
    assert_ne!(before, now);
    assert_eq!(written_between(&before, &now), Written::default());
}

#[test]
fn only_bytes_past_the_old_length_are_read() {
    let mut fx = fixture();
    fx.store.append(task_op()).unwrap();
    let first = fingerprint(&fx.root);
    let id = Ulid::generate();
    fx.store.append(doc_named(id)).unwrap();
    let second = fingerprint(&fx.root);
    assert_eq!(written_between(&first, &second), doc_written(id));
}

#[test]
fn a_segment_missing_from_the_old_print_is_read_from_its_start() {
    let mut fx = fixture();
    fx.store.append(device_op()).unwrap();
    let before = fingerprint(&fx.root);
    let mut other = Store::open(&fx.root, DeviceId("dev_b".into())).unwrap();
    other.append(task_op()).unwrap();
    other.append(doc_op()).unwrap();
    let now = fingerprint(&fx.root);
    assert_eq!(
        written_between(&before, &now).layers,
        layers(&[Layer::Tasks, Layer::Docs])
    );
}

#[test]
fn an_empty_old_print_reads_every_segment_from_its_start() {
    let mut fx = fixture();
    let id = Ulid::generate();
    fx.store.append(task_named(id)).unwrap();
    let now = fingerprint(&fx.root);
    assert_eq!(written_between("", &now), tasks_written(&[id]));
}

#[test]
fn an_unreadable_segment_says_both_layers_and_names_no_task() {
    assert_eq!(written_between("", "missing-dir/none.tisty:40"), unread());
}

#[test]
fn a_line_arriving_in_another_devices_segment_names_its_task() {
    let mut fx = fixture();
    let mine = Ulid::generate();
    fx.store.append(task_named(mine)).unwrap();
    let mut other = Store::open(&fx.root, DeviceId("dev_b".into())).unwrap();
    other.append(device_op()).unwrap();
    let before = fingerprint(&fx.root);
    let theirs = Ulid::generate();
    other.append(task_named(theirs)).unwrap();
    let now = fingerprint(&fx.root);
    assert_eq!(written_between(&before, &now), tasks_written(&[theirs]));
}

#[test]
fn a_list_operation_leaves_the_change_unnamed() {
    let mut fx = fixture();
    let before = fingerprint(&fx.root);
    fx.store
        .append(Op::ListDelete {
            id: Ulid::generate(),
        })
        .unwrap();
    let now = fingerprint(&fx.root);
    let written = written_between(&before, &now);
    assert_eq!(written.layers, layers(&[Layer::Tasks]));
    assert!(written.tasks.is_empty());
    assert!(written.unnamed);
}

#[test]
fn a_segment_grown_by_half_a_line_says_everything_until_past_that_line() {
    let mut fx = fixture();
    fx.store.append(task_op()).unwrap();
    let before = fingerprint(&fx.root);
    fx.store.append(task_op()).unwrap();
    let whole = fingerprint(&fx.root);
    let (segment, full) = lengths(&whole).pop().unwrap();
    let (_, had) = lengths(&before).pop().unwrap();
    let bytes = std::fs::read(&segment).unwrap();
    let cut = had + (full - had) / 2;
    std::fs::write(&segment, &bytes[..cut as usize]).unwrap();
    let half = fingerprint(&fx.root);
    assert_eq!(written_between(&before, &half), unread());

    std::fs::write(&segment, &bytes).unwrap();
    let landed = fingerprint(&fx.root);
    assert_eq!(written_between(&half, &landed), unread());
}

#[test]
fn a_task_operation_belongs_to_the_tasks_layer() {
    assert_eq!(task_op().layer(), Some(Layer::Tasks));
    let done = Op::TaskDelete {
        id: Ulid::generate(),
    };
    assert_eq!(done.layer(), Some(Layer::Tasks));
    let step = Op::ListDelete {
        id: Ulid::generate(),
    };
    assert_eq!(step.layer(), Some(Layer::Tasks));
}

#[test]
fn a_doc_or_folder_operation_belongs_to_the_docs_layer() {
    assert_eq!(doc_op().layer(), Some(Layer::Docs));
    assert_eq!(folder_op().layer(), Some(Layer::Docs));
    let trash = Op::DocDelete {
        id: Ulid::generate(),
    };
    assert_eq!(trash.layer(), Some(Layer::Docs));
}

#[test]
fn a_device_or_sharing_operation_belongs_to_no_layer() {
    assert_eq!(device_op().layer(), None);
    assert_eq!(sharing_op().layer(), None);
}

#[test]
fn the_layers_are_named_for_the_plugin_kinds() {
    assert_eq!(Layer::Tasks.name(), "tasks");
    assert_eq!(Layer::Docs.name(), "docs");
}

// What a plugin hears is only the layer's name: a write to the diary or Ideas tells it "docs" and
// nothing of which document, and the person's word on the diary tells it nothing at all.
#[test]
fn the_diary_and_ideas_are_heard_only_as_the_docs_layer_and_their_door_not_at_all() {
    let said = |body: &str| Op::DocSaid {
        id: Ulid::generate(),
        d: crate::event::Said::of(body),
    };
    assert_eq!(
        said("---\ndiary: on\n---\n\n# Diario 2026\n").layer(),
        Some(Layer::Docs)
    );
    assert_eq!(
        said("---\nbrainstorm: on\n---\n\n# Ideas\n").layer(),
        Some(Layer::Docs)
    );
    for open in [true, false] {
        assert_eq!(Op::DiaryAgents { open }.layer(), None);
    }
    assert_eq!(Layer::Docs.name(), "docs");
}

#[test]
fn every_operation_on_documents_names_the_document_or_the_folder_it_is_about() {
    let id = Ulid::generate();
    for op in [
        Op::DocDelete { id },
        Op::DocTrash { id, with: None },
        Op::DocLock { id },
        Op::DocUncompacted { id },
    ] {
        let mut written = Written::default();
        written.took(&Event::new(
            DeviceId("dev_a".into()),
            jiff::Timestamp::UNIX_EPOCH,
            op,
        ));
        assert_eq!(written, doc_written(id));
    }
}

#[test]
fn the_limit_counts_every_segment_together() {
    let mut fx = fixture();
    fx.store.append(task_op()).unwrap();
    let mut other = Store::open(&fx.root, DeviceId("dev_b".into())).unwrap();
    other.append(task_op()).unwrap();
    let grown = |most: u64| {
        lengths(&fingerprint(&fx.root))
            .into_iter()
            .map(|(at, _)| format!("{}:{most}", at.display()))
            .collect::<Vec<_>>()
            .join("|")
    };
    let half = MOST_READ / 2;
    assert!(!written_between("", &grown(half)).unnamed);
    assert!(written_between("", &grown(half + 1)).unnamed);
}
