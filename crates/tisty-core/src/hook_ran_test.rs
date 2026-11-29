use super::*;

const AT: i128 = 1_700_000_000_123_456_789;

#[test]
fn a_recorded_moment_is_read_back_as_the_same_instant() {
    let cache = tempfile::tempdir().unwrap();
    record(cache.path(), "claude-code", AT);

    let read = last(cache.path(), "claude-code").unwrap();
    assert_eq!(read.as_nanosecond(), AT);
}

#[test]
fn a_client_that_never_recorded_has_no_last_moment() {
    let cache = tempfile::tempdir().unwrap();
    assert!(last(cache.path(), "claude-code").is_none());
}

#[test]
fn a_later_record_replaces_the_earlier_one() {
    let cache = tempfile::tempdir().unwrap();
    record(cache.path(), "codex", AT);
    record(cache.path(), "codex", AT + 5_000);

    assert_eq!(
        last(cache.path(), "codex").unwrap().as_nanosecond(),
        AT + 5_000
    );
}

#[test]
fn each_client_keeps_its_own_moment() {
    let cache = tempfile::tempdir().unwrap();
    record(cache.path(), "codex", AT);
    record(cache.path(), "gemini-cli", AT + 7);

    assert_eq!(last(cache.path(), "codex").unwrap().as_nanosecond(), AT);
    assert_eq!(
        last(cache.path(), "gemini-cli").unwrap().as_nanosecond(),
        AT + 7
    );
    assert!(last(cache.path(), "cursor").is_none());
}

#[test]
fn a_bad_client_name_writes_nothing_and_reads_nothing() {
    let cache = tempfile::tempdir().unwrap();
    for name in ["", "../x", "Claude", "a/b"] {
        record(cache.path(), name, AT);
        assert!(last(cache.path(), name).is_none(), "{name:?}");
    }
    assert!(!cache.path().join("hooks-ran").exists());
    assert_eq!(std::fs::read_dir(cache.path()).unwrap().count(), 0);
}

#[test]
fn a_file_with_garbage_inside_reads_as_nothing() {
    let cache = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(cache.path().join("hooks-ran")).unwrap();
    for garbage in [
        "",
        "hello",
        "12.5",
        "99999999999999999999999999999999999999999",
    ] {
        std::fs::write(cache.path().join("hooks-ran").join("codex"), garbage).unwrap();
        assert!(last(cache.path(), "codex").is_none(), "{garbage:?}");
    }
}

#[test]
fn recording_leaves_no_temporary_file_behind() {
    let cache = tempfile::tempdir().unwrap();
    record(cache.path(), "codex", AT);
    record(cache.path(), "codex", AT + 1);

    let names: Vec<String> = std::fs::read_dir(cache.path().join("hooks-ran"))
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().to_string())
        .collect();
    assert_eq!(names, vec!["codex".to_string()]);
}
