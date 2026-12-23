//! What every system keeps of each contract: each folder runs these with its own `System`, and the double runs them too, so it cannot drift from the real ones.

use std::collections::HashSet;
use std::io;
use std::path::Path;
use std::process::Command;

use crate::{
    CloudFolders, Facts, FileIdentity, Folders, Identity, Permissions, Placeholders, Processes,
};

pub fn facts<F: Facts>() {
    assert!(!F::NAME.is_empty(), "a system has a name");
    assert!(
        F::EXE_SUFFIX.is_empty() || F::EXE_SUFFIX.starts_with('.'),
        "a program's suffix is nothing or starts with a dot: {:?}",
        F::EXE_SUFFIX
    );
    assert!(
        !F::HOME_VAR.is_empty(),
        "the home is read from a variable with a name"
    );
}

pub fn identity(system: &impl Identity) {
    assert_eq!(
        system.machine_id(),
        system.machine_id(),
        "the machine is the same machine when asked twice"
    );
    assert!(
        !system.os_version().is_empty(),
        "the system's version is never empty"
    );
}

pub fn folders(system: &impl Folders) {
    let Some(roots) = system.defaults() else {
        return;
    };
    for at in [&roots.data, &roots.config, &roots.cache] {
        assert!(at.is_absolute(), "{} is not absolute", at.display());
    }
    if let Some(home) = system.home() {
        assert!(
            home.is_absolute(),
            "the home {} is not absolute",
            home.display()
        );
    }
    let windows = system.window_homes("app.example");
    assert!(
        system.home().is_none() || !windows.is_empty(),
        "the window keeps its storage somewhere"
    );
    for at in windows {
        assert!(at.is_absolute(), "{} is not absolute", at.display());
        let name = at.file_name().unwrap().to_string_lossy();
        assert!(
            name == "app.example" || name.starts_with("app.example."),
            "{} is not its own",
            at.display()
        );
    }
}

pub fn permissions(system: &impl Permissions, room: &Path) {
    let at = room.join("private");
    system
        .made_private(&at)
        .expect("a private file is made where there was none");
    assert!(at.is_file(), "the private file is there once made");
    let again = system
        .made_private(&at)
        .expect_err("a private file is never opened again");
    assert_eq!(again.kind(), io::ErrorKind::AlreadyExists);
    system
        .ours_alone(&at)
        .expect("a file made private can be kept so");
}

pub fn file_identity(system: &impl FileIdentity, one: &Path, its_link: &Path, other: &Path) {
    let twin = |at: &Path| -> io::Result<_> { system.twin(&std::fs::metadata(at)?, at) };
    let one = twin(one).expect("a file has a twin");
    let linked = twin(its_link).expect("a hard link has a twin");
    let other = twin(other).expect("another file has a twin");
    assert!(one == linked, "a path and its hard link are one file");
    assert!(one != other, "two files are two files");
    assert_eq!(HashSet::from([one, linked, other]).len(), 2);
}

pub fn clouds(system: &impl CloudFolders, home: &Path) {
    let ordered = system.ordered();
    let keys: HashSet<_> = ordered.iter().map(|(key, _)| *key).collect();
    assert_eq!(keys.len(), ordered.len(), "each cloud is listed once");
    for (key, name) in ordered {
        assert!(
            !key.is_empty() && !name.is_empty(),
            "a cloud has a key and a name"
        );
        if let Some(found) = system.found(key, home) {
            assert!(
                found.is_dir(),
                "{key} was found at {}, where no folder is",
                found.display()
            );
        }
    }
}

pub fn placeholders(system: &impl Placeholders, plain: &Path) {
    assert!(plain.is_file(), "the check is given a file with its body");
    assert!(
        !system.held_away(plain),
        "a file written here is not held away"
    );
}

pub fn processes(system: &impl Processes, mut long: Command) {
    system.alone(&mut long);
    let mut child = long.spawn().expect("the long command starts");
    system.felled(&mut child);
    assert!(child.wait().is_ok(), "a felled child can be waited on");
    assert!(
        child.try_wait().ok().flatten().is_some(),
        "a felled child has ended"
    );
}
