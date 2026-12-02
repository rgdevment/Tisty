use super::*;

fn at(text: &str) -> Timestamp {
    text.parse().unwrap()
}

fn now() -> Timestamp {
    at("2026-12-01T12:00:00Z")
}

fn row() -> Row {
    Row {
        repo: "0123456789abcdef".into(),
        branch: Some("feat/x".into()),
        commit: Some("a1b2c3d".into()),
        uncommitted: 2,
        ahead: 1,
        behind: 0,
        upstream: Upstream::Set,
        client: Some("claude-code".into()),
        task: None,
        checked: at("2026-12-01T11:59:00Z"),
        last: at("2026-12-01T11:59:30Z"),
        ended: None,
    }
}

fn record(rows: Vec<Row>) -> Record {
    Record {
        relay: VERSION,
        written: at("2026-12-01T11:59:40Z"),
        rows,
        off: false,
        wiped_all: None,
    }
}

fn read_rows(rows: Vec<Row>) -> Vec<Row> {
    Record::read(&record(rows).bytes(), now()).unwrap().rows
}

#[test]
fn a_record_goes_out_and_comes_back_the_same() {
    let sent = record(vec![row()]);
    assert_eq!(Record::read(&sent.bytes(), now()), Some(sent));
}

#[test]
fn an_unknown_version_or_broken_json_reads_as_nothing() {
    let mut sent = record(vec![row()]);
    sent.relay = VERSION + 1;
    assert_eq!(Record::read(&sent.bytes(), now()), None);
    assert_eq!(Record::read(b"{ not json", now()), None);
    assert_eq!(Record::read(b"", now()), None);
}

#[test]
fn a_record_bigger_than_the_cap_reads_as_nothing() {
    let big = vec![b' '; 70 * 1024];
    assert_eq!(Record::read(&big, now()), None);
}

#[test]
fn a_record_written_in_the_future_reads_as_nothing() {
    let mut sent = record(vec![row()]);
    sent.written = at("2026-12-01T12:10:00Z");
    assert_eq!(Record::read(&sent.bytes(), now()), None);
    sent.written = at("2026-12-01T12:04:00Z");
    assert!(Record::read(&sent.bytes(), now()).is_some());
}

#[test]
fn a_branch_with_a_space_dots_a_reflog_mark_or_a_control_character_is_dropped() {
    for bad in [
        "has space",
        "a..b",
        "a@{1}",
        "tab\there",
        "new\nline",
        "-leading",
        "trailing/",
        "x.lock",
        "a//b",
        "@",
        "",
        "ñandú",
    ] {
        let mut one = row();
        one.branch = Some(bad.into());
        assert!(read_rows(vec![one]).is_empty(), "{bad:?}");
    }
    let mut long = row();
    long.branch = Some("a".repeat(101));
    assert!(read_rows(vec![long]).is_empty());
    let mut edge = row();
    edge.branch = Some("a".repeat(100));
    assert_eq!(read_rows(vec![edge]).len(), 1);
}

#[test]
fn a_commit_that_is_not_seven_lowercase_hex_characters_is_dropped() {
    for bad in ["a1b2c3", "a1b2c3d4", "A1B2C3D", "a1b2c3g", "a1b2 3d"] {
        let mut one = row();
        one.commit = Some(bad.into());
        assert!(read_rows(vec![one]).is_empty(), "{bad:?}");
    }
}

#[test]
fn an_unknown_client_or_a_task_that_is_not_an_id_is_dropped() {
    let mut one = row();
    one.client = Some("evil-agent".into());
    assert!(read_rows(vec![one]).is_empty());
    let mut two = row();
    two.task = Some("not-a-task".into());
    assert!(read_rows(vec![two]).is_empty());
    let mut fine = row();
    fine.task = Some(ulid::Ulid::generate().to_string());
    assert_eq!(read_rows(vec![fine]).len(), 1);
}

#[test]
fn counts_over_a_million_are_dropped_and_a_million_stays() {
    for pick in 0..3 {
        let mut one = row();
        match pick {
            0 => one.uncommitted = COUNT_AT_MOST + 1,
            1 => one.ahead = COUNT_AT_MOST + 1,
            _ => one.behind = COUNT_AT_MOST + 1,
        }
        assert!(read_rows(vec![one]).is_empty());
    }
    let mut edge = row();
    edge.uncommitted = COUNT_AT_MOST;
    assert_eq!(read_rows(vec![edge]).len(), 1);
}

#[test]
fn a_row_with_a_wrong_repo_key_is_dropped() {
    for bad in [
        "",
        "0123456789ABCDEF",
        "0123456789abcde",
        "0123456789abcdeg",
    ] {
        let mut one = row();
        one.repo = bad.into();
        assert!(read_rows(vec![one]).is_empty(), "{bad:?}");
    }
}

#[test]
fn a_row_from_the_future_beyond_five_minutes_is_dropped() {
    let mut late = row();
    late.last = at("2026-12-01T12:06:00Z");
    assert!(read_rows(vec![late]).is_empty());
    let mut checked = row();
    checked.checked = at("2026-12-01T12:06:00Z");
    assert!(read_rows(vec![checked]).is_empty());
    let mut ended = row();
    ended.ended = Some(at("2026-12-01T12:06:00Z"));
    assert!(read_rows(vec![ended]).is_empty());
    let mut soon = row();
    soon.last = at("2026-12-01T12:04:00Z");
    assert_eq!(read_rows(vec![soon]).len(), 1);
}

#[test]
fn a_row_older_than_fourteen_days_is_dropped() {
    let mut old = row();
    old.last = at("2026-11-16T11:59:00Z");
    old.checked = old.last;
    assert!(read_rows(vec![old]).is_empty());
    let mut near = row();
    near.last = at("2026-11-17T12:30:00Z");
    near.checked = near.last;
    assert_eq!(read_rows(vec![near]).len(), 1);
}

#[test]
fn only_the_sound_rows_survive_and_no_more_than_twelve() {
    let mut bad = row();
    bad.commit = Some("zzzzzzz".into());
    let rows = read_rows(vec![row(), bad, row()]);
    assert_eq!(rows.len(), 2);
    let many: Vec<Row> = (0..20).map(|_| row()).collect();
    assert_eq!(read_rows(many).len(), ROWS_AT_MOST);
}

#[test]
fn a_wipe_in_the_future_is_ignored_and_a_past_one_is_kept() {
    let mut sent = record(vec![]);
    sent.off = true;
    sent.wiped_all = Some(at("2026-12-01T12:30:00Z"));
    assert_eq!(Record::read(&sent.bytes(), now()).unwrap().wiped_all, None);
    sent.wiped_all = Some(at("2026-12-01T11:00:00Z"));
    assert_eq!(
        Record::read(&sent.bytes(), now()).unwrap().wiped_all,
        Some(at("2026-12-01T11:00:00Z"))
    );
}

#[test]
fn a_tombstone_carries_no_rows_even_if_the_file_has_them() {
    let mut sent = record(vec![row()]);
    sent.off = true;
    let read = Record::read(&sent.bytes(), now()).unwrap();
    assert!(read.is_tombstone());
    assert!(read.rows.is_empty());
    let made = Record::tombstone(now(), None);
    assert!(made.is_tombstone() && made.rows.is_empty());
    let bytes = String::from_utf8(made.bytes()).unwrap();
    assert!(!bytes.contains("rows"), "{bytes}");
}

#[test]
fn a_turn_is_open_until_it_ended_and_nothing_newer_came() {
    let mut one = row();
    assert!(one.open_turn());
    one.ended = Some(at("2026-12-01T11:59:40Z"));
    assert!(!one.open_turn());
    one.ended = Some(at("2026-12-01T11:59:10Z"));
    assert!(one.open_turn());
}

#[test]
fn same_facts_ignores_the_times_but_not_the_numbers_or_the_open_turn() {
    let one = row();
    let mut later = row();
    later.last = at("2026-12-01T11:59:50Z");
    later.checked = at("2026-12-01T11:59:50Z");
    assert!(one.same_facts(&later));
    let mut more = row();
    more.uncommitted = 3;
    assert!(!one.same_facts(&more));
    let mut closed = row();
    closed.ended = Some(at("2026-12-01T11:59:40Z"));
    assert!(!one.same_facts(&closed));
    let mut branch = row();
    branch.branch = Some("main".into());
    assert!(!one.same_facts(&branch));
}

#[test]
fn the_validators_say_what_they_accept() {
    assert!(is_commit("0123abc"));
    assert!(!is_commit("0123ABC"));
    assert!(is_client("claude-code"));
    assert!(!is_client("Claude Code"));
    assert!(is_branch("feat/relay-turn_record+1#2@x"));
    assert!(!is_branch("feat\\x"));
    assert!(fresh(at("2026-11-20T00:00:00Z"), now()));
    assert!(!fresh(at("2026-11-10T00:00:00Z"), now()));
}
