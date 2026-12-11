use super::*;

#[test]
fn a_file_that_is_not_there_is_empty_and_one_that_cannot_be_read_is_not() {
    let tmp = tempfile::tempdir().unwrap();
    let at = tmp.path().join("settings.json");

    assert_eq!(read(&at), Read::Missing);
    assert_eq!(text(&at).unwrap(), "");
    std::fs::write(&at, b"Jos\xE9").unwrap();
    assert_eq!(read(&at), Read::Unread);
    assert!(matches!(text(&at), Err(Stuck::Unread(_))));
    std::fs::write(&at, "José").unwrap();
    assert_eq!(read(&at), Read::Text("José".into()));
    assert_eq!(read(tmp.path()), Read::Unread, "a folder is not a file");
}

#[test]
fn a_file_seen_empty_while_the_agent_writes_it_is_read_again() {
    for (seen, said) in [
        (["", "one"], "one"),
        (["", ""], ""),
        (["one", "two"], "one"),
    ] {
        let mut looks = seen.into_iter();
        let read = settled(|| Read::Text(looks.next().unwrap().into()));
        assert_eq!(read, Read::Text(said.into()));
    }
}

#[test]
fn one_operation_keeps_one_copy_of_what_the_file_held_before_it() {
    let tmp = tempfile::tempdir().unwrap();
    let at = tmp.path().join("settings.json");
    std::fs::write(&at, "one").unwrap();
    let last = tmp.path().join("settings.json.before-tisty-last");

    let mut writes = Writes::default();
    writes.change(&at, "one", "two", false).unwrap();
    writes.change(&at, "two", "three", false).unwrap();
    assert_eq!(std::fs::read_to_string(&at).unwrap(), "three");
    assert_eq!(std::fs::read_to_string(&last).unwrap(), "one");

    Writes::default().remove(&at, "three").unwrap();
    assert!(!at.exists());
    assert_eq!(std::fs::read_to_string(&last).unwrap(), "three");
    Writes::default().remove(&at, "").unwrap();
}

fn linked(real: &Path, link: &Path) {
    #[cfg(unix)]
    std::os::unix::fs::symlink(real, link).unwrap();
    #[cfg(windows)]
    std::os::windows::fs::symlink_file(real, link).unwrap();
}

#[test]
#[cfg_attr(
    windows,
    ignore = "a link needs a privilege Windows gives only to some accounts"
)]
fn a_link_is_written_through_and_stays_a_link() {
    let tmp = tempfile::tempdir().unwrap();
    let real = tmp.path().join("dotfiles.json");
    let link = tmp.path().join("settings.json");
    std::fs::write(&real, "was").unwrap();
    linked(&real, &link);

    Writes::default()
        .change(&link, "was", "now", false)
        .unwrap();

    assert!(std::fs::symlink_metadata(&link).unwrap().is_symlink());
    assert_eq!(std::fs::read_to_string(&real).unwrap(), "now");
}

#[test]
#[cfg_attr(
    windows,
    ignore = "a link needs a privilege Windows gives only to some accounts"
)]
fn a_link_that_leads_nowhere_is_never_taken_for_an_empty_file() {
    let tmp = tempfile::tempdir().unwrap();
    let link = tmp.path().join("settings.json");
    linked(&tmp.path().join("nowhere.json"), &link);

    assert_eq!(read(&link), Read::Unread);
}

#[cfg(unix)]
#[test]
fn a_private_file_and_its_copies_stay_private_and_an_open_one_open() {
    use std::os::unix::fs::PermissionsExt;
    for mode in [0o600, 0o644] {
        let tmp = tempfile::tempdir().unwrap();
        let at = tmp.path().join("settings.json");
        std::fs::write(&at, "was").unwrap();
        std::fs::set_permissions(&at, Permissions::from_mode(mode)).unwrap();

        Writes::default().change(&at, "was", "now", false).unwrap();

        for end in ["", ".before-tisty", ".before-tisty-last"] {
            let one = tmp.path().join(format!("settings.json{end}"));
            let now = std::fs::metadata(&one).unwrap().permissions().mode();
            assert_eq!(now & 0o777, mode, "{end}");
        }
    }
}

fn marker(at: &Path) -> PathBuf {
    copy(at, FOLDERS).unwrap()
}

fn connect_and_disconnect(at: &Path) {
    let mut writes = Writes::default();
    writes.change(at, "", "x", false).unwrap();
    assert!(there(at));
    drop(writes);
    disconnect(at);
}

fn disconnect(at: &Path) {
    let mut writes = Writes::default();
    writes.remove(at, "x").unwrap();
    writes.forget(at);
}

#[test]
fn the_folders_tisty_made_for_a_file_go_with_it_and_the_parent_stays() {
    for levels in [vec!["a"], vec!["a", "b"]] {
        let tmp = tempfile::tempdir().unwrap();
        let mut at = tmp.path().to_path_buf();
        at.extend(&levels);
        at.push("tisty.json");

        let mut writes = Writes::default();
        writes.change(&at, "", "x", false).unwrap();
        assert_eq!(
            std::fs::read_to_string(marker(&at)).unwrap(),
            levels.len().to_string()
        );
        drop(writes);
        disconnect(&at);

        assert!(!tmp.path().join(levels[0]).exists(), "{levels:?}");
        assert!(tmp.path().exists());
        assert_eq!(std::fs::read_dir(tmp.path()).unwrap().count(), 0);
    }
}

#[test]
fn a_folder_that_was_there_before_stays_and_no_count_is_written() {
    let tmp = tempfile::tempdir().unwrap();
    let folder = tmp.path().join("hooks");
    std::fs::create_dir(&folder).unwrap();
    let at = folder.join("tisty.json");

    let mut writes = Writes::default();
    writes.change(&at, "", "x", false).unwrap();
    assert!(!marker(&at).exists());
    drop(writes);
    disconnect(&at);

    assert!(folder.is_dir());
    assert_eq!(std::fs::read_dir(&folder).unwrap().count(), 0);
}

#[test]
fn only_the_levels_tisty_made_go_when_the_first_one_was_there() {
    let tmp = tempfile::tempdir().unwrap();
    let at = tmp.path().join("a").join("b").join("c").join("tisty.json");
    std::fs::create_dir(tmp.path().join("a")).unwrap();

    connect_and_disconnect(&at);

    assert!(tmp.path().join("a").is_dir());
    assert!(!tmp.path().join("a").join("b").exists());
}

#[test]
fn a_folder_tisty_made_stays_when_another_file_was_added_to_it() {
    let tmp = tempfile::tempdir().unwrap();
    let at = tmp.path().join("a").join("tisty.json");
    let mine = tmp.path().join("a").join("mine.json");

    let mut writes = Writes::default();
    writes.change(&at, "", "x", false).unwrap();
    drop(writes);
    std::fs::write(&mine, "mine").unwrap();
    disconnect(&at);

    assert!(mine.exists());
    assert!(!marker(&at).exists());
    assert!(!at.exists());
}

#[test]
fn a_file_still_there_after_taking_tisty_out_keeps_its_folder_and_loses_the_count() {
    let tmp = tempfile::tempdir().unwrap();
    let at = tmp.path().join("a").join("tisty.json");

    let mut writes = Writes::default();
    writes.change(&at, "", "x", false).unwrap();
    drop(writes);
    let mut writes = Writes::default();
    writes.change(&at, "x", "mine", false).unwrap();
    writes.forget(&at);
    drop(writes);

    assert_eq!(std::fs::read_to_string(&at).unwrap(), "mine");
    assert!(!marker(&at).exists());
    assert!(!copy(&at, BEFORE).unwrap().exists());
}

#[test]
fn a_folder_the_person_made_again_while_connected_stays() {
    let tmp = tempfile::tempdir().unwrap();
    let folder = tmp.path().join("a");
    let at = folder.join("tisty.json");

    let mut writes = Writes::default();
    writes.change(&at, "", "x", false).unwrap();
    drop(writes);
    std::fs::remove_dir_all(&folder).unwrap();
    std::fs::create_dir(&folder).unwrap();
    let mut writes = Writes::default();
    writes.change(&at, "", "x", false).unwrap();
    assert!(!marker(&at).exists());
    drop(writes);
    disconnect(&at);

    assert!(folder.is_dir());
}

#[test]
fn a_count_already_written_is_not_written_over_when_the_copy_is_made_again() {
    let tmp = tempfile::tempdir().unwrap();
    let at = tmp.path().join("a").join("b").join("tisty.json");

    Writes::default().change(&at, "", "x", false).unwrap();
    assert_eq!(std::fs::read_to_string(marker(&at)).unwrap(), "2");
    std::fs::remove_file(copy(&at, BEFORE).unwrap()).unwrap();
    Writes::default().change(&at, "x", "y", false).unwrap();

    assert_eq!(std::fs::read_to_string(marker(&at)).unwrap(), "2");
    assert!(copy(&at, BEFORE).unwrap().exists());
}

#[test]
fn two_files_in_one_chain_of_folders_take_all_of_them_along() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().join("x");
    let shallow = root.join("f1");
    let deep = root.join("y").join("f2");

    let mut writes = Writes::default();
    writes.change(&shallow, "", "x", false).unwrap();
    writes.change(&deep, "", "x", false).unwrap();
    drop(writes);
    assert_eq!(std::fs::read_to_string(marker(&shallow)).unwrap(), "1");
    assert_eq!(std::fs::read_to_string(marker(&deep)).unwrap(), "1");

    let mut writes = Writes::default();
    writes.remove(&shallow, "x").unwrap();
    writes.forget(&shallow);
    writes.remove(&deep, "x").unwrap();
    writes.forget(&deep);
    drop(writes);

    assert!(!root.exists());
}
