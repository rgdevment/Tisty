use super::*;
use tisty_core::Op;
use tisty_core::event::{DeviceId, TaskAdd};

struct Desk {
    _room: tempfile::TempDir,
    here: Here,
    shared: PathBuf,
}

fn desk() -> Desk {
    let room = tempfile::tempdir().unwrap();
    let here = Here {
        data: room.path().join("data"),
        aside: room.path().join("cache"),
        device: "dev_a".to_string(),
    };
    let mut store =
        tisty_core::Store::open(here.data.join(STORE), DeviceId("dev_a".into())).unwrap();
    store
        .append(Op::TaskAdd {
            id: ulid::Ulid::generate(),
            d: TaskAdd::new("lo de dev_a", "a0"),
        })
        .unwrap();
    let shared = room.path().join("shared");
    std::fs::create_dir_all(&shared).unwrap();
    Desk {
        _room: room,
        here,
        shared,
    }
}

fn round<'a>(way: Way, saying: &'a mut dyn FnMut(Reached)) -> Round<'a> {
    Round {
        way,
        alive: &[],
        holds: Holds::Everywhere,
        saying,
    }
}

#[test]
fn nothing_chosen_and_staying_here_carry_nothing() {
    for sync in [None, Some(Sync::Local)] {
        let keeping = chosen(sync.as_ref());

        assert!(keeping.carrier.is_none());
        assert_eq!(keeping.chosen, Chosen::Alone);
    }
}

#[test]
fn a_folder_is_carried_by_a_folder_at_that_place() {
    let at = PathBuf::from("compartida");

    let keeping = chosen(Some(&Sync::Folder(at.clone())));

    assert_eq!(keeping.chosen, Chosen::Folder);
    assert_eq!(keeping.carrier.unwrap().place(), Some(at.as_path()));
}

#[test]
fn a_way_a_later_build_knows_carries_nothing_and_says_so() {
    let later = Sync::Unknown(toml::Value::String("nube".into()));

    let keeping = chosen(Some(&later));

    assert!(keeping.carrier.is_none());
    assert_eq!(keeping.chosen, Chosen::Later);
}

#[test]
fn a_quiet_round_through_the_carrier_opens_what_the_round_opens_today() {
    let desk = desk();
    let folder = Folder::at(desk.shared.clone());
    folder
        .carry(&desk.here, round(Way::Push, &mut |_| {}))
        .unwrap();
    folder
        .carry(&desk.here, round(Way::Both, &mut |_| {}))
        .unwrap();

    let _ = tisty_core::counting::from_now();
    let today = tisty_sync::carry_telling(
        &desk.here.data,
        Some(&desk.here.aside),
        &desk.here.device,
        &desk.shared,
        Way::Both,
        &[],
        Holds::Everywhere,
        &mut |_| {},
    )
    .unwrap();
    let opened_today = tisty_core::counting::from_now();
    let through = folder
        .carry(&desk.here, round(Way::Both, &mut |_| {}))
        .unwrap();
    let opened_through = tisty_core::counting::from_now();

    assert_eq!(through, today);
    assert_eq!(
        opened_through, opened_today,
        "the carrier read more than the round it hands the work to"
    );
}

#[test]
fn a_folder_answers_from_its_own_place() {
    let desk = desk();
    let folder = Folder::at(desk.shared.clone());
    assert!(folder.reachable());
    assert!(!Folder::at(desk.shared.join("ninguna")).reachable());

    folder
        .carry(&desk.here, round(Way::Push, &mut |_| {}))
        .unwrap();

    assert!(folder.been_here(&desk.here));
    assert_eq!(folder.theirs(), tisty_sync::theirs(&desk.shared));
    assert_eq!(folder.kin(&desk.here), Kin::SameLineage);
    assert_eq!(folder.unclaimed(), Holding::Whole);
    assert!(!folder.paper_waiting("dev_a-0001"));
    assert_eq!(folder.paper_print("dev_a-0001"), None);
}

#[test]
fn the_place_is_the_folders_and_nothing_else_has_one() {
    let at = PathBuf::from("compartida");

    assert_eq!(place_of(Some(&Sync::Folder(at.clone()))), Some(at));
    assert_eq!(place_of(None), None);
    assert_eq!(place_of(Some(&Sync::Local)), None);
    assert_eq!(
        place_of(Some(&Sync::Unknown(toml::Value::String("nube".into())))),
        None
    );
}

#[test]
fn only_a_folder_carried_into_while_sharing_attachments_is_stranded_by_leaving_it() {
    let desk = desk();
    let was = Sync::Folder(desk.shared.clone());
    let elsewhere = Sync::Folder(desk.shared.join("otra"));
    let before = strands_on_leaving(&was, &Sync::Local, Holds::Shared, &desk.here);
    Folder::at(desk.shared.clone())
        .carry(&desk.here, round(Way::Push, &mut |_| {}))
        .unwrap();

    assert!(
        !before,
        "a folder never carried into holds nothing of this machine's"
    );
    assert!(strands_on_leaving(
        &was,
        &Sync::Local,
        Holds::Shared,
        &desk.here
    ));
    assert!(strands_on_leaving(
        &was,
        &elsewhere,
        Holds::Shared,
        &desk.here
    ));
    assert!(!strands_on_leaving(&was, &was, Holds::Shared, &desk.here));
    assert!(!strands_on_leaving(
        &was,
        &Sync::Local,
        Holds::Everywhere,
        &desk.here
    ));
}

#[test]
fn a_folder_being_considered_answers_for_its_place_without_being_chosen() {
    let desk = desk();

    let carrier = considering(desk.shared.clone());

    assert_eq!(carrier.place(), Some(desk.shared.as_path()));
    assert_eq!(carrier.unclaimed(), Holding::Whole);
}

#[test]
fn a_folder_synced_through_and_then_left_holds_what_the_list_names_and_nothing_else() {
    let desk = desk();
    let folder = Folder::at(desk.shared.clone());
    let whose = DeviceId(desk.here.device.clone());
    let paths = tisty_core::Paths::new(&desk.here.data, desk.here.data.join("config"));
    let key = tisty_core::signing::mine(&paths, &whose).unwrap();
    tisty_core::vouched::confirm(&desk.here.data, &whose, &tisty_core::signing::shown(&key));
    let paper = desk.here.data.with_file_name("contrato.pdf");
    std::fs::write(&paper, b"el contrato").unwrap();
    let kept = tisty_core::attach::keep(&paper, &desk.here.data, tisty_core::attach::COPIED_IN_DOC)
        .unwrap();
    let body = format!("# Kit\n\n[contrato]({})", kept.at);
    tisty_core::docs::write(&desk.here.data.join("docs"), "dev_a-0001", &body).unwrap();
    tisty_core::Store::open(desk.here.data.join(STORE), whose.clone())
        .unwrap()
        .signing_with(tisty_core::signing::mine(&paths, &whose))
        .append(Op::DocAdd {
            id: ulid::Ulid::generate(),
            d: tisty_core::event::DocAdd {
                step_of: None,
                wrote: None,
                guest: false,
                sown: false,
                made: None,
                by: None,
                said: None,
                file: "dev_a-0001".to_string(),
                order: "a0".into(),
                folder: None,
                page_of: None,
                task_of: None,
                edited: None,
            },
        })
        .unwrap();

    folder
        .carry(&desk.here, round(Way::Both, &mut |_| {}))
        .unwrap();
    let left = tisty_core::moved::said(
        &key,
        tisty_core::moved::Leaving {
            by: &whose,
            to: "local",
            at: 1,
            store: &tisty_core::moved::store_of(&desk.here.data),
            place: &tisty_core::moved::place_of(&Sync::Folder(desk.shared.clone())),
        },
    );
    folder.leave_word(&left).unwrap();

    let there: std::collections::BTreeSet<String> = std::fs::read_dir(&desk.shared)
        .unwrap()
        .map(|one| one.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    assert_eq!(there, LAID_OUT.map(str::to_owned).into_iter().collect());
}
