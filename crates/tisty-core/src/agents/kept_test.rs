use super::*;

#[test]
fn every_backup_is_kept_newest_first_and_read_back_whole() {
    let data = tempfile::tempdir().unwrap();
    let at = Path::new("/home/rina/.claude/CLAUDE.md");
    keep(data.path(), at, b"one\n", &None).unwrap();
    keep(data.path(), at, b"two\r\n", &None).unwrap();
    let all = kept(data.path(), at);
    assert_eq!(all.iter().map(|one| one.n).collect::<Vec<_>>(), [2, 1]);
    assert_eq!(read_kept(data.path(), at, 2).unwrap(), b"two\r\n");
    assert_eq!(read_kept(data.path(), at, 1).unwrap(), b"one\n");
}

#[test]
fn the_first_backup_stays_and_only_the_last_twenty_others_do() {
    let data = tempfile::tempdir().unwrap();
    let at = Path::new("/home/rina/.codex/AGENTS.md");
    for n in 0..25 {
        keep(data.path(), at, format!("version {n}\n").as_bytes(), &None).unwrap();
    }
    let all = kept(data.path(), at);
    assert_eq!(all.len(), KEPT_AT_MOST + 1);
    assert_eq!(all.first().unwrap().n, 25);
    assert_eq!(all[KEPT_AT_MOST - 1].n, 6);
    let original = all.last().unwrap();
    assert_eq!((original.n, original.bytes, original.pinned), (1, 10, true));
    assert_eq!(read_kept(data.path(), at, 1).unwrap(), b"version 0\n");
    assert_eq!(read_kept(data.path(), at, 5), Err(Refused::NoSuchBackup));
    assert!(all[..KEPT_AT_MOST].iter().all(|one| !one.pinned));
}

#[test]
fn each_file_has_its_own_backups_inside_tistys_store() {
    let data = tempfile::tempdir().unwrap();
    let claude = Path::new("/home/rina/.claude/CLAUDE.md");
    let codex = Path::new("/home/rina/.codex/AGENTS.md");
    keep(data.path(), claude, b"claude\n", &None).unwrap();
    assert!(kept(data.path(), codex).is_empty());
    assert!(data.path().join("agents").join("kept").is_dir());
}

#[test]
fn keeping_the_same_bytes_again_adds_no_second_backup() {
    let data = tempfile::tempdir().unwrap();
    let at = Path::new("/home/rina/.gemini/GEMINI.md");
    assert_eq!(keep(data.path(), at, b"one\n", &None).unwrap(), 1);
    assert_eq!(keep(data.path(), at, b"one\n", &None).unwrap(), 1);
    assert_eq!(keep(data.path(), at, b"two\n", &None).unwrap(), 2);
    assert_eq!(
        keep(data.path(), at, b"one\n", &None).unwrap(),
        3,
        "only the newest backup is compared"
    );
    assert_eq!(kept(data.path(), at).len(), 3);
}

#[test]
fn each_backup_says_when_it_was_kept() {
    let data = tempfile::tempdir().unwrap();
    let at = Path::new("/home/rina/.claude/CLAUDE.md");
    let before = jiff::Timestamp::now() - jiff::SignedDuration::from_secs(60);
    keep(
        data.path(),
        at,
        b"one
",
        &None,
    )
    .unwrap();
    let all = kept(data.path(), at);
    assert!(all[0].at.is_some_and(|when| when > before));
}

fn docs(files: &[&str]) -> Origin {
    Some(files.iter().map(ToString::to_string).collect())
}

fn shelf(data: &Path) -> Vec<String> {
    let shelves = data.join("agents").join("kept");
    let one = std::fs::read_dir(shelves)
        .unwrap()
        .map(|one| one.unwrap().path())
        .find(|one| one.join("where.txt").exists())
        .unwrap();
    let mut names: Vec<String> = std::fs::read_dir(one)
        .unwrap()
        .map(|one| one.unwrap().file_name().into_string().unwrap())
        .collect();
    names.sort();
    names
}

#[test]
fn a_backup_carries_the_documents_it_came_from_and_the_cap_takes_its_note_too() {
    let data = tempfile::tempdir().unwrap();
    let at = Path::new("/home/rina/.codex/AGENTS.md");
    let from = docs(&["a.md"]);
    for n in 0..25 {
        keep(data.path(), at, format!("version {n}\n").as_bytes(), &from).unwrap();
    }
    let said = |n: u64, bytes: &str| kept_from(data.path(), at, n, bytes.as_bytes());
    assert_eq!(said(25, "version 24\n"), docs(&["a.md"]));
    assert_eq!(said(5, "version 4\n"), None);
    let names = shelf(data.path());
    let notes = names
        .iter()
        .filter(|one| one.starts_with('0') && one.ends_with(".from"));
    assert_eq!(notes.count(), KEPT_AT_MOST + 1, "{names:?}");
}

#[test]
fn a_note_left_for_a_backup_an_earlier_tisty_numbered_the_same_says_nothing_of_it() {
    let data = tempfile::tempdir().unwrap();
    let at = Path::new("/home/rina/.codex/AGENTS.md");
    keep(data.path(), at, b"mine\n", &docs(&["a.md"])).unwrap();
    assert_eq!(kept_from(data.path(), at, 1, b"theirs\n"), None);
}

#[test]
fn the_same_words_kept_again_stay_with_what_was_said_of_them_first() {
    let data = tempfile::tempdir().unwrap();
    let told = |at: &Path, first: &Origin, then: &Origin| {
        for from in [first, then] {
            assert_eq!(keep(data.path(), at, b"one\n", from).unwrap(), 1);
        }
        kept_from(data.path(), at, 1, b"one\n")
    };
    let (one, both) = (docs(&["a.md"]), docs(&["a.md", "b.md"]));
    assert_eq!(told(Path::new("/home/rina/a.md"), &one, &both), one);
    assert_eq!(told(Path::new("/home/rina/b.md"), &one, &None), one);
    assert_eq!(told(Path::new("/home/rina/c.md"), &None, &one), None);
}

#[test]
fn a_backup_is_kept_though_its_note_cannot_be_and_then_tells_nobody() {
    let data = tempfile::tempdir().unwrap();
    let at = Path::new("/home/rina/.codex/AGENTS.md");
    let (one, two) = (docs(&["a.md"]), docs(&["b.md"]));
    keep(data.path(), at, b"one\n", &one).unwrap();
    let shelves = data.path().join("agents").join("kept");
    let shelf = std::fs::read_dir(shelves).unwrap().next().unwrap().unwrap();
    std::fs::create_dir(shelf.path().join("0000000002.from")).unwrap();

    assert_eq!(keep(data.path(), at, b"two\n", &two).unwrap(), 2);
    assert_eq!(read_kept(data.path(), at, 2).unwrap(), b"two\n");
    assert_eq!(kept_from(data.path(), at, 1, b"one\n"), one);
    assert_eq!(kept_from(data.path(), at, 2, b"two\n"), None);
}
