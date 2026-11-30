use std::time::{Duration, SystemTime};

use super::*;

const CEILING: u64 = 1 << 20;

fn part<'a>(upload: &str, at: u64, last: bool, bytes: &'a [u8]) -> Part<'a> {
    Part {
        upload: upload.to_string(),
        name: "a.bin".to_string(),
        at,
        last,
        bytes,
    }
}

fn reading(source: &Path, _name: &str) -> Answer<Vec<u8>> {
    Ok(std::fs::read(source).unwrap())
}

fn room_of(uploads: &Uploads, upload: &str) -> PathBuf {
    held(uploads).get(upload).unwrap().room.clone()
}

fn never(_: &Path, _: &str) -> Answer<Vec<u8>> {
    panic!("kept without being asked");
}

#[test]
fn three_parts_come_back_as_the_whole_file_and_leave_nothing() {
    let uploads = Uploads::default();
    let data: Vec<u8> = (0..30u8).collect();
    assert!(
        taken(&uploads, part("u1", 0, false, &data[..10]), CEILING, never)
            .unwrap()
            .is_none()
    );
    let room = room_of(&uploads, "u1");
    assert!(room.exists());
    assert!(
        taken(
            &uploads,
            part("u1", 10, false, &data[10..20]),
            CEILING,
            never
        )
        .unwrap()
        .is_none()
    );
    let (kept, name) = taken(
        &uploads,
        part("u1", 20, true, &data[20..]),
        CEILING,
        reading,
    )
    .unwrap()
    .unwrap();
    assert_eq!(kept, data);
    assert_eq!(name, "a.bin");
    assert!(!room.exists());
    assert!(held(&uploads).is_empty());
}

#[test]
fn an_empty_file_is_kept_as_an_empty_file() {
    let uploads = Uploads::default();
    let (kept, _) = taken(&uploads, part("u2", 0, true, &[]), CEILING, reading)
        .unwrap()
        .unwrap();
    assert!(kept.is_empty());
    assert!(held(&uploads).is_empty());
}

#[test]
fn a_part_not_where_the_file_ends_is_refused_and_the_room_removed() {
    let uploads = Uploads::default();
    taken(&uploads, part("u3", 0, false, b"abcd"), CEILING, never).unwrap();
    let room = room_of(&uploads, "u3");
    let refused = taken(&uploads, part("u3", 5, true, b"ef"), CEILING, never).unwrap_err();
    assert_eq!(refused.code, "cannotRead");
    assert!(!room.exists());
    assert!(held(&uploads).is_empty());
}

#[test]
fn a_part_past_the_ceiling_is_refused_before_writing_and_the_room_removed() {
    let uploads = Uploads::default();
    taken(&uploads, part("u4", 0, false, b"abcd"), 10, never).unwrap();
    let room = room_of(&uploads, "u4");
    let written = std::fs::metadata(room.join("a.bin")).unwrap().len();
    assert_eq!(written, 4);
    let refused = taken(&uploads, part("u4", 4, true, b"01234567"), 10, never).unwrap_err();
    assert_eq!(refused.code, "attachmentTooBig");
    assert!(!room.exists());
    assert!(held(&uploads).is_empty());
}

#[test]
fn a_first_part_past_the_ceiling_is_refused_and_leaves_no_room() {
    let uploads = Uploads::default();
    let refused = taken(&uploads, part("u4b", 0, true, b"0123456789a"), 10, never).unwrap_err();
    assert_eq!(refused.code, "attachmentTooBig");
    assert!(held(&uploads).is_empty());
}

#[test]
fn a_part_reaching_exactly_the_ceiling_is_kept() {
    let uploads = Uploads::default();
    taken(&uploads, part("u4c", 0, false, b"abcde"), 10, never).unwrap();
    let (kept, _) = taken(&uploads, part("u4c", 5, true, b"fghij"), 10, reading)
        .unwrap()
        .unwrap();
    assert_eq!(kept, b"abcdefghij");
}

#[test]
fn a_later_part_of_an_unknown_upload_is_refused() {
    let uploads = Uploads::default();
    let refused = taken(&uploads, part("nope", 4, false, b"abcd"), CEILING, never).unwrap_err();
    assert_eq!(refused.code, "cannotRead");
    assert!(held(&uploads).is_empty());
}

#[test]
fn starting_the_same_upload_again_removes_the_earlier_room() {
    let uploads = Uploads::default();
    taken(&uploads, part("u5", 0, false, b"abcd"), CEILING, never).unwrap();
    let earlier = room_of(&uploads, "u5");
    taken(&uploads, part("u5", 0, false, b"xy"), CEILING, never).unwrap();
    let later = room_of(&uploads, "u5");
    assert_ne!(earlier, later);
    assert!(!earlier.exists());
    assert_eq!(std::fs::read(later.join("a.bin")).unwrap(), b"xy");
    dropped(&uploads, "u5");
    assert!(!later.exists());
}

#[test]
fn only_short_alphanumeric_names_with_dashes_are_upload_ids() {
    assert!(well_named("0123456789abcdef0123456789abcdef"));
    assert!(well_named("a-b"));
    assert!(well_named(&"a".repeat(64)));
    assert!(!well_named(""));
    assert!(!well_named(&"a".repeat(65)));
    assert!(!well_named("../x"));
    assert!(!well_named("a/b"));
    assert!(!well_named("a b"));
}

#[test]
fn old_rooms_are_swept_and_fresh_or_foreign_ones_stay() {
    let temp = tempfile::tempdir().unwrap();
    let make = |name: &str| {
        let room = temp.path().join(name);
        std::fs::create_dir_all(&room).unwrap();
        std::fs::write(room.join("f.bin"), b"x").unwrap();
        room
    };
    let old = make("tisty-pasted-1-0");
    let fresh = make("tisty-pasted-1-1");
    let foreign = make("other-room");

    swept(temp.path(), SystemTime::now());
    assert!(old.exists() && fresh.exists() && foreign.exists());

    let later = SystemTime::now() + Duration::from_secs(2 * 60 * 60);
    swept(temp.path(), later);
    assert!(!old.exists());
    assert!(!fresh.exists());
    assert!(foreign.exists());
}

fn expired(room: PathBuf) -> Upload {
    Upload {
        room,
        name: "a.bin".to_string(),
        written: 0,
        touched: SystemTime::now() - (FORGOTTEN_AFTER + Duration::from_secs(1)),
    }
}

fn fresh(room: PathBuf) -> Upload {
    Upload {
        room,
        name: "a.bin".to_string(),
        written: 0,
        touched: SystemTime::now(),
    }
}

#[test]
fn a_dropped_upload_loses_its_room_and_its_place_in_the_map() {
    let uploads = Uploads::default();
    taken(&uploads, part("u6", 0, false, b"abcd"), CEILING, never).unwrap();
    let room = room_of(&uploads, "u6");
    assert!(room.exists());
    dropped(&uploads, "u6");
    assert!(!room.exists());
    assert!(held(&uploads).is_empty());
}

#[test]
fn forgotten_hands_back_the_expired_rooms_and_deletes_nothing() {
    let temp = tempfile::tempdir().unwrap();
    let old = temp.path().join("old");
    let live = temp.path().join("live");
    std::fs::create_dir_all(&old).unwrap();
    std::fs::create_dir_all(&live).unwrap();
    let mut all = HashMap::new();
    all.insert("old".to_string(), expired(old.clone()));
    all.insert("live".to_string(), fresh(live.clone()));

    let rooms = forgotten(&mut all);

    assert_eq!(rooms, vec![old.clone()]);
    assert_eq!(all.keys().collect::<Vec<_>>(), vec!["live"]);
    assert!(old.exists());
    assert!(live.exists());
}

#[test]
fn starting_another_upload_removes_the_expired_rooms_from_disk() {
    let temp = tempfile::tempdir().unwrap();
    let old = temp.path().join("old");
    std::fs::create_dir_all(&old).unwrap();
    std::fs::write(old.join("a.bin"), b"abcd").unwrap();
    let uploads = Uploads::default();
    held(&uploads).insert("stale".to_string(), expired(old.clone()));

    taken(&uploads, part("u7", 0, false, b"xy"), CEILING, never).unwrap();

    assert!(!old.exists());
    assert!(!held(&uploads).contains_key("stale"));
    assert!(held(&uploads).contains_key("u7"));
    dropped(&uploads, "u7");
}
