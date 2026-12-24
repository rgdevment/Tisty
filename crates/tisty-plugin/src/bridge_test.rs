use std::collections::BTreeMap;

use super::*;
use crate::permission::TABLE;
use crate::record::Grant;
use crate::trust::Provenance;

fn grant(id: &str, reach: Reach) -> Grant {
    Grant {
        id: id.to_owned(),
        required: false,
        reach,
        within: None,
    }
}

fn holding(granted: Vec<Grant>) -> Installed {
    Installed {
        id: "kanban-board".to_owned(),
        name: "Kanban".to_owned(),
        version: "1.0.0".to_owned(),
        api: "1.0.0".to_owned(),
        print: "abc".to_owned(),
        provenance: Provenance::Loose,
        sealed_by: None,
        declared: granted.clone(),
        granted,
        guides: BTreeMap::new(),
        linked: Vec::new(),
        stated: crate::runs::Stated::default(),
    }
}

fn folders(names: &[&str]) -> Vec<String> {
    names.iter().map(|one| (*one).to_owned()).collect()
}

#[test]
fn every_permission_a_plugin_method_names_is_in_the_table() {
    for (name, permission) in PLUGIN_METHODS {
        if let Some(id) = permission {
            assert!(TABLE.iter().any(|rule| rule.id == *id), "{name} {id}");
        }
    }
}

#[test]
fn every_method_is_found_by_its_name() {
    for (name, method) in METHODS {
        assert_eq!(Method::named(name), Some(*method));
    }
    assert_eq!(Method::named("tasks.list"), Some(Method::TasksList));
    assert_eq!(Method::named("tasks.get"), Some(Method::TasksGet));
    assert_eq!(Method::named("docs.list"), Some(Method::DocsList));
    assert_eq!(Method::named("docs.get"), Some(Method::DocsGet));
    assert_eq!(Method::named("tasks.search"), Some(Method::TasksSearch));
    assert_eq!(Method::named("docs.search"), Some(Method::DocsSearch));
    assert_eq!(
        Method::named("links.getNetwork"),
        Some(Method::LinksGetNetwork)
    );
    assert_eq!(Method::named("links.getCard"), Some(Method::LinksGetCard));
    assert_eq!(Method::named("notices.show"), Some(Method::NoticesShow));
}

#[test]
fn a_name_that_is_not_a_method_is_not_found() {
    assert_eq!(Method::named("tasks.write"), None);
    assert_eq!(Method::named("Tasks.List"), None);
    assert_eq!(Method::named(""), None);
}

#[test]
fn a_method_asks_for_the_permission_of_what_it_reads() {
    assert_eq!(Method::TasksList.permission(), "tasks.read");
    assert_eq!(Method::TasksGet.permission(), "tasks.read");
    assert_eq!(Method::DocsList.permission(), "docs.read");
    assert_eq!(Method::DocsGet.permission(), "docs.read");
    assert_eq!(Method::TasksSearch.permission(), "tasks.read");
    assert_eq!(Method::DocsSearch.permission(), "docs.read");
    assert_eq!(Method::TasksListLists.permission(), "tasks.read");
    assert_eq!(Method::DocsListFolders.permission(), "docs.read");
    assert_eq!(Method::DocsListBlocks.permission(), "docs.read");
    assert_eq!(Method::LinksGetNetwork.permission(), "links.read");
    assert_eq!(Method::LinksGetCard.permission(), "links.read");
    assert_eq!(Method::NoticesShow.permission(), "notices.show");
}

#[test]
fn links_read_is_served_and_no_longer_waiting() {
    assert!(!NOT_YET.contains(&"links.read"));
    assert!(METHODS.iter().any(|(name, _)| *name == "links.getNetwork"));
    assert!(METHODS.iter().any(|(name, _)| *name == "links.getCard"));
}

#[test]
fn a_grant_for_everything_reaches_any_task_and_any_doc() {
    let one = holding(vec![
        grant("tasks.read", Reach::Everything),
        grant("docs.read", Reach::Everything),
    ]);
    assert!(reaches(&one, "tasks.read", Target::Task { list: None }));
    assert!(reaches(
        &one,
        "tasks.read",
        Target::Task { list: Some("L1") }
    ));
    assert!(reaches(
        &one,
        "docs.read",
        Target::Doc {
            folders: &[],
            root: None,
            held_back: false,
            kind: Kind::DOC
        }
    ));
}

#[test]
fn a_grant_for_a_list_reaches_only_tasks_in_that_list() {
    let one = holding(vec![grant("tasks.read", Reach::List("L1".to_owned()))]);
    assert!(reaches(
        &one,
        "tasks.read",
        Target::Task { list: Some("L1") }
    ));
    assert!(!reaches(
        &one,
        "tasks.read",
        Target::Task { list: Some("L2") }
    ));
}

#[test]
fn a_grant_for_a_list_does_not_reach_a_task_without_one() {
    let one = holding(vec![grant("tasks.read", Reach::List("L1".to_owned()))]);
    assert!(!reaches(&one, "tasks.read", Target::Task { list: None }));
}

#[test]
fn a_grant_for_a_folder_reaches_a_doc_anywhere_under_it() {
    let one = holding(vec![grant("docs.read", Reach::Folder("A".to_owned()))]);
    let chain = folders(&["C", "B", "A"]);
    assert!(reaches(
        &one,
        "docs.read",
        Target::Doc {
            folders: &chain,
            root: None,
            held_back: false,
            kind: Kind::DOC
        }
    ));
}

#[test]
fn a_grant_for_a_folder_does_not_reach_a_doc_outside_it() {
    let one = holding(vec![grant("docs.read", Reach::Folder("A".to_owned()))]);
    let chain = folders(&["C", "B"]);
    assert!(!reaches(
        &one,
        "docs.read",
        Target::Doc {
            folders: &chain,
            root: None,
            held_back: false,
            kind: Kind::DOC
        }
    ));
    assert!(!reaches(
        &one,
        "docs.read",
        Target::Doc {
            folders: &[],
            root: None,
            held_back: false,
            kind: Kind::DOC
        }
    ));
}

#[test]
fn a_folder_grant_never_reaches_a_task_nor_a_list_grant_a_doc() {
    let by_folder = holding(vec![grant("tasks.read", Reach::Folder("A".to_owned()))]);
    assert!(!reaches(
        &by_folder,
        "tasks.read",
        Target::Task { list: Some("A") }
    ));
    let by_list = holding(vec![grant("docs.read", Reach::List("A".to_owned()))]);
    let chain = folders(&["A"]);
    assert!(!reaches(
        &by_list,
        "docs.read",
        Target::Doc {
            folders: &chain,
            root: None,
            held_back: false,
            kind: Kind::DOC
        }
    ));
}

#[test]
fn a_grant_for_another_permission_reaches_nothing() {
    let one = holding(vec![grant("docs.read", Reach::Everything)]);
    assert!(!reaches(&one, "tasks.read", Target::Task { list: None }));
    let none = holding(Vec::new());
    assert!(!reaches(&none, "tasks.read", Target::Task { list: None }));
}

#[test]
fn a_held_back_doc_needs_the_locked_grant_besides_its_reach() {
    let chain = folders(&["A"]);
    let held = Target::Doc {
        folders: &chain,
        root: None,
        held_back: true,
        kind: Kind::DOC,
    };
    let without = holding(vec![grant("docs.read", Reach::Everything)]);
    assert!(!reaches(&without, "docs.read", held));
    let with = holding(vec![
        grant("docs.read", Reach::Everything),
        grant(LOCKED, Reach::Everything),
    ]);
    assert!(reaches(&with, "docs.read", held));
}

#[test]
fn the_locked_grant_alone_reaches_nothing() {
    let chain = folders(&["A"]);
    let one = holding(vec![grant(LOCKED, Reach::Everything)]);
    assert!(!reaches(
        &one,
        "docs.read",
        Target::Doc {
            folders: &chain,
            root: None,
            held_back: true,
            kind: Kind::DOC
        }
    ));
}

#[test]
fn the_locked_grant_does_not_widen_the_reach_of_the_folder() {
    let chain = folders(&["B"]);
    let one = holding(vec![
        grant("docs.read", Reach::Folder("A".to_owned())),
        grant(LOCKED, Reach::Everything),
    ]);
    assert!(!reaches(
        &one,
        "docs.read",
        Target::Doc {
            folders: &chain,
            root: None,
            held_back: true,
            kind: Kind::DOC
        }
    ));
}

#[test]
fn every_permission_has_a_place() {
    let served: Vec<&str> = METHODS
        .iter()
        .flat_map(|(_, method)| [Some(method.permission()), method.beside()])
        .flatten()
        .collect();
    let missing: Vec<&str> = TABLE
        .iter()
        .map(|rule| rule.id)
        .filter(|id| {
            !served.contains(id)
                && *id != LOCKED
                && !NOT_YET.contains(id)
                && !IN_WINDOW.contains(id)
                && !ELSEWHERE.contains(id)
        })
        .collect();
    assert!(missing.is_empty(), "left without a place: {missing:?}");
}

#[test]
fn nothing_served_or_waiting_is_missing_from_the_table() {
    let known = |id: &str| TABLE.iter().any(|rule| rule.id == id);
    let unknown: Vec<&str> = METHODS
        .iter()
        .map(|(_, method)| method.permission())
        .chain(NOT_YET.iter().copied())
        .chain(IN_WINDOW.iter().copied())
        .chain(ELSEWHERE.iter().copied())
        .chain([LOCKED])
        .filter(|id| !known(id))
        .collect();
    assert!(unknown.is_empty(), "not in the table: {unknown:?}");
}

#[test]
fn each_permission_has_one_place_only() {
    let places: Vec<&str> = METHODS
        .iter()
        .map(|(_, method)| method.permission())
        .collect::<std::collections::BTreeSet<_>>()
        .into_iter()
        .chain(NOT_YET.iter().copied())
        .chain(IN_WINDOW.iter().copied())
        .chain(ELSEWHERE.iter().copied())
        .chain([LOCKED])
        .collect();
    let mut twice: Vec<&str> = places
        .iter()
        .copied()
        .filter(|id| places.iter().filter(|one| *one == id).count() > 1)
        .collect();
    twice.dedup();
    assert!(twice.is_empty(), "in more than one place: {twice:?}");
}

#[test]
fn events_guides_and_sharing_wait_no_longer() {
    for id in ["events.hear", "mcp.guide", "share.provider"] {
        assert!(ELSEWHERE.contains(&id), "{id}");
        assert!(!NOT_YET.contains(&id), "{id}");
    }
}

#[test]
fn taking_what_is_captured_is_judged_elsewhere_and_not_a_call_of_the_bridge() {
    assert!(ELSEWHERE.contains(&"ui.capture"));
    assert!(!NOT_YET.contains(&"ui.capture"));
    assert!(
        METHODS
            .iter()
            .all(|(_, method)| method.permission() != "ui.capture")
    );
}

#[test]
fn a_permission_is_not_both_served_and_waiting() {
    for (_, method) in METHODS {
        assert!(!NOT_YET.contains(&method.permission()));
    }
    assert!(!NOT_YET.contains(&LOCKED));
}

#[test]
fn only_a_locked_grant_unlocks() {
    assert!(unlocks(&holding(vec![grant(LOCKED, Reach::Everything)])));
    assert!(!unlocks(&holding(vec![grant(
        "docs.read",
        Reach::Everything
    )])));
    assert!(!unlocks(&holding(Vec::new())));
}

fn chosen(id: &str, within: &str) -> Grant {
    Grant {
        within: Some(within.to_owned()),
        ..grant(id, Reach::Everything)
    }
}

fn types(names: &[&str]) -> &'static [String] {
    Box::leak(folders(names).into_boxed_slice())
}

fn kept_by(names: &[&str]) -> Kind<'static> {
    Kind {
        seen: Seen::Own,
        types: types(names),
    }
}

fn diary_doc(chain: &[String]) -> Target<'_> {
    Target::Doc {
        folders: chain,
        root: None,
        held_back: false,
        kind: kept_by(&["diary"]),
    }
}

fn private(kind: &str) -> Grant {
    grant(PRIVATE, Reach::Type(kind.to_owned()))
}

fn listed(granted: Vec<Grant>) -> Installed {
    Installed {
        provenance: Provenance::Listed,
        ..holding(granted)
    }
}

#[test]
fn a_list_the_person_chose_narrows_a_grant_declared_for_everything() {
    let record = holding(vec![chosen("tasks.read", "L1")]);

    assert!(reaches(
        &record,
        "tasks.read",
        Target::Task { list: Some("L1") }
    ));
    assert!(!reaches(
        &record,
        "tasks.read",
        Target::Task { list: Some("L2") }
    ));
    assert!(!reaches(&record, "tasks.read", Target::Task { list: None }));
}

#[test]
fn a_folder_the_person_chose_reaches_its_subfolders_and_nothing_else() {
    let record = holding(vec![chosen("docs.read", "F1")]);
    let under = folders(&["F2", "F1"]);
    let beside = folders(&["F3"]);

    let doc = |folders| Target::Doc {
        folders,
        root: None,
        held_back: false,
        kind: Kind::DOC,
    };
    assert!(reaches(&record, "docs.read", doc(&under)));
    assert!(!reaches(&record, "docs.read", doc(&beside)));
}

#[test]
fn the_chosen_list_wins_over_the_list_the_plugin_suggested() {
    let suggested = Grant {
        within: Some("L1".to_owned()),
        ..grant("tasks.read", Reach::List("Inbox".to_owned()))
    };
    let record = holding(vec![suggested]);

    assert!(reaches(
        &record,
        "tasks.read",
        Target::Task { list: Some("L1") }
    ));
    assert!(!reaches(
        &record,
        "tasks.read",
        Target::Task {
            list: Some("Inbox")
        }
    ));
}

#[test]
fn a_grant_for_everything_does_not_reach_a_diary_doc() {
    let one = holding(vec![grant("docs.read", Reach::Everything)]);
    assert!(!reaches(&one, "docs.read", diary_doc(&[])));
}

#[test]
fn a_grant_for_a_folder_holding_the_diary_does_not_reach_it() {
    let one = holding(vec![grant("docs.read", Reach::Folder("A".to_owned()))]);
    let chain = folders(&["A"]);
    assert!(!reaches(&one, "docs.read", diary_doc(&chain)));
}

#[test]
fn a_private_type_is_reached_wherever_its_documents_are() {
    let one = listed(vec![private("diary")]);
    let chain = folders(&["B", "A"]);
    assert!(reaches(&one, "docs.read", diary_doc(&chain)));
    assert!(reaches(&one, "docs.read", diary_doc(&[])));
    assert!(
        !reaches(
            &holding(vec![private("diary")]),
            "docs.read",
            diary_doc(&[])
        ),
        "never by a loose plugin"
    );
}

#[test]
fn a_private_type_reaches_no_other_document_no_task_and_no_writing() {
    let one = listed(vec![private("diary")]);
    assert!(!reaches(&one, "docs.read", doc_of(Kind::DOC)));
    assert!(!reaches(
        &one,
        "docs.read",
        doc_of(kept_by(&["acme/ticket"]))
    ));
    assert!(!reaches(&one, "docs.write", diary_doc(&[])));
    assert!(!reaches(&one, "tasks.read", Target::Task { list: None }));
}

#[test]
fn a_document_kept_by_two_types_needs_both() {
    let both = kept_by(&["acme/ticket", "zeta/note"]);
    assert!(!reaches(
        &listed(vec![private("acme/ticket")]),
        "docs.read",
        doc_of(both)
    ));
    assert!(reaches(
        &listed(vec![private("acme/ticket"), private("zeta/note")]),
        "docs.read",
        doc_of(both)
    ));
    let nobody = Kind {
        seen: Seen::Own,
        types: &[],
    };
    assert!(!reaches(
        &listed(vec![
            private("acme/ticket"),
            grant("docs.read", Reach::Everything)
        ]),
        "docs.read",
        doc_of(nobody)
    ));
}

#[test]
fn a_held_back_private_doc_needs_the_locked_grant_too() {
    let held = Target::Doc {
        folders: &[],
        root: None,
        held_back: true,
        kind: kept_by(&["diary"]),
    };
    assert!(!reaches(&listed(vec![private("diary")]), "docs.read", held));
    let with = listed(vec![private("diary"), grant(LOCKED, Reach::Everything)]);
    assert!(reaches(&with, "docs.read", held));
}

fn in_root<'a>(
    root: Option<Root>,
    chain: &'a [String],
    held_back: bool,
    kind: Kind<'a>,
) -> Target<'a> {
    Target::Doc {
        folders: chain,
        root,
        held_back,
        kind,
    }
}

#[test]
fn a_grant_for_the_agents_root_reaches_a_doc_in_it_and_not_one_that_only_has_the_name() {
    let one = holding(vec![grant("docs.read", Reach::Root(Root::Agents))]);
    let chain = folders(&["Sub", "AGENTS"]);
    let there = in_root(Some(Root::Agents), &chain, false, Kind::DOC);
    let named = in_root(None, &chain, false, Kind::DOC);

    assert!(reaches(&one, "docs.read", there));
    assert!(!reaches(&one, "docs.read", named));
}

#[test]
fn a_grant_for_the_agents_root_reaches_no_task() {
    let one = holding(vec![grant("tasks.read", Reach::Root(Root::Agents))]);
    assert!(!reaches(&one, "tasks.read", Target::Task { list: None }));
    assert!(!reaches(
        &one,
        "tasks.read",
        Target::Task {
            list: Some("AGENTS")
        }
    ));
}

#[test]
fn a_hidden_doc_or_one_kept_to_its_own_reach_stays_out_of_the_agents_root() {
    let one = holding(vec![grant("docs.read", Reach::Root(Root::Agents))]);
    let hidden = Kind {
        seen: Seen::Hidden,
        types: &[],
    };
    let own = kept_by(&["acme/ticket"]);

    assert!(!reaches(
        &one,
        "docs.read",
        in_root(Some(Root::Agents), &[], false, hidden)
    ));
    assert!(!reaches(
        &one,
        "docs.read",
        in_root(Some(Root::Agents), &[], false, own)
    ));
}

#[test]
fn a_held_back_doc_in_the_agents_root_needs_the_locked_grant_besides() {
    let held = in_root(Some(Root::Agents), &[], true, Kind::DOC);
    let without = holding(vec![grant("docs.read", Reach::Root(Root::Agents))]);
    assert!(!reaches(&without, "docs.read", held));
    let with = holding(vec![
        grant("docs.read", Reach::Root(Root::Agents)),
        grant(LOCKED, Reach::Everything),
    ]);
    assert!(reaches(&with, "docs.read", held));
}

#[test]
fn the_root_is_looked_for_only_under_the_permission_granted_with_it() {
    let one = holding(vec![
        grant("docs.read", Reach::Root(Root::Agents)),
        grant("docs.write", Reach::Everything),
        grant("tasks.read", Reach::Folder("AGENTS".to_owned())),
    ]);
    assert!(reaches_root(&one, "docs.read"));
    assert!(!reaches_root(&one, "docs.write"));
    assert!(!reaches_root(&one, "tasks.read"));
    assert!(!reaches_root(&one, "links.read"));
}

#[test]
fn only_reading_documents_and_ones_own_entries_open_with_one_of_two() {
    let beside: Vec<Method> = METHODS
        .iter()
        .map(|(_, method)| *method)
        .filter(|method| method.beside().is_some())
        .collect();
    assert_eq!(
        beside,
        [
            Method::DocsList,
            Method::DocsGet,
            Method::DocsListFolders,
            Method::DocsSearch,
            Method::DocsListBlocks,
            Method::UiSetItems
        ]
    );
    assert_eq!(Method::DocsGet.beside(), Some(PRIVATE));
    assert_eq!(Method::UiSetItems.beside(), Some("ui.views"));
}

#[test]
fn every_method_has_exactly_one_name_and_each_name_maps_back_to_it() {
    let all = [
        Method::TasksList,
        Method::TasksGet,
        Method::DocsList,
        Method::DocsGet,
        Method::LinksGetNetwork,
        Method::LinksGetCard,
        Method::LinksGetFile,
        Method::LinksGetPreview,
        Method::StoreGet,
        Method::StoreSet,
        Method::StoreDelete,
        Method::StoreList,
        Method::PlatformListWsl,
        Method::SyncCheck,
        Method::NetworkFetch,
        Method::TasksCreate,
        Method::TasksAddNote,
        Method::LinkedList,
        Method::LinkedGet,
        Method::LinkedCheck,
        Method::LinkedAsk,
        Method::LinkedPropose,
        Method::LinkedResolve,
        Method::ProcessesRun,
        Method::SettingsGet,
        Method::AgentsCheck,
        Method::AgentsList,
        Method::AgentsGetWaiting,
        Method::AgentsGetReaders,
        Method::AgentsPlanSkill,
        Method::AgentsGetMeters,
        Method::TasksSearch,
        Method::DocsSearch,
        Method::TasksListLists,
        Method::DocsListFolders,
        Method::DocsListBlocks,
        Method::AgentsGet,
        Method::AgentsGetDiff,
        Method::AgentsGetCopy,
        Method::AgentsKeep,
        Method::AgentsSetHere,
        Method::AgentsAddLead,
        Method::AgentsCreateRule,
        Method::AgentsCopyRule,
        Method::AgentsCreateSkill,
        Method::AgentsMoveSkill,
        Method::AgentsListHooks,
        Method::AgentsGetHook,
        Method::AgentsCreateHook,
        Method::AgentsSetHook,
        Method::AgentsRunHook,
        Method::AgentsSetHookEntry,
        Method::AgentsOpenImport,
        Method::DocsUpdate,
        Method::DocsAddEntry,
        Method::DocsAppend,
        Method::DocsCreate,
        Method::DocsUnflag,
        Method::DocsMoveEntry,
        Method::TasksListRecords,
        Method::TasksListNotes,
        Method::AgentsListSessions,
        Method::NoticesShow,
        Method::UiSetItems,
        Method::TreeShow,
    ];
    for method in all {
        let names: Vec<&str> = METHODS
            .iter()
            .filter(|(_, one)| *one == method)
            .map(|(name, _)| *name)
            .collect();
        assert_eq!(names.len(), 1, "{method:?}");
        assert_eq!(Method::named(names[0]), Some(method));
    }
    assert_eq!(METHODS.len(), all.len());
}

#[test]
fn the_store_methods_ask_for_store_own_and_it_is_no_longer_waiting() {
    for name in ["store.get", "store.set", "store.delete", "store.list"] {
        let method = Method::named(name).unwrap();
        assert_eq!(method.permission(), "store.own", "{name}");
    }
    assert!(!NOT_YET.contains(&"store.own"));
}

#[test]
fn a_plugin_holds_only_the_permissions_granted_to_it() {
    let one = holding(vec![grant("store.own", Reach::Everything)]);

    assert!(holds(&one, "store.own"));
    assert!(!holds(&one, "docs.read"));
    assert!(!holds(&holding(Vec::new()), "store.own"));
}

#[test]
fn a_grant_above_what_its_provenance_allows_is_not_held() {
    let one = holding(vec![
        grant("store.own", Reach::Everything),
        grant("sync.linked", Reach::Everything),
        grant("not.a.permission", Reach::Everything),
    ]);

    assert!(holds(&one, "store.own"));
    assert!(!holds(&one, "sync.linked"));
    assert!(!holds(&one, "not.a.permission"));
}

#[test]
fn the_wsl_list_is_named_served_and_asks_for_platform_wsl() {
    assert_eq!(
        Method::named("platform.listWsl"),
        Some(Method::PlatformListWsl)
    );
    assert!(METHODS.iter().any(|(name, _)| *name == "platform.listWsl"));
    assert_eq!(Method::PlatformListWsl.permission(), "platform.wsl");
}

#[test]
fn the_linked_methods_are_named_served_and_ask_for_linked_read() {
    assert_eq!(Method::named("linked.list"), Some(Method::LinkedList));
    assert_eq!(Method::named("linked.get"), Some(Method::LinkedGet));
    assert!(METHODS.iter().any(|(name, _)| *name == "linked.list"));
    assert!(METHODS.iter().any(|(name, _)| *name == "linked.get"));
    assert_eq!(Method::LinkedList.permission(), "linked.read");
    assert_eq!(Method::LinkedGet.permission(), "linked.read");
}

#[test]
fn linked_check_is_named_served_asks_for_linked_status_and_is_no_longer_waiting() {
    assert_eq!(Method::named("linked.check"), Some(Method::LinkedCheck));
    assert!(METHODS.iter().any(|(name, _)| *name == "linked.check"));
    assert_eq!(Method::LinkedCheck.permission(), "linked.status");
    assert!(!NOT_YET.contains(&"linked.status"));
}

#[test]
fn the_old_names_of_the_linked_methods_are_unknown() {
    for name in ["linked.read", "linked.status"] {
        assert_eq!(Method::named(name), None, "{name}");
        assert!(METHODS.iter().all(|(one, _)| *one != name), "{name}");
    }
}

#[test]
fn linked_read_is_held_only_within_a_reviewed_ceiling() {
    let mut one = holding(vec![grant("linked.read", Reach::Everything)]);
    assert!(!holds(&one, "linked.read"));
    one.provenance = Provenance::Reviewed;
    assert!(holds(&one, "linked.read"));
}

#[test]
fn a_permission_is_held_when_granted_within_the_ceiling() {
    let mut one = holding(vec![grant("platform.wsl", Reach::Everything)]);
    one.provenance = Provenance::Reviewed;
    assert!(holds(&one, "platform.wsl"));
}

#[test]
fn a_permission_not_granted_is_not_held() {
    let one = holding(vec![grant("tasks.read", Reach::Everything)]);
    assert!(!holds(&one, "platform.wsl"));
    assert!(!holds(&holding(Vec::new()), "platform.wsl"));
}

#[test]
fn a_permission_granted_above_the_ceiling_is_not_held() {
    let one = holding(vec![grant("platform.wsl", Reach::Everything)]);
    assert!(!holds(&one, "platform.wsl"));
}

#[test]
fn a_folder_the_person_chose_never_reaches_the_diary_inside_it() {
    let record = holding(vec![chosen("docs.read", "F1")]);
    let chain = folders(&["F1"]);

    assert!(!reaches(&record, "docs.read", diary_doc(&chain)));
}

#[test]
fn sync_status_and_the_network_are_served_and_wait_no_longer() {
    for (name, permission) in [
        ("sync.check", "sync.read"),
        ("network.fetch", "network.fetch"),
    ] {
        assert_eq!(Method::named(name).unwrap().permission(), permission);
        assert!(!NOT_YET.contains(&permission), "{permission}");
    }
    assert!(NOT_YET.contains(&"share.folio"));
}

fn reviewed(id: &str) -> Installed {
    let mut one = holding(vec![grant(id, Reach::Everything)]);
    one.provenance = Provenance::Reviewed;
    one
}

#[test]
fn each_linked_permission_alone_opens_the_linked_door_to_a_reviewed_plugin() {
    for id in LINKED {
        assert!(holds_linked(&reviewed(id)), "{id}");
    }
}

#[test]
fn no_linked_permission_leaves_the_linked_door_shut() {
    assert!(!holds_linked(&holding(Vec::new())));
    assert!(!holds_linked(&reviewed("tasks.read")));
    assert!(!holds_linked(&reviewed("platform.wsl")));
}

#[test]
fn a_critical_linked_permission_held_by_a_loose_plugin_leaves_the_door_shut() {
    for id in ["linked.read", "linked.write", "linked.resolve"] {
        let one = holding(vec![grant(id, Reach::Everything)]);

        assert!(!holds_linked(&one), "{id}");
    }
}

#[test]
fn the_medium_linked_status_opens_the_door_even_to_a_loose_plugin() {
    let one = holding(vec![grant("linked.status", Reach::Everything)]);

    assert!(holds_linked(&one));
}

#[test]
fn every_linked_permission_is_in_the_table_and_the_table_has_no_other() {
    for id in LINKED {
        assert!(TABLE.iter().any(|rule| rule.id == *id), "{id}");
    }
    let outside: Vec<&str> = TABLE
        .iter()
        .map(|rule| rule.id)
        .filter(|id| id.starts_with("linked.") && !LINKED.contains(id))
        .collect();
    assert!(outside.is_empty(), "not in LINKED: {outside:?}");
}

#[test]
fn linked_ask_is_named_served_and_opened_by_the_least_linked_permission() {
    assert_eq!(Method::named("linked.ask"), Some(Method::LinkedAsk));
    assert!(METHODS.iter().any(|(name, _)| *name == "linked.ask"));
    assert_eq!(Method::LinkedAsk.permission(), "linked.status");
}

fn doc_of(kind: Kind<'static>) -> Target<'static> {
    Target::Doc {
        folders: &[],
        root: None,
        held_back: false,
        kind,
    }
}

#[test]
fn a_class_the_policy_hides_is_reached_by_no_grant_its_own_included() {
    let hidden = Kind {
        seen: Seen::Hidden,
        types: types(&["diary"]),
    };
    let all = listed(vec![
        grant("docs.read", Reach::Everything),
        private("diary"),
    ]);
    assert!(!reaches(&all, "docs.read", doc_of(hidden)));
}

#[test]
fn the_diary_is_written_only_with_docs_write_on_it_and_that_opens_nothing_else() {
    let writes = holding(vec![grant("docs.write", Reach::Diary)]);
    let mine = |seen| Kind {
        seen,
        types: types(&["diary"]),
    };

    assert!(reaches(&writes, "docs.write", doc_of(mine(Seen::Own))));
    assert!(reaches(&writes, "docs.write", doc_of(mine(Seen::Visible))));
    assert!(!reaches(&writes, "docs.write", doc_of(mine(Seen::Hidden))));
    assert!(!reaches(&writes, "docs.read", doc_of(mine(Seen::Own))));
    assert!(!reaches(&writes, "docs.write", doc_of(Kind::DOC)));
    let both = kept_by(&["acme/journal", "diary"]);
    assert!(!reaches(&writes, "docs.write", doc_of(both)));

    let own = doc_of(mine(Seen::Own));
    for other in [
        grant("docs.write", Reach::Everything),
        grant("docs.read", Reach::Diary),
        private("diary"),
    ] {
        assert!(
            !reaches(&listed(vec![other.clone()]), "docs.write", own),
            "{other:?}"
        );
    }
    let old = listed(vec![grant("docs.read", Reach::Diary)]);
    assert!(!reaches(&old, "docs.read", doc_of(mine(Seen::Visible))));
}

#[test]
fn a_type_the_person_shows_to_plugins_is_reached_by_a_broad_grant_and_still_by_its_name() {
    let shown = Kind {
        seen: Seen::Visible,
        types: types(&["diary"]),
    };
    let broad = holding(vec![grant("docs.read", Reach::Everything)]);
    assert!(reaches(&broad, "docs.read", doc_of(shown)));
    assert!(reaches(&broad, "docs.read", doc_of(Kind::DOC)));
    assert!(reaches(
        &listed(vec![private("diary")]),
        "docs.read",
        doc_of(shown)
    ));
}

#[test]
fn the_settings_are_read_under_settings_own_and_it_is_no_longer_waiting() {
    assert_eq!(
        Method::named("settings.get").unwrap().permission(),
        "settings.own"
    );
    assert!(!NOT_YET.contains(&"settings.own"));
}

#[test]
fn a_round_is_set_out_by_the_window_and_waits_no_longer() {
    assert!(IN_WINDOW.contains(&"sync.run"));
    assert!(!NOT_YET.contains(&"sync.run"));
    assert!(
        Method::named("sync.run").is_none(),
        "no bridge method sets a round out"
    );
}

const AGENTS: [(&str, Method); 6] = [
    ("agents.check", Method::AgentsCheck),
    ("agents.list", Method::AgentsList),
    ("agents.getWaiting", Method::AgentsGetWaiting),
    ("agents.getReaders", Method::AgentsGetReaders),
    ("agents.planSkill", Method::AgentsPlanSkill),
    ("agents.getMeters", Method::AgentsGetMeters),
];

#[test]
fn the_agents_methods_are_named_served_and_ask_for_agents_status() {
    for (name, method) in AGENTS {
        assert_eq!(Method::named(name), Some(method), "{name}");
        assert!(METHODS.iter().any(|(served, _)| *served == name), "{name}");
        assert_eq!(method.permission(), "agents.read", "{name}");
    }
    assert!(!NOT_YET.contains(&"agents.read"));
    assert!(!ELSEWHERE.contains(&"agents.read"));
}

const AGENTS_FILES: [(&str, Method); 4] = [
    ("agents.get", Method::AgentsGet),
    ("agents.getDiff", Method::AgentsGetDiff),
    ("agents.getCopy", Method::AgentsGetCopy),
    ("agents.keep", Method::AgentsKeep),
];

#[test]
fn the_four_methods_on_an_agents_file_are_named_and_only_the_card_asks_for_agents_read() {
    for (name, method) in AGENTS_FILES {
        assert_eq!(Method::named(name), Some(method), "{name}");
        assert_eq!(
            METHODS.iter().filter(|(served, _)| *served == name).count(),
            1,
            "{name}"
        );
        let wanted = match method {
            Method::AgentsGet => "agents.read",
            _ => "agents.resolve",
        };
        assert_eq!(method.permission(), wanted, "{name}");
    }
    for id in ["agents.read", "agents.resolve"] {
        assert!(!NOT_YET.contains(&id), "{id}");
        assert!(!ELSEWHERE.contains(&id), "{id}");
        assert!(!IN_WINDOW.contains(&id), "{id}");
    }
}

#[test]
fn the_old_names_of_the_agents_file_methods_are_no_longer_methods() {
    for name in ["agents.doc", "agents.diff", "agents.copy"] {
        assert_eq!(Method::named(name), None, "{name}");
        assert!(METHODS.iter().all(|(served, _)| *served != name), "{name}");
    }
}

#[test]
fn agents_read_does_not_open_what_a_file_outside_tisty_says_and_resolve_opens_no_linked_door() {
    let reads = holding(vec![grant("agents.read", Reach::Everything)]);
    let mut resolves = holding(vec![grant("agents.resolve", Reach::Everything)]);
    let loose = holds(&resolves, "agents.resolve");
    resolves.provenance = Provenance::Reviewed;

    assert!(
        !loose,
        "a loose plugin is held under the ceiling of a critical permission"
    );
    for (name, method) in AGENTS_FILES {
        assert_eq!(
            holds(&reads, method.permission()),
            method == Method::AgentsGet,
            "{name}"
        );
        assert_eq!(
            holds(&resolves, method.permission()),
            method != Method::AgentsGet,
            "{name}"
        );
    }
    assert!(!holds_linked(&resolves));
}

#[test]
fn agents_status_is_held_only_when_granted_and_opens_no_linked_door() {
    let one = holding(vec![grant("agents.read", Reach::Everything)]);

    assert!(holds(&one, "agents.read"));
    assert!(!holds(&holding(Vec::new()), "agents.read"));
    assert!(!holds_linked(&one));
}

#[test]
fn every_window_method_is_opened_by_a_permission_of_the_table() {
    for (name, own) in WINDOW_METHODS {
        assert!(
            TABLE.iter().any(|rule| rule.id == *own),
            "{name} needs {own}"
        );
    }
}

#[test]
fn no_window_method_repeats_a_name_of_tisty() {
    let mut seen = std::collections::BTreeSet::new();
    for (name, _) in WINDOW_METHODS {
        assert!(METHODS.iter().all(|(one, _)| one != name), "{name}");
        assert!(seen.insert(*name), "{name} is listed twice");
    }
}

#[test]
fn the_writes_on_documents_are_served_under_one_permission_and_wait_no_longer() {
    for name in [
        "docs.update",
        "docs.append",
        "docs.addEntry",
        "docs.create",
        "docs.unflag",
    ] {
        assert_eq!(Method::named(name).unwrap().permission(), "docs.write");
    }
    assert!(!NOT_YET.contains(&"docs.write"));
    assert_eq!(Method::named("docs.write"), None);
    assert!(NOT_YET.contains(&"mcp.tools"));
}

#[test]
fn the_journal_methods_are_named_and_ask_for_tasks_journal_which_waits_for_nothing() {
    for (name, method) in [
        ("tasks.listRecords", Method::TasksListRecords),
        ("tasks.listNotes", Method::TasksListNotes),
    ] {
        assert_eq!(Method::named(name), Some(method));
        assert!(METHODS.iter().any(|(one, _)| *one == name));
        assert_eq!(method.permission(), "tasks.journal");
    }
    for name in ["tasks.records", "tasks.notes"] {
        assert_eq!(Method::named(name), None, "{name}");
    }
    assert!(!NOT_YET.contains(&"tasks.journal"));
    assert!(!ELSEWHERE.contains(&"tasks.journal"));
    assert!(!IN_WINDOW.contains(&"tasks.journal"));
}

#[test]
fn the_sessions_method_is_named_and_asks_for_agents_sessions_which_waits_for_nothing() {
    assert_eq!(
        Method::named("agents.listSessions"),
        Some(Method::AgentsListSessions)
    );
    assert!(
        METHODS
            .iter()
            .any(|(name, _)| *name == "agents.listSessions")
    );
    assert_eq!(Method::AgentsListSessions.permission(), "agents.sessions");
    assert!(!NOT_YET.contains(&"agents.sessions"));
    assert!(!ELSEWHERE.contains(&"agents.sessions"));
    assert!(!IN_WINDOW.contains(&"agents.sessions"));
}

#[test]
fn changing_a_task_or_its_steps_is_no_method_of_tisty() {
    for name in ["tasks.update", "tasks.updateSteps"] {
        assert_eq!(Method::named(name), None, "{name}");
    }
}
