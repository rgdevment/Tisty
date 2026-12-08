use super::*;

#[test]
fn a_machine_behind_a_peer_is_refused_naming_the_peer() {
    let said = blamed(
        "store",
        "a write was refused",
        tisty_core::Error::BehindAPeer {
            version: 21,
            device: "dev_b".into(),
        },
    );

    assert_eq!(said.code, "writesBehind");
    assert_eq!(said.name.as_deref(), Some("dev_b"));
}

#[test]
fn a_copy_that_could_not_be_kept_is_refused_saying_why() {
    let said = blamed(
        "store",
        "a write was refused",
        tisty_core::Error::NotKeptBefore {
            why: "the disk is full".into(),
        },
    );

    assert_eq!(said.code, "notKeptBefore");
    assert_eq!(said.name.as_deref(), Some("the disk is full"));
}
