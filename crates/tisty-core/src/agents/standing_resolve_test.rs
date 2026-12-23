use super::*;

type Retarget = Box<dyn Fn(&Target) -> Target>;
type Unsettle = Box<dyn Fn(&mut Room, &Target) -> Target>;

fn codex(room: &Room, said: &str) -> Target {
    room.target(".codex/AGENTS.md", vec![rule("codex", "AGENTS.md", said)])
}

fn held_back(target: &Target) -> Target {
    Target {
        held: true,
        ..target.clone()
    }
}

fn of_memory(target: &Target) -> Target {
    let memory = doc_of("claude-code", Kind::Memory, "p/MEMORY.md", b"- note\n").unwrap();
    Target {
        pieces: vec![piece(&memory)],
        ..target.clone()
    }
}

fn of_two(target: &Target) -> Target {
    Target {
        pieces: vec![
            piece(&rule(GLOBAL, "style.md", "Spanish.\n")),
            piece(&rule("codex", "AGENTS.md", "Codex.\n")),
        ],
        ..target.clone()
    }
}

fn of_blank(target: &Target) -> Target {
    Target {
        pieces: vec![piece(&rule("codex", "AGENTS.md", "\n\n"))],
        ..target.clone()
    }
}

fn nothing_kept(room: &Room, target: &Target) -> bool {
    backups(room.data.path(), &target.at).is_empty()
}

fn outside(room: &Room, target: &Target) {
    room.put(target, "Outside.\n");
}

#[test]
fn overwritable_gives_the_words_overwrite_writes() {
    let mut room = room();
    let target = codex(&room, "Tisty's.\n");
    outside(&room, &target);

    let wanted = overwritable(&room.ledger, &target).unwrap();

    assert_eq!(read(&target), "Outside.\n");
    overwrite(room.data.path(), &mut room.ledger, &target).unwrap();
    assert_eq!(read(&target).into_bytes(), wanted);
}

#[test]
fn overwritable_refuses_what_overwrite_refuses_and_nothing_is_written() {
    let room_of = |tweak: &dyn Fn(&mut Room)| {
        let mut room = room();
        tweak(&mut room);
        room
    };
    let cases: Vec<(&str, Room, Retarget)> = vec![
        (
            "no consent",
            room_of(&|room| room.ledger.consent(false)),
            Box::new(Target::clone),
        ),
        (
            "assistant off",
            room_of(&|room| room.ledger.turn("codex", false)),
            Box::new(Target::clone),
        ),
        ("held", room(), Box::new(held_back)),
        ("memory", room(), Box::new(of_memory)),
        ("two documents", room(), Box::new(of_two)),
        ("blank", room(), Box::new(of_blank)),
    ];
    for (name, mut room, shape) in cases {
        let target = shape(&codex(&room, "Tisty's.\n"));
        outside(&room, &target);

        let said = overwritable(&room.ledger, &target);
        let done = overwrite(room.data.path(), &mut room.ledger, &target);

        assert!(said.is_err(), "{name}");
        assert_eq!(said.map(|_| ()), done, "{name}");
        assert_eq!(read(&target), "Outside.\n", "{name}");
        assert!(nothing_kept(&room, &target), "{name}");
    }
}

#[test]
fn overwritable_refuses_tistys_own_skill_as_foreign_and_a_link_as_linked() {
    let mut room = room();
    let shipped = room.shipped("Tisty 1.50.\n");
    room.put(&shipped, "Mine.\n");
    assert_eq!(overwritable(&room.ledger, &shipped), Err(Refused::Foreign));
    assert_eq!(
        overwrite(room.data.path(), &mut room.ledger, &shipped),
        Err(Refused::Foreign)
    );
    assert_eq!(read(&shipped), "Mine.\n");

    let elsewhere = tempfile::tempdir().unwrap();
    linked_folder(&room.home.path().join(".codex"), elsewhere.path());
    let linked = codex(&room, "Tisty's.\n");
    assert_eq!(overwritable(&room.ledger, &linked), Err(Refused::Linked));
    assert_eq!(
        overwrite(room.data.path(), &mut room.ledger, &linked),
        Err(Refused::Linked)
    );
    assert!(
        std::fs::read_dir(elsewhere.path())
            .unwrap()
            .next()
            .is_none()
    );
}

fn with_a_copy(room: &mut Room) -> Target {
    let target = codex(room, "New.\n");
    room.put(&target, "Old.\n");
    overwrite(room.data.path(), &mut room.ledger, &target).unwrap();
    target
}

#[test]
fn restorable_gives_the_copy_restore_puts_back() {
    let mut room = room();
    let target = with_a_copy(&mut room);

    let copy = restorable(room.data.path(), &room.ledger, &target, 1).unwrap();

    assert_eq!(read(&target), "New.\n");
    restore(room.data.path(), &room.ledger, &target, 1).unwrap();
    assert_eq!(read(&target).into_bytes(), copy);
    assert_eq!(copy, b"Old.\n");
}

#[test]
fn restorable_refuses_what_restore_refuses_and_nothing_is_written() {
    let cases: Vec<(&str, Unsettle, u64)> = vec![
        (
            "no consent",
            Box::new(|room, target| {
                room.ledger.consent(false);
                target.clone()
            }),
            1,
        ),
        (
            "assistant off",
            Box::new(|room, target| {
                room.ledger.turn("codex", false);
                target.clone()
            }),
            1,
        ),
        ("memory", Box::new(|_, target| of_memory(target)), 1),
        ("no such copy", Box::new(|_, target| target.clone()), 9),
        ("copy number zero", Box::new(|_, target| target.clone()), 0),
    ];
    for (name, shape, n) in cases {
        let mut room = room();
        let made = with_a_copy(&mut room);
        let target = shape(&mut room, &made);
        let kept = backups(room.data.path(), &target.at).len();

        let said = restorable(room.data.path(), &room.ledger, &target, n);
        let done = restore(room.data.path(), &room.ledger, &target, n);

        assert!(said.is_err(), "{name}");
        assert_eq!(said.map(|_| ()), done, "{name}");
        assert_eq!(read(&target), "New.\n", "{name}");
        assert_eq!(backups(room.data.path(), &target.at).len(), kept, "{name}");
    }
}

#[test]
fn restorable_refuses_a_copy_of_only_blanks_and_a_link_like_restore() {
    let mut room = room();
    let target = codex(&room, "New.\n");
    room.put(&target, " \n\n");
    overwrite(room.data.path(), &mut room.ledger, &target).unwrap();
    assert_eq!(
        restorable(room.data.path(), &room.ledger, &target, 1),
        Err(Refused::Empty)
    );
    assert_eq!(
        restore(room.data.path(), &room.ledger, &target, 1),
        Err(Refused::Empty)
    );
    assert_eq!(read(&target), "New.\n");

    let mut room = room_with_copy_behind_a_link();
    let target = codex(&room.0, "New.\n");
    assert_eq!(
        restorable(room.0.data.path(), &room.0.ledger, &target, 1),
        Err(Refused::Linked)
    );
    assert_eq!(
        restore(room.0.data.path(), &room.0.ledger, &target, 1),
        Err(Refused::Linked)
    );
    assert!(std::fs::read_dir(room.1.path()).unwrap().next().is_none());
    room.0.ledger.consent(true);
}

fn room_with_copy_behind_a_link() -> (Room, tempfile::TempDir) {
    let mut room = room();
    with_a_copy(&mut room);
    let folder = room.home.path().join(".codex");
    std::fs::remove_dir_all(&folder).unwrap();
    let elsewhere = tempfile::tempdir().unwrap();
    linked_folder(&folder, elsewhere.path());
    (room, elsewhere)
}
