use std::os::windows::fs::MetadataExt;
use std::path::Path;

use super::{System, WALKED, account_sid};
use crate::{Permissions, conformance};

#[test]
fn permissions_keep_the_contract() {
    let room = tempfile::tempdir().unwrap();
    conformance::permissions(&System, room.path());
}

#[test]
fn the_key_folder_answers_to_this_user_alone_and_inherits_nothing() {
    let room = tempfile::tempdir().unwrap();
    let private = room.path().join("private");
    std::fs::create_dir_all(&private).unwrap();

    System.key_alone(&private).unwrap();

    let said = sddl_of(&private, room.path());
    let dacl = dacl_of(&said);
    let aces: Vec<&str> = dacl
        .split('(')
        .skip(1)
        .map(|ace| ace.trim_end_matches(|c: char| c == ')' || c.is_whitespace() || c == '\0'))
        .collect();
    let who = |ace: &str| ace.rsplit(';').next().unwrap_or_default().to_string();
    let sid = account_sid().unwrap();
    // SDDL writes the built-in administrator's own SID as LA.
    let mine = |ace: &str| who(ace) == sid || (who(ace) == "LA" && sid.ends_with("-500"));

    assert!(
        dacl.starts_with('P'),
        "something is still inherited: {said}"
    );
    assert!(
        aces.iter()
            .all(|ace| !ace.split(';').nth(1).unwrap_or_default().contains("ID")),
        "something is still inherited: {said}"
    );
    assert!(
        aces.iter()
            .any(|ace| mine(ace) && ace.split(';').nth(2) == Some("FA")),
        "the folder went to someone else: {said}"
    );
    // Windows itself and its administrators can always take any folder, so the key is kept from everyone else.
    assert!(
        aces.iter()
            .all(|ace| mine(ace) || who(ace) == "SY" || who(ace) == "BA"),
        "more than this user can reach the key: {said}"
    );
}

#[test]
fn the_home_set_aside_is_hidden_inherits_nothing_and_is_looked_at_once() {
    let room = tempfile::tempdir().unwrap();
    let home = room.path().join(".tisty");
    std::fs::create_dir_all(home.join("data")).unwrap();

    System.tucked(&home).unwrap();
    System.tucked(&home).unwrap();

    let hidden = std::fs::metadata(&home).unwrap().file_attributes() & 0x2;
    assert_ne!(hidden, 0, "the home is still in plain sight");
    assert!(home.join(WALKED).exists(), "a finished walk left no mark");
    let said = sddl_of(&home, room.path());
    let dacl = dacl_of(&said);
    assert!(dacl.starts_with('P'), "the home still inherits: {said}");
    assert!(
        dacl.contains(";;;SY)"),
        "a backup running as the system account lost the store: {said}"
    );
    assert!(
        !dacl.contains("ID;"),
        "something is still inherited: {said}"
    );
}

#[test]
fn a_home_somebody_hid_by_hand_is_still_kept_to_this_account() {
    let room = tempfile::tempdir().unwrap();
    let home = room.path().join(".tisty");
    std::fs::create_dir_all(&home).unwrap();
    let hid = std::process::Command::new("attrib")
        .arg("+h")
        .arg(&home)
        .status()
        .unwrap();
    assert!(hid.success());

    System.tucked(&home).unwrap();

    let said = sddl_of(&home, room.path());
    assert!(
        dacl_of(&said).starts_with('P'),
        "a hidden home was taken as kept: {said}"
    );
}

#[test]
fn a_walk_cut_short_is_walked_again_though_the_home_itself_is_kept() {
    let room = tempfile::tempdir().unwrap();
    let home = room.path().join(".tisty");
    std::fs::create_dir_all(&home).unwrap();
    System.tucked(&home).unwrap();
    std::fs::remove_file(home.join(WALKED)).unwrap();

    System.tucked(&home).unwrap();

    assert!(
        home.join(WALKED).exists(),
        "a home with no mark of a finished walk was taken as kept"
    );
}

#[test]
fn a_file_or_folder_is_left_as_it_was() {
    let room = tempfile::tempdir().unwrap();
    let before = sddl_of(room.path(), room.path());

    System.ours_alone(room.path()).unwrap();

    assert_eq!(sddl_of(room.path(), room.path()), before);
}

fn dacl_of(said: &str) -> String {
    said.lines()
        .nth(1)
        .and_then(|line| line.split_once("D:"))
        .map(|(_, dacl)| dacl.to_string())
        .unwrap_or_default()
}

fn sddl_of(at: &Path, room: &Path) -> String {
    let saved = room.join("acl");
    let _ = std::fs::remove_file(&saved);
    let done = std::process::Command::new("icacls")
        .arg(at)
        .arg("/save")
        .arg(&saved)
        .output()
        .unwrap();
    assert!(done.status.success(), "{done:?}");
    let raw = std::fs::read(&saved).unwrap();
    let words: Vec<u16> = raw
        .as_chunks::<2>()
        .0
        .iter()
        .map(|two| u16::from_le_bytes(*two))
        .collect();
    String::from_utf16_lossy(&words)
}
