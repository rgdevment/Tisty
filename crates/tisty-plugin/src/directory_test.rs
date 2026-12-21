use jiff::Timestamp;
use tisty_share_proto::identity::Root;

use super::*;

fn root(n: u8) -> Root {
    Root::from_bytes(&[n; 32])
}

fn share() -> ShareKey {
    ShareKey::from_bytes(&[2; 32])
}

fn certificate(root: &Root) -> Certificate {
    root.certify(&share().public(), Timestamp::from_second(1_000).unwrap())
}

fn shown(root: &Root) -> String {
    root.person().shown()
}

fn entry(id: &str) -> Entry {
    Entry {
        id: id.to_owned(),
        name: "Kanban".to_owned(),
        version: "1.0.0".to_owned(),
        description: Some("A board for tasks".to_owned()),
        tags: vec!["board".to_owned()],
        permissions: vec![Shown {
            id: "store.own".to_owned(),
            required: true,
        }],
        zip: "https://example.com/kanban.zip".to_owned(),
        sha256: "a".repeat(64),
        size: 100,
    }
}

fn directory(issued: u64, entries: Vec<Entry>) -> Directory {
    Directory { issued, entries }
}

fn sealed_bytes(issued: u64, entries: Vec<Entry>) -> Vec<u8> {
    let sealed = seal(
        &share(),
        &certificate(&root(1)),
        &directory(issued, entries),
    )
    .unwrap();
    serde_json::to_vec(&sealed).unwrap()
}

fn opened_with(entries: Vec<Entry>) -> Result<Directory, Fault> {
    opened(&sealed_bytes(5, entries), &shown(&root(1)), &[], None)
}

fn refused_entry(changed: impl FnOnce(&mut Entry)) -> Fault {
    let mut one = entry("kanban-board");
    changed(&mut one);
    opened_with(vec![one]).unwrap_err()
}

#[test]
fn an_empty_file_is_unreadable() {
    assert_eq!(opened(b"", "", &[], None), Err(Fault::Unreadable));
}

#[test]
fn a_sealed_directory_opens_with_its_root() {
    let made = directory(5, vec![entry("kanban-board"), entry("daily-notes")]);

    let opened = opened_with(made.entries.clone()).unwrap();

    assert_eq!(opened, made);
}

#[test]
fn an_empty_directory_opens() {
    assert_eq!(opened_with(Vec::new()).unwrap().entries, Vec::new());
}

#[test]
fn another_root_is_foreign() {
    let bytes = sealed_bytes(5, vec![entry("kanban-board")]);

    assert_eq!(
        opened(&bytes, &shown(&root(9)), &[], None),
        Err(Fault::ForeignRoot)
    );
}

#[test]
fn a_root_that_cannot_be_read_is_foreign() {
    let bytes = sealed_bytes(5, vec![entry("kanban-board")]);

    assert_eq!(opened(&bytes, "", &[], None), Err(Fault::ForeignRoot));
}

#[test]
fn a_changed_body_byte_is_broken() {
    let mut sealed = seal(
        &share(),
        &certificate(&root(1)),
        &directory(5, vec![entry("kanban-board")]),
    )
    .unwrap();
    sealed.body = sealed.body.replace("Kanban", "Kanbaz");
    let bytes = serde_json::to_vec(&sealed).unwrap();

    assert_eq!(
        opened(&bytes, &shown(&root(1)), &[], None),
        Err(Fault::Broken)
    );
}

#[test]
fn a_signature_about_something_else_is_refused() {
    let made = directory(5, vec![entry("kanban-board")]);
    let body = serde_json::to_string(&made).unwrap();
    let signed = share()
        .sign(
            &certificate(&root(1)),
            "tisty.plugin.listed.v1",
            body.as_bytes(),
        )
        .unwrap();
    let bytes = serde_json::to_vec(&Sealed { body, signed }).unwrap();

    assert_eq!(
        opened(&bytes, &shown(&root(1)), &[], None),
        Err(Fault::Broken)
    );
}

#[test]
fn a_directory_older_than_the_one_seen_is_refused() {
    let bytes = sealed_bytes(5, Vec::new());

    assert_eq!(
        opened(&bytes, &shown(&root(1)), &[], Some(6)),
        Err(Fault::Older { issued: 5, seen: 6 })
    );
}

#[test]
fn a_directory_as_new_as_the_one_seen_is_fine() {
    let bytes = sealed_bytes(5, Vec::new());

    assert!(opened(&bytes, &shown(&root(1)), &[], Some(5)).is_ok());
    assert!(opened(&bytes, &shown(&root(1)), &[], Some(4)).is_ok());
}

#[test]
fn a_file_that_is_not_json_is_unreadable() {
    assert_eq!(
        opened(b"not json", &shown(&root(1)), &[], None),
        Err(Fault::Unreadable)
    );
}

#[test]
fn a_file_over_the_most_bytes_is_unreadable() {
    let bytes = vec![b' '; MOST_BYTES + 1];

    assert_eq!(
        opened(&bytes, &shown(&root(1)), &[], None),
        Err(Fault::Unreadable)
    );
}

#[test]
fn an_entry_with_a_bad_id_is_refused() {
    assert_eq!(
        refused_entry(|one| one.id = "Kanban Board".to_owned()),
        Fault::BadEntry("Kanban Board".to_owned())
    );
}

#[test]
fn an_entry_with_a_bad_version_is_refused() {
    assert!(matches!(
        refused_entry(|one| one.version = "one".to_owned()),
        Fault::BadEntry(_)
    ));
}

#[test]
fn an_entry_with_a_blank_name_is_refused() {
    assert!(matches!(
        refused_entry(|one| one.name = "  ".to_owned()),
        Fault::BadEntry(_)
    ));
}

#[test]
fn an_entry_whose_zip_is_not_https_is_refused() {
    assert!(matches!(
        refused_entry(|one| one.zip = "http://example.com/a.zip".to_owned()),
        Fault::BadEntry(_)
    ));
}

#[test]
fn an_entry_whose_zip_names_a_port_is_refused() {
    assert!(matches!(
        refused_entry(|one| one.zip = "https://example.com:8443/a.zip".to_owned()),
        Fault::BadEntry(_)
    ));
}

#[test]
fn an_entry_whose_zip_carries_a_login_is_refused() {
    assert!(matches!(
        refused_entry(|one| one.zip = "https://me:secret@example.com/a.zip".to_owned()),
        Fault::BadEntry(_)
    ));
}

#[test]
fn an_entry_with_an_uppercase_sha256_is_refused() {
    assert!(matches!(
        refused_entry(|one| one.sha256 = "A".repeat(64)),
        Fault::BadEntry(_)
    ));
}

#[test]
fn an_entry_with_a_short_sha256_is_refused() {
    assert!(matches!(
        refused_entry(|one| one.sha256 = "a".repeat(63)),
        Fault::BadEntry(_)
    ));
}

#[test]
fn an_entry_with_nine_tags_is_refused() {
    assert!(matches!(
        refused_entry(|one| one.tags = (0..9).map(|n| format!("tag{n}")).collect()),
        Fault::BadEntry(_)
    ));
}

#[test]
fn an_entry_with_eight_tags_is_fine() {
    let mut one = entry("kanban-board");
    one.tags = (0..8).map(|n| format!("tag{n}")).collect();

    assert!(opened_with(vec![one]).is_ok());
}

#[test]
fn an_entry_with_a_tag_repeated_in_another_case_is_refused() {
    assert!(matches!(
        refused_entry(|one| one.tags = vec!["Board".to_owned(), "board".to_owned()]),
        Fault::BadEntry(_)
    ));
}

#[test]
fn an_entry_asking_for_an_unknown_permission_is_refused() {
    assert!(matches!(
        refused_entry(|one| {
            one.permissions = vec![Shown {
                id: "made.up".to_owned(),
                required: false,
            }];
        }),
        Fault::BadEntry(_)
    ));
}

#[test]
fn an_entry_of_size_zero_is_refused() {
    assert!(matches!(
        refused_entry(|one| one.size = 0),
        Fault::BadEntry(_)
    ));
}

#[test]
fn an_entry_bigger_than_the_packed_limit_is_refused() {
    assert!(matches!(
        refused_entry(|one| one.size = LIMITS.packed_bytes + 1),
        Fault::BadEntry(_)
    ));
}

#[test]
fn an_entry_of_exactly_the_packed_limit_opens() {
    let mut one = entry("kanban-board");
    one.size = LIMITS.packed_bytes;

    assert!(opened_with(vec![one]).is_ok());
}

#[test]
fn two_entries_with_one_id_are_refused() {
    let result = opened_with(vec![entry("kanban-board"), entry("kanban-board")]);

    assert_eq!(result, Err(Fault::BadEntry("kanban-board".to_owned())));
}

#[test]
fn an_unknown_field_in_the_body_is_unreadable() {
    let body = r#"{"issued":5,"entries":[],"extra":1}"#.to_owned();
    let signed = share()
        .sign(&certificate(&root(1)), DIRECTORY, body.as_bytes())
        .unwrap();
    let bytes = serde_json::to_vec(&Sealed { body, signed }).unwrap();

    assert_eq!(
        opened(&bytes, &shown(&root(1)), &[], None),
        Err(Fault::Unreadable)
    );
}

#[test]
fn delivered_holds_only_for_the_exact_size_and_hash() {
    let bytes = b"the package";
    let mut one = entry("kanban-board");
    one.size = bytes.len() as u64;
    one.sha256 = crate::package::sha256(bytes);

    assert!(delivered(&one, bytes));
    assert!(!delivered(&one, b"the packagE"));
    assert!(!delivered(&one, b"the package "));
    one.size += 1;
    assert!(!delivered(&one, bytes));
}

#[test]
fn a_zip_address_must_be_a_plain_https_one() {
    assert!(served_from("https://example.com/a.zip"));
    assert!(!served_from("ftp://example.com/a.zip"));
    assert!(!served_from("nonsense"));
    assert!(!served_from(&format!(
        "https://example.com/{}",
        "a".repeat(2_000)
    )));
}
