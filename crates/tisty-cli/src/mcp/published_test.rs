use super::*;
use tisty_core::event::{DeviceId, Event, Op, RecordAdd, Resolve, TaskAdd};
use tisty_core::model::TaskId;
use ulid::Ulid;

const AFTER_ANY_TASK: i64 = 1_794_441_600;
const URL: &str = "https://github.com/owner/repo/pull/7";
const REPO: &str = "github.com/owner/repo";
const COMMIT: &str = "a1b2c3d4e5f60718293a4b5c6d7e8f9012345678";
const OTHER: &str = "0123456789abcdef0123456789abcdef01234567";

struct Tale {
    log: Vec<Event>,
}

impl Tale {
    fn new() -> Self {
        Self { log: Vec::new() }
    }

    fn push(&mut self, op: Op) {
        let at = AFTER_ANY_TASK + self.log.len() as i64;
        self.log.push(Event::new(
            DeviceId("dev_me".into()),
            jiff::Timestamp::from_second(at).unwrap(),
            op,
        ));
    }

    fn task(&mut self, number: u64, title: &str) -> TaskId {
        let id = TaskId::from_parts(number, number as u128);
        self.push(Op::TaskAdd {
            id,
            d: TaskAdd::new(title, "a0"),
        });
        id
    }

    fn record(
        &mut self,
        id: TaskId,
        stage: RecordStage,
        with: impl FnOnce(&mut RecordAdd),
    ) -> Ulid {
        let record = Ulid::generate();
        let mut d = RecordAdd::new(record, RecordKind::Pr, "the pull request", stage);
        with(&mut d);
        self.push(Op::TaskRecord { id, d });
        record
    }

    fn with_url(&mut self, id: TaskId, stage: RecordStage) -> Ulid {
        self.record(id, stage, |d| {
            d.url = Some(URL.into());
            d.repo = Some(REPO.into());
            d.branch = Some("feat/x".into());
            d.commit = Some(COMMIT.into());
        })
    }

    fn by_branch(&mut self, id: TaskId, stage: RecordStage) -> Ulid {
        self.record(id, stage, |d| {
            d.repo = Some(REPO.into());
            d.branch = Some("feat/x".into());
            d.commit = Some(COMMIT.into());
        })
    }

    fn closed(&mut self, id: TaskId) {
        self.push(Op::TaskDone { id, filled: false });
    }

    fn hidden(&mut self, id: TaskId) {
        self.push(Op::TaskHide { id });
    }

    fn resolved(&mut self, id: TaskId) {
        self.push(Op::TaskResolve {
            id,
            d: Resolve::new(Ulid::generate()),
        });
    }

    fn state(&self) -> State {
        State::replay(&self.log)
    }
}

fn seen(did: Did) -> Seen {
    Seen {
        did,
        url: None,
        repo: Some(REPO.into()),
        branch: Some("feat/x".into()),
        commit: Some(COMMIT.into()),
        main_line: false,
    }
}

fn with_url(did: Did) -> Seen {
    Seen {
        url: Some(URL.into()),
        ..seen(did)
    }
}

fn said_by(tale: &Tale, seen: &Seen, last: Option<TaskId>) -> Option<Notice> {
    let state = tale.state();
    let last = last.and_then(|id| state.tasks.get(&id));
    notice(&state, seen, last, true)
}

fn a_task_with_a_record(stage: RecordStage) -> (Tale, TaskId) {
    let mut tale = Tale::new();
    let id = tale.task(1, "Ship the export");
    tale.with_url(id, stage);
    (tale, id)
}

#[test]
fn with_no_record_and_no_task_touched_the_hook_stays_silent() {
    let mut tale = Tale::new();
    tale.task(1, "Ship the export");

    for did in [Did::Pushed, Did::Opened, Did::Merged, Did::Armed] {
        assert_eq!(said_by(&tale, &with_url(did), None), None, "{did:?}");
    }
}

#[test]
fn a_push_of_the_commit_already_recorded_only_says_it_pushed() {
    let (tale, _) = a_task_with_a_record(RecordStage::Open);

    let one = said_by(&tale, &with_url(Did::Pushed), None).unwrap();

    assert_eq!(one.said, "You pushed `feat/x`.");
    assert!(!one.asks);
    assert_eq!(one.key, None);
    assert!(one.recorded);
}

#[test]
fn a_push_of_a_new_commit_teaches_the_record_by_url() {
    let (tale, _) = a_task_with_a_record(RecordStage::Open);
    let seen = Seen {
        commit: Some(OTHER.into()),
        ..with_url(Did::Pushed)
    };

    let one = said_by(&tale, &seen, None).unwrap();

    assert!(one.asks);
    assert_eq!(one.key, Some(format!("push {URL} {OTHER}")));
    assert!(
        one.said
            .contains(&format!("the branch of the pull request {URL}"))
    );
    assert!(one.said.contains(&format!(
        "`record`: `url` {URL}, `stage: \"open\"`, `commit` {OTHER}"
    )));
}

#[test]
fn a_push_to_a_failed_record_teaches_it_fixed() {
    let (tale, _) = a_task_with_a_record(RecordStage::Failed);
    let seen = Seen {
        commit: Some(OTHER.into()),
        ..with_url(Did::Pushed)
    };

    let one = said_by(&tale, &seen, None).unwrap();

    assert!(one.said.contains("`stage: \"fixed\"`"), "{}", one.said);
}

#[test]
fn a_push_to_a_record_without_a_url_names_its_repo_and_branch() {
    let mut tale = Tale::new();
    let id = tale.task(1, "Ship the export");
    tale.by_branch(id, RecordStage::Open);
    let seen = Seen {
        commit: Some(OTHER.into()),
        ..seen(Did::Pushed)
    };

    let one = said_by(&tale, &seen, None).unwrap();

    assert!(
        one.said
            .contains("the branch recorded on \"Ship the export\"")
    );
    assert!(one.said.contains(&format!(
        "`repo` {REPO}, `branch` feat/x, `stage: \"open\"`"
    )));
    assert_eq!(one.key, Some(format!("push feat/x {OTHER}")));
}

#[test]
fn a_push_with_no_commit_read_only_says_it_pushed() {
    let (tale, _) = a_task_with_a_record(RecordStage::Open);
    let seen = Seen {
        commit: None,
        ..with_url(Did::Pushed)
    };

    let one = said_by(&tale, &seen, None).unwrap();

    assert!(!one.asks);
    assert_eq!(one.said, "You pushed `feat/x`.");
}

#[test]
fn a_pull_request_opened_that_the_record_already_holds_says_nothing() {
    let (tale, _) = a_task_with_a_record(RecordStage::Open);

    let one = said_by(&tale, &with_url(Did::Opened), None).unwrap();

    assert_eq!(one.said, "");
    assert!(!one.asks);
}

#[test]
fn a_pull_request_opened_for_a_record_without_a_url_teaches_the_url() {
    let mut tale = Tale::new();
    let id = tale.task(1, "Ship the export");
    tale.by_branch(id, RecordStage::Open);

    let one = said_by(&tale, &with_url(Did::Opened), None).unwrap();

    assert_eq!(one.key, Some(format!("opened {URL}")));
    assert!(one.said.starts_with(&format!(
        "You opened the pull request {URL} from `feat/x` at `{COMMIT}`."
    )));
    assert!(one.said.contains("`task_note` on \"Ship the export\""));
    assert!(
        one.said
            .contains("Record it again as `failed`, with what failed")
    );
    assert!(one.said.contains("as `fixed` with the new `commit`"));
    assert!(one.said.contains("`branch`, `commit`, `title`)"));
}

#[test]
fn a_merge_teaches_the_record_by_its_url_on_the_open_task() {
    let (tale, _) = a_task_with_a_record(RecordStage::Open);

    let one = said_by(&tale, &with_url(Did::Merged), None).unwrap();

    assert_eq!(one.key, Some(format!("merged {URL}")));
    assert!(
        one.said
            .starts_with(&format!("You merged the pull request {URL}."))
    );
    assert!(
        one.said
            .contains(&format!("`record` (`url` {URL}, `stage: \"merged\"`)"))
    );
    assert!(matches!(one.tail, Tail::Leave(..)));
}

#[test]
fn a_merge_of_a_record_without_a_url_gives_the_url_with_the_stage() {
    let mut tale = Tale::new();
    let id = tale.task(1, "Ship the export");
    let record = tale.by_branch(id, RecordStage::Open);
    let state = tale.state();
    let by = Refs::of(&state.tasks[&id]).of_id(record);

    let one = said_by(&tale, &with_url(Did::Merged), None).unwrap();

    assert!(
        one.said.contains(&format!(
            "`record` (`ref` {by}, `stage: \"merged\"`, `url` {URL})"
        )),
        "{}",
        one.said
    );
}

#[test]
fn a_merge_without_a_url_is_said_as_an_if() {
    let mut tale = Tale::new();
    let id = tale.task(1, "Ship the export");
    tale.by_branch(id, RecordStage::Open);

    let one = said_by(&tale, &seen(Did::Merged), None).unwrap();

    assert!(
        one.said
            .starts_with("If the pull request of `feat/x` was merged, record it as merged")
    );
    assert_eq!(one.key, None);
}

#[test]
fn arming_a_merge_on_a_recorded_pull_request_says_nothing() {
    let (tale, _) = a_task_with_a_record(RecordStage::Open);

    let one = said_by(&tale, &with_url(Did::Armed), None).unwrap();

    assert_eq!(one.said, "");
    assert!(!one.asks);
}

#[test]
fn a_record_already_merged_is_never_matched() {
    let (tale, id) = a_task_with_a_record(RecordStage::Merged);

    assert_eq!(said_by(&tale, &with_url(Did::Merged), None), None);
    assert!(said_by(&tale, &with_url(Did::Merged), Some(id)).is_some());
}

#[test]
fn a_record_is_found_by_its_url_even_when_the_branch_differs() {
    let (tale, _) = a_task_with_a_record(RecordStage::Open);
    let seen = Seen {
        branch: Some("other".into()),
        repo: None,
        ..with_url(Did::Merged)
    };

    assert!(said_by(&tale, &seen, None).is_some());
}

#[test]
fn a_record_is_found_by_repo_and_branch_only_when_both_are_known() {
    let (tale, _) = a_task_with_a_record(RecordStage::Open);
    let wrong_branch = Seen {
        branch: Some("other".into()),
        ..seen(Did::Merged)
    };
    let no_branch = Seen {
        branch: None,
        ..seen(Did::Merged)
    };
    let no_repo = Seen {
        repo: None,
        ..seen(Did::Merged)
    };

    assert_eq!(said_by(&tale, &wrong_branch, None), None);
    assert_eq!(said_by(&tale, &no_branch, None), None);
    assert_eq!(said_by(&tale, &no_repo, None), None);
    assert!(said_by(&tale, &seen(Did::Merged), None).is_some());
}

#[test]
fn a_hidden_task_is_never_matched() {
    let (mut tale, id) = a_task_with_a_record(RecordStage::Open);
    tale.hidden(id);

    assert_eq!(said_by(&tale, &with_url(Did::Merged), None), None);
}

#[test]
fn an_open_task_is_preferred_over_a_closed_one_with_the_same_record() {
    let mut tale = Tale::new();
    let closed = tale.task(1, "Old one");
    tale.with_url(closed, RecordStage::Open);
    tale.closed(closed);
    let open = tale.task(2, "New one");
    tale.with_url(open, RecordStage::Open);

    let one = said_by(&tale, &with_url(Did::Merged), None).unwrap();

    assert!(one.said.contains("\"New one\""));
}

#[test]
fn between_two_open_tasks_the_newest_record_wins() {
    let mut tale = Tale::new();
    let first = tale.task(1, "First one");
    tale.with_url(first, RecordStage::Open);
    let second = tale.task(2, "Second one");
    tale.with_url(second, RecordStage::Open);

    let one = said_by(&tale, &with_url(Did::Merged), None).unwrap();

    assert!(one.said.contains("\"Second one\""));
}

#[test]
fn a_closed_task_only_hears_of_a_merge_with_the_url_and_no_tail() {
    let (mut tale, id) = a_task_with_a_record(RecordStage::Open);
    tale.closed(id);

    let one = said_by(&tale, &with_url(Did::Merged), None).unwrap();

    assert_eq!(one.tail, Tail::None);
    assert_eq!(one.key, Some(format!("merged {URL}")));
    assert!(
        one.said
            .contains(&format!("`record` (`url` {URL}, `stage: \"merged\"`)"))
    );
    assert!(!one.said.contains("`step`") && !one.said.contains("`kind`"));
    for did in [Did::Pushed, Did::Opened, Did::Armed] {
        assert_eq!(said_by(&tale, &with_url(did), None), None, "{did:?}");
    }
}

#[test]
fn a_closed_task_with_a_record_without_a_url_is_taught_by_ref() {
    let mut tale = Tale::new();
    let id = tale.task(1, "Ship the export");
    let record = tale.by_branch(id, RecordStage::Open);
    tale.closed(id);
    let state = tale.state();
    let by = Refs::of(&state.tasks[&id]).of_id(record);

    let one = said_by(&tale, &seen(Did::Merged), None).unwrap();

    assert!(
        one.said
            .starts_with("If the pull request of `feat/x` was merged, record it as merged")
    );
    assert!(
        one.said
            .contains(&format!("`record` (`ref` {by}, `stage: \"merged\"`)")),
        "{}",
        one.said
    );
    assert_eq!(one.tail, Tail::None);
}

#[test]
fn a_task_said_done_takes_no_tail() {
    let (mut tale, id) = a_task_with_a_record(RecordStage::Open);
    tale.resolved(id);

    let one = said_by(&tale, &with_url(Did::Merged), None).unwrap();

    assert_eq!(one.tail, Tail::None);
}

#[test]
fn an_unrecorded_push_of_a_branch_teaches_the_branch_record() {
    let mut tale = Tale::new();
    let id = tale.task(1, "Ship the export");

    let one = said_by(&tale, &seen(Did::Pushed), Some(id)).unwrap();

    assert!(one.asks);
    assert!(one.said.starts_with(&format!(
        "You pushed `feat/x` at `{COMMIT}`. If it has no pull request yet"
    )));
    assert!(one.said.contains(&format!(
        "`kind: \"pr\"`, `stage: \"open\"`, `repo` {REPO}, `branch` feat/x, `commit` {COMMIT}"
    )));
    assert!(
        one.said
            .contains("the last written from this session is \"Ship the export\"")
    );
    assert!(matches!(one.tail, Tail::Leave(..)));
}

#[test]
fn an_unrecorded_push_of_the_main_line_or_without_facts_only_says_it_pushed() {
    let mut tale = Tale::new();
    let id = tale.task(1, "Ship the export");
    let main = Seen {
        main_line: true,
        branch: Some("main".into()),
        ..seen(Did::Pushed)
    };
    let bare = Seen {
        repo: None,
        branch: None,
        commit: None,
        ..seen(Did::Pushed)
    };

    let one = said_by(&tale, &main, Some(id)).unwrap();
    let two = said_by(&tale, &bare, Some(id)).unwrap();

    assert_eq!((one.said.as_str(), one.asks), ("You pushed `main`.", false));
    assert_eq!((two.said.as_str(), two.asks), ("You pushed.", false));
}

#[test]
fn an_unrecorded_opened_pull_request_teaches_the_record() {
    let mut tale = Tale::new();
    let id = tale.task(1, "Ship the export");

    let one = said_by(&tale, &with_url(Did::Opened), Some(id)).unwrap();

    assert_eq!(one.key, Some(format!("opened {URL}")));
    assert!(!one.recorded);
    assert!(
        one.said
            .contains("`kind: \"pr\"`, `stage: \"open\"`, `url`, `branch`, `commit`")
    );
    let without = said_by(&tale, &seen(Did::Opened), Some(id)).unwrap();
    assert!(
        without
            .said
            .starts_with("If a pull request was opened from `feat/x`")
    );
    assert_eq!(without.key, None);
}

#[test]
fn an_unrecorded_merge_teaches_the_merged_record_with_or_without_a_url() {
    let mut tale = Tale::new();
    let id = tale.task(1, "Ship the export");

    let one = said_by(&tale, &with_url(Did::Merged), Some(id)).unwrap();
    let two = said_by(&tale, &seen(Did::Merged), Some(id)).unwrap();

    assert!(
        one.said
            .starts_with(&format!("You merged the pull request {URL}."))
    );
    assert!(
        one.said
            .contains("`record` (`kind: \"pr\"`, `url`, `stage: \"merged\"`, `title`)")
    );
    assert_eq!(one.key, Some(format!("merged {URL}")));
    assert!(
        two.said
            .starts_with("If the pull request of `feat/x` was merged")
    );
    assert_eq!(two.key, None);
}

#[test]
fn an_unrecorded_armed_merge_says_it_may_not_be_merged_yet() {
    let mut tale = Tale::new();
    let id = tale.task(1, "Ship the export");

    let one = said_by(&tale, &with_url(Did::Armed), Some(id)).unwrap();
    let two = said_by(&tale, &seen(Did::Armed), Some(id)).unwrap();

    assert!(one.said.starts_with(&format!(
        "You asked to merge {URL} once its checks pass; it may not be merged yet."
    )));
    assert!(
        one.said
            .contains("`kind: \"pr\"`, `stage: \"open\"`, `url`")
    );
    assert_eq!(one.key, Some(format!("armed {URL}")));
    assert!(
        two.said
            .starts_with("If you asked to merge the pull request of `feat/x`")
    );
}

#[test]
fn a_merge_or_an_armed_merge_with_no_url_and_no_branch_still_reads_as_a_sentence() {
    let mut tale = Tale::new();
    let id = tale.task(1, "Ship the export");
    let bare = |did| Seen {
        branch: None,
        commit: None,
        ..seen(did)
    };

    let merged = said_by(&tale, &bare(Did::Merged), Some(id)).unwrap();
    let armed = said_by(&tale, &bare(Did::Armed), Some(id)).unwrap();

    assert!(
        merged
            .said
            .starts_with("If the pull request was merged, record it as merged"),
        "{}",
        merged.said
    );
    assert!(
        armed
            .said
            .starts_with("If you asked to merge the pull request once its checks pass"),
        "{}",
        armed.said
    );
    for one in [merged, armed] {
        assert!(!one.said.contains("of was"), "{}", one.said);
        assert!(!one.said.contains("of once"), "{}", one.said);
    }
}

#[test]
fn a_task_touched_last_but_closed_only_hears_a_push_and_with_the_unknown_tail() {
    let mut tale = Tale::new();
    let id = tale.task(1, "Ship the export");
    tale.closed(id);

    let one = said_by(&tale, &seen(Did::Pushed), Some(id)).unwrap();

    assert_eq!(one.said, "You pushed `feat/x`.");
    assert_eq!(one.tail, Tail::Unknown);
    for did in [Did::Opened, Did::Merged, Did::Armed] {
        assert_eq!(said_by(&tale, &with_url(did), Some(id)), None, "{did:?}");
    }
}

fn plain(said: &str, tail: Tail, asks: bool) -> Notice {
    Notice {
        did: Did::Pushed,
        said: said.into(),
        tail,
        key: None,
        branch: None,
        recorded: false,
        asks,
    }
}

#[test]
fn several_notices_are_joined_and_one_tail_names_each_task_once() {
    let one = TaskId::from_parts(1, 1);
    let two = TaskId::from_parts(2, 2);
    let a = plain("A.", Tail::Leave(one, "\"One\"".into()), true);
    let b = plain("B.", Tail::Leave(one, "\"One\"".into()), true);
    let c = plain("C.", Tail::Leave(two, "\"Two\"".into()), true);

    let said = told_together(&[&a, &b, &c], true, false).unwrap();

    assert!(said.starts_with("A. B. C. Then leave \"One\" and \"Two\" "));
    assert_eq!(said.matches(left_whole!()).count(), 1);
    assert_eq!(said.matches("Then leave").count(), 1);
    assert!(said.ends_with("do not wait for the merge."));
}

#[test]
fn three_tasks_are_listed_with_commas_and_an_and() {
    let all: Vec<Notice> = (1..=3)
        .map(|n| {
            plain(
                "X.",
                Tail::Leave(TaskId::from_parts(n, n as u128), format!("\"T{n}\"")),
                true,
            )
        })
        .collect();
    let refs: Vec<&Notice> = all.iter().collect();

    let said = told_together(&refs, true, false).unwrap();

    assert!(
        said.contains("Then leave \"T1\", \"T2\" and \"T3\" "),
        "{said}"
    );
}

#[test]
fn an_untailed_message_leaves_the_tail_out() {
    let a = plain(
        "A.",
        Tail::Leave(TaskId::from_parts(1, 1), "\"One\"".into()),
        true,
    );

    let said = told_together(&[&a], false, false).unwrap();

    assert_eq!(said, "A.");
}

#[test]
fn an_unknown_tail_says_if_it_was_a_step_of_a_tisty_task() {
    let a = plain("You pushed.", Tail::Unknown, false);

    let said = told_together(&[&a], true, false).unwrap();

    assert!(said.starts_with("You pushed. If it was a step of a Tisty task, leave it "));
    assert_eq!(said.matches(left_whole!()).count(), 1);
}

#[test]
fn notices_that_ask_for_nothing_say_nothing() {
    let a = plain("You pushed.", Tail::None, false);

    assert_eq!(told_together(&[&a], true, false), None);
    assert_eq!(told_together(&[&a], false, false), None);
}

#[test]
fn a_notice_with_nothing_to_say_is_left_out() {
    let a = plain(
        "",
        Tail::Leave(TaskId::from_parts(1, 1), "\"One\"".into()),
        true,
    );
    let b = plain("B.", Tail::None, true);

    assert_eq!(told_together(&[&a, &b], true, false).unwrap(), "B.");
    assert_eq!(told_together(&[&a], true, false), None);
    assert_eq!(told_together(&[], true, false), None);
}

#[test]
fn a_hand_back_carries_the_turn_left_unwritten_instead_of_the_tail() {
    let a = plain(
        "A.",
        Tail::Leave(TaskId::from_parts(1, 1), "\"One\"".into()),
        true,
    );

    let said = told_together(&[&a], true, true).unwrap();

    assert_eq!(said, format!("A. {}", crate::mcp::TURN_LEFT_UNWRITTEN));
    assert!(!said.contains("Then leave"));
    assert_eq!(said.matches(left_whole!()).count(), 1);
}

#[test]
fn one_pull_request_has_one_key_however_its_address_is_written() {
    let mut tale = Tale::new();
    let id = tale.task(1, "Ship the export");
    tale.by_branch(id, RecordStage::Open);
    let printed = Seen {
        url: Some("https://github.com/Owner/Repo/pull/7/".into()),
        ..seen(Did::Opened)
    };

    let shouted = said_by(&tale, &printed, None).unwrap();
    let built = said_by(&tale, &with_url(Did::Opened), None).unwrap();

    assert_eq!(shouted.key, built.key);
}

#[test]
fn a_pull_request_already_recorded_is_not_asked_again_when_its_address_differs_in_case() {
    let (tale, _) = a_task_with_a_record(RecordStage::Open);
    let printed = Seen {
        url: Some("https://github.com/OWNER/repo/pull/7".into()),
        ..seen(Did::Opened)
    };

    let one = said_by(&tale, &printed, None).unwrap();

    assert!(one.said.is_empty());
}

fn did(one: Did) -> Notice {
    Notice {
        did: one,
        ..plain(
            "A.",
            Tail::Leave(TaskId::from_parts(1, 1), "\"One\"".into()),
            true,
        )
    }
}

#[test]
fn a_tail_after_only_merges_no_longer_says_to_wait_for_the_merge() {
    let merged = did(Did::Merged);
    let again = did(Did::Merged);

    let said = told_together(&[&merged, &again], true, false).unwrap();

    assert!(said.contains("Then leave \"One\" "), "{said}");
    assert!(said.contains("call `task_resolve`"), "{said}");
    assert!(!said.contains("do not wait for the merge"), "{said}");
}

#[test]
fn a_tail_after_a_merge_and_anything_else_still_says_not_to_wait() {
    let merged = did(Did::Merged);
    let pushed = did(Did::Pushed);

    let said = told_together(&[&merged, &pushed], true, false).unwrap();

    assert!(said.ends_with("do not wait for the merge."), "{said}");
}

#[test]
fn an_unknown_tail_after_only_a_merge_drops_the_wait_too() {
    let merged = Notice {
        tail: Tail::Unknown,
        ..did(Did::Merged)
    };

    let said = told_together(&[&merged], true, false).unwrap();

    assert!(said.contains("If it was a step of a Tisty task"), "{said}");
    assert!(!said.contains("do not wait for the merge"), "{said}");
}

#[test]
fn a_publish_after_only_reading_a_task_names_it_as_the_one_read() {
    let mut tale = Tale::new();
    let id = tale.task(1, "Ship the export");
    let state = tale.state();

    let one = notice(&state, &with_url(Did::Opened), state.tasks.get(&id), false).unwrap();

    assert!(
        one.said
            .contains("the last read from this session is \"Ship the export\""),
        "{}",
        one.said
    );
    assert!(!one.said.contains("the last written"), "{}", one.said);
    assert_eq!(one.tail, Tail::Unknown);
}

#[test]
fn a_task_written_wins_over_one_only_read() {
    let mut tale = Tale::new();
    let wrote = tale.task(1, "Ship the export");
    let read = tale.task(2, "Read for a quote");
    let state = tale.state();
    let (wrote_id, read_id) = (wrote.to_string(), read.to_string());

    let both = chosen(&state, Some(&wrote_id), Some(&read_id));
    let only_read = chosen(&state, None, Some(&read_id));

    assert_eq!((both.0.map(|task| task.id), both.1), (Some(wrote), true));
    assert_eq!(
        (only_read.0.map(|task| task.id), only_read.1),
        (Some(read), false)
    );
    assert!(chosen(&state, None, None).0.is_none());
}
