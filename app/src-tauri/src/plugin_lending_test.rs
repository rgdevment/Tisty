use tisty_core::Op;
use tisty_core::api::documents::policy::Policy;
use tisty_core::event::{DeviceId, DocAdd, Event, FolderAdd, Said, TaskAdd};
use tisty_plugin::bridge::Method;
use tisty_plugin::manifest::Reach;
use tisty_plugin::record::Grant;
use tisty_plugin::trust::Provenance;
use ulid::Ulid;

use super::*;

const BOARD: &str = "acme/board";

fn apply(state: &mut State, op: Op) {
    state.apply(&Event::new(
        DeviceId("dev_a".into()),
        jiff::Timestamp::from_millisecond(1).unwrap(),
        op,
    ));
}

fn doc(state: &mut State, made: impl FnOnce(&mut DocAdd)) -> Ulid {
    let id = Ulid::generate();
    let mut d = DocAdd {
        step_of: None,
        wrote: None,
        guest: false,
        sown: false,
        made: None,
        by: None,
        said: None,
        file: format!("dev_a-{id}"),
        order: "a0".into(),
        folder: None,
        page_of: None,
        task_of: None,
        edited: None,
    };
    made(&mut d);
    apply(state, Op::DocAdd { id, d });
    id
}

fn plain(state: &mut State) -> Ulid {
    doc(state, |_| ())
}

fn diary(state: &mut State) -> Ulid {
    doc(state, |d| {
        d.said = Some(Said {
            diary: true,
            ..Default::default()
        });
    })
}

fn ideas(state: &mut State) -> Ulid {
    let id = plain(state);
    state.docs.get_mut(&id).unwrap().brainstorm = true;
    id
}

fn marked(state: &mut State) -> Ulid {
    let id = plain(state);
    state.docs.get_mut(&id).unwrap().kinds = Some(vec![BOARD.to_owned()]);
    id
}

fn ruled(state: &mut State, kind: &str, plugins: Plugins) {
    let policy = Policy {
        plugins: Some(plugins),
        ..Policy::default()
    };
    state.policies.kinds.insert(kind.to_owned(), policy);
}

fn folder(state: &mut State) -> Ulid {
    let id = Ulid::generate();
    let d = FolderAdd {
        name: "F".into(),
        order: "a0".into(),
        parent: None,
        icon: None,
        color: None,
        computer: None,
    };
    apply(state, Op::FolderAdd { id, d });
    id
}

fn grant(id: &str, reach: Reach) -> Grant {
    Grant {
        id: id.to_owned(),
        required: false,
        reach,
        within: None,
    }
}

fn plugin(id: &str, provenance: Provenance, granted: Vec<Grant>) -> Installed {
    Installed {
        id: id.to_owned(),
        name: id.to_owned(),
        version: "1.0.0".into(),
        api: "1.0.0".into(),
        print: "abc".into(),
        provenance,
        sealed_by: None,
        declared: granted.clone(),
        granted,
        guides: BTreeMap::new(),
        linked: Vec::new(),
        stated: tisty_plugin::runs::Stated::default(),
    }
}

fn community(more: Vec<Grant>) -> Installed {
    let mut granted = vec![grant(DRAWS, Reach::Everything)];
    granted.extend(more);
    plugin("charts", Provenance::Reviewed, granted)
}

fn official() -> Installed {
    let granted = vec![grant(DRAWS, Reach::Everything)];
    plugin("diagrams", Provenance::ReviewedToChangeTisty, granted)
}

fn to(state: &State, record: &Installed, id: Ulid) -> bool {
    lends(state, record, &state.docs[&id])
}

#[test]
fn a_document_is_lent_unless_its_policy_hides_it_from_plugins() {
    for (plugins, lent) in [
        (Plugins::Visible, true),
        (Plugins::Own, true),
        (Plugins::Hidden, false),
    ] {
        let mut state = State::default();
        let (idea, board) = (ideas(&mut state), marked(&mut state));
        let other = plain(&mut state);
        state.docs.get_mut(&other).unwrap().kinds = Some(Vec::new());
        ruled(&mut state, policy::IDEAS, plugins);
        ruled(&mut state, BOARD, plugins);
        let page = doc(&mut state, |d| d.page_of = Some(board));
        state.docs.get_mut(&page).unwrap().kinds = Some(Vec::new());
        for id in [idea, board, page] {
            assert_eq!(to(&state, &community(vec![]), id), lent, "{plugins:?}");
            assert!(to(&state, &official(), id), "{plugins:?}");
        }
        assert!(to(&state, &community(vec![]), other), "{plugins:?}");
    }
}

#[test]
fn the_diary_is_lent_unless_the_person_hides_it_from_plugins() {
    let mut state = State::default();
    let book = diary(&mut state);
    assert!(to(&state, &community(vec![]), book));
    ruled(&mut state, policy::DIARY, Plugins::Hidden);
    assert!(!to(&state, &community(vec![]), book));
    assert!(to(&state, &official(), book));
}

#[test]
fn a_locked_or_archived_document_and_a_tasks_page_are_lent_as_any_other() {
    let mut state = State::default();
    let (locked, archived) = (plain(&mut state), plain(&mut state));
    apply(&mut state, Op::DocLock { id: locked });
    apply(&mut state, Op::DocArchive { id: archived });
    let task = Ulid::generate();
    let d = TaskAdd::new("Move", "a0");
    apply(&mut state, Op::TaskAdd { id: task, d });
    let page = doc(&mut state, |d| d.task_of = Some(task));
    for id in [locked, archived, page] {
        assert!(to(&state, &community(vec![]), id));
    }
}

#[test]
fn a_read_narrowed_to_a_folder_changes_nothing_of_where_it_draws() {
    let mut state = State::default();
    let (mine, other) = (folder(&mut state), folder(&mut state));
    let read = grant("docs.read", Reach::Folder(mine.to_string()));
    let record = community(vec![read]);
    for at in [Some(mine), Some(other), None] {
        let id = doc(&mut state, |d| d.folder = at);
        assert!(to(&state, &record, id));
    }
}

#[test]
fn one_that_only_calls_itself_official_is_judged_as_the_community_is() {
    let mut state = State::default();
    let idea = ideas(&mut state);
    ruled(&mut state, policy::IDEAS, Plugins::Hidden);
    for provenance in [Provenance::Loose, Provenance::Listed, Provenance::Reviewed] {
        let posing = Installed {
            provenance,
            ..official()
        };
        assert!(!everywhere(&posing));
        assert!(!to(&state, &posing, idea));
    }
}

#[test]
fn nobody_draws_without_the_permission_to_add_blocks() {
    let mut state = State::default();
    let page = plain(&mut state);
    let read = grant("docs.read", Reach::Everything);
    let reader = plugin("charts", Provenance::Reviewed, vec![read]);
    let off = plugin("diagrams", Provenance::ReviewedToChangeTisty, vec![]);
    assert!(!to(&state, &reader, page));
    assert!(!to(&state, &off, page));
}

#[test]
fn the_window_is_told_by_document_and_nothing_of_one_nobody_knows() {
    let mut state = State::default();
    let page = plain(&mut state);
    let idea = ideas(&mut state);
    ruled(&mut state, policy::IDEAS, Plugins::Hidden);
    let file = |id: Ulid| state.docs[&id].file.clone();
    let files = [file(page), file(idea), "unwritten:x".to_owned()];
    let told = lent(&state, &[community(vec![]), official()], &files);
    assert_eq!(told.len(), 2);
    assert_eq!(told[&files[0]], ["charts", "diagrams"]);
    assert_eq!(told[&files[1]], ["diagrams"]);
}

#[test]
fn a_page_shared_with_its_document_is_lent_only_to_whom_every_page_is() {
    let mut state = State::default();
    let whole = plain(&mut state);
    let page = doc(&mut state, |d| d.page_of = Some(whole));
    let all = [community(vec![]), official()];
    let file = state.docs[&whole].file.clone();
    let shared = format!("{file}/1");
    assert_eq!(
        lent_as_shared(&state, &all, &shared),
        ["charts", "diagrams"]
    );
    state.docs.get_mut(&page).unwrap().kinds = Some(vec![BOARD.to_owned()]);
    state.docs.get_mut(&whole).unwrap().kinds = Some(Vec::new());
    ruled(&mut state, BOARD, Plugins::Hidden);
    assert_eq!(lent_as_shared(&state, &all, &shared), ["diagrams"]);
    assert_eq!(lent_as_shared(&state, &all, &file), ["charts", "diagrams"]);
    assert_eq!(lent_as_shared(&state, &all, "gone"), ["diagrams"]);
}

#[test]
fn only_tistys_own_window_may_ask_whom_a_document_is_lent_to() {
    assert!(asked_by_tisty("main").is_ok());
    for label in ["", "quick", "viewer-1", "finisher-1", "main-2", "plugin"] {
        assert!(asked_by_tisty(label).is_err(), "{label}");
    }
}

#[test]
fn no_call_of_a_plugin_reaches_the_question() {
    for named in ["plugin_blocks_lent", "blocks.lent", "block.lent"] {
        assert!(Method::named(named).is_none(), "{named}");
    }
}
