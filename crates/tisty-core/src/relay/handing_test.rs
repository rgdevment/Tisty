use super::*;
use crate::applying::Named;
use crate::event::DeviceId;
use crate::model::{Kept, List, LogEntry, Step, Task, TaskId};
use ulid::Ulid;

fn id(name: &str) -> DeviceId {
    DeviceId(name.into())
}

fn at(second: i64) -> jiff::Timestamp {
    jiff::Timestamp::from_second(1_760_000_000 + second).unwrap()
}

struct World {
    _room: tempfile::TempDir,
    paths: Paths,
    state: State,
    task: TaskId,
    machine: DeviceId,
    agent: DeviceId,
}

fn world() -> World {
    let room = tempfile::tempdir().unwrap();
    let paths = Paths::new(room.path().join("data"), room.path().join("config"));
    std::fs::create_dir_all(paths.docs()).unwrap();
    let mut state = State::default();
    state.assistants.insert(id("agent_here"));
    state.assistants.insert(id("agent_far"));
    state.hosts.insert(id("agent_here"), id("pc_here"));
    state.hosts.insert(id("agent_far"), id("pc_far"));
    state.devices.insert(id("pc_here"));
    state.devices.insert(id("pc_far"));
    state.named.insert(
        id("pc_far"),
        Named {
            name: "Studio".into(),
            os: None,
        },
    );
    state.named.insert(
        id("pc_here"),
        Named {
            name: "Desk".into(),
            os: None,
        },
    );
    let list = Ulid::generate();
    state.lists.insert(list, List::new(list, "Launch", "a0"));
    let task = TaskId::generate();
    let mut one = Task::new(task, "Ship the relay", "a0");
    one.list = Some(list);
    state.tasks.insert(task, one);
    World {
        _room: room,
        paths,
        state,
        task,
        machine: id("pc_here"),
        agent: id("agent_here"),
    }
}

impl World {
    fn here(&self) -> Here<'_> {
        Here {
            agent: Some(&self.agent),
            machine: Some(&self.machine),
        }
    }

    fn left(&self, by: &str, via: Option<&str>) -> Left {
        Left {
            task: self.task,
            at: at(500),
            via: via.map(str::to_string),
            by: id(by),
        }
    }

    fn page(&mut self, state_words: &str) {
        let doc = Ulid::generate();
        let kept: Kept = serde_json::from_value(serde_json::json!({
            "id": doc.to_string(),
            "file": "dev_a-1",
            "order": "a0",
            "task_of": self.task.to_string(),
        }))
        .unwrap();
        self.state.docs.insert(doc, kept);
        std::fs::write(
            self.paths.docs().join("dev_a-1.md"),
            format!("## Steps\n\n## State\n\n{state_words}\n\n## Notes\n"),
        )
        .unwrap();
        let task = self.state.tasks.get_mut(&self.task).unwrap();
        task.stated_at = Some(at(100));
        task.stated_by = Some(id("agent_far"));
    }

    fn steps(&mut self, texts: &[&str], done: usize) {
        let task = self.state.tasks.get_mut(&self.task).unwrap();
        task.steps = texts
            .iter()
            .enumerate()
            .map(|(n, text)| Step {
                dropped: None,
                paged: false,
                id: Ulid::generate(),
                text: (*text).into(),
                done: n < done,
                order: format!("a{n:03}"),
                by_agent: false,
                said: false,
            })
            .collect();
        task.volume.steps = texts.len();
        task.volume.steps_done = done;
    }

    fn note(&mut self, second: i64, body: &str, replaces: Option<Ulid>) -> Ulid {
        let entry = Ulid::generate();
        self.state
            .tasks
            .get_mut(&self.task)
            .unwrap()
            .log
            .push(LogEntry {
                step: None,
                id: entry,
                at: at(second),
                tz: None,
                body: body.into(),
                by: Some(id("agent_far")),
                via: None,
                replaces,
            });
        entry
    }

    fn handed(&self, by: &str, via: Option<&str>) -> String {
        handed(&self.paths, &self.state, self.here(), &self.left(by, via)).unwrap()
    }

    fn make_stale(&mut self) {
        self.state.tasks.get_mut(&self.task).unwrap().steps_moved_at = Some(at(300));
    }
}

fn dated(text: &str) -> bool {
    let bytes = text.as_bytes();
    let shape = b"dddd-dd-dd dd:dd +dd:dd";
    let sign = |at: usize| bytes[at] == b'+' || bytes[at] == b'-';
    bytes.len() >= shape.len()
        && shape.iter().enumerate().all(|(at, one)| match one {
            b'd' => bytes[at].is_ascii_digit(),
            b'+' => sign(at),
            other => bytes[at] == *other,
        })
}

fn after<'a>(text: &'a str, marker: &str) -> &'a str {
    let at = text
        .find(marker)
        .unwrap_or_else(|| panic!("{marker:?} missing from {text}"));
    &text[at + marker.len()..]
}

#[test]
fn the_block_carries_title_list_steps_client_computer_and_link() {
    let mut world = world();
    world.steps(&["Write tests", "Open the PR", "Merge it"], 1);
    world.page("Tests are written.\nThe PR is next.");
    world.note(200, "Waiting on review.", None);

    let said = world.handed("agent_far", Some("claude-code"));

    assert!(said.starts_with(OPENING), "{said}");
    assert!(
        said.contains("Task: \"Ship the relay\" in Launch, 1 of 3 steps ticked."),
        "{said}"
    );
    assert!(said.contains(" by Claude Code on Studio."), "{said}");
    assert!(said.contains("State, as the last agent left it (written "));
    assert!(
        said.contains("Tests are written.\nThe PR is next."),
        "{said}"
    );
    assert!(
        said.contains("Steps left:\n- Open the PR\n- Merge it"),
        "{said}"
    );
    assert!(!said.contains("- Write tests"), "{said}");
    assert!(said.contains("Last note ("), "{said}");
    assert!(said.contains("Waiting on review."), "{said}");
    assert!(said.contains("Git: not known to Tisty."), "{said}");
    let link = crate::address::of_task(&world.task.to_string());
    assert!(said.contains(&link), "{said}");
    assert!(said.trim_end().ends_with("workspace_read."), "{said}");
    assert!(!said.contains("No state written."), "{said}");
}

#[test]
fn hours_carry_the_date_and_the_offset() {
    let mut world = world();
    world.page("Where it stands.");
    world.note(200, "A note.", None);

    let said = world.handed("agent_far", None);

    for marker in ["Last written ", "(written ", "Last note ("] {
        let hour = after(&said, marker);
        assert!(dated(hour), "{marker:?} -> {hour}");
    }
}

#[test]
fn a_task_with_no_steps_says_no_count_and_none_left() {
    let world = world();

    let said = world.handed("agent_far", None);

    assert!(
        said.contains("Task: \"Ship the relay\" in Launch. Last written "),
        "{said}"
    );
    assert!(!said.contains("steps ticked"), "{said}");
    assert!(!said.contains("Steps left:"), "{said}");
    assert!(!said.contains(" by "), "{said}");
}

#[test]
fn without_a_state_it_says_so_and_has_no_state_heading() {
    let mut world = world();
    world.steps(&["Only step"], 0);

    let said = world.handed("agent_far", None);

    assert!(said.contains("No state written."), "{said}");
    assert!(!said.contains("State, as the last agent left it"), "{said}");
    assert!(said.contains("Git: not known to Tisty."), "{said}");
}

#[test]
fn a_task_that_is_not_there_hands_nothing() {
    let world = world();
    let missing = Left {
        task: TaskId::generate(),
        at: at(1),
        via: None,
        by: id("agent_far"),
    };

    assert_eq!(
        handed(&world.paths, &world.state, world.here(), &missing),
        None
    );
}

#[test]
fn the_computer_is_named_here_other_or_unknown() {
    let mut world = world();

    let far = world.handed("agent_far", None);
    let here = world.handed("agent_here", None);
    world.state.hosts.insert(id("agent_lost"), id("pc_nowhere"));
    world.state.assistants.insert(id("agent_lost"));
    let lost = world.handed("agent_lost", None);

    assert!(far.contains(" on Studio."), "{far}");
    assert!(here.contains(" on Desk."), "{here}");
    assert!(lost.contains(" on another computer."), "{lost}");
}

#[test]
fn an_unnamed_machine_here_is_the_computer_this_was_copied_on() {
    let mut world = world();
    world.state.named.remove(&id("pc_here"));

    let said = world.handed("agent_here", None);

    assert!(
        said.contains(" on the computer this was copied on."),
        "{said}"
    );
}

#[test]
fn more_than_five_steps_say_how_many_more_and_each_is_clipped() {
    let mut world = world();
    let long = "x".repeat(300);
    let texts: Vec<String> = (1..=9).map(|n| format!("Step {n} {long}")).collect();
    let refs: Vec<&str> = texts.iter().map(String::as_str).collect();
    world.steps(&refs, 1);

    let said = world.handed("agent_far", None);

    let lines: Vec<&str> = after(&said, "Steps left:\n")
        .lines()
        .take_while(|one| one.starts_with("- "))
        .collect();
    assert_eq!(lines.len(), 6, "{lines:?}");
    assert_eq!(lines[5], "- and 3 more");
    assert!(lines[0].starts_with("- Step 2 "));
    for line in &lines[..5] {
        assert!(
            line.chars().count() <= 2 + 160,
            "{} {line}",
            line.chars().count()
        );
        assert!(line.ends_with('…'), "{line}");
    }
}

#[test]
fn exactly_five_steps_left_add_no_more_line() {
    let mut world = world();
    world.steps(&["a", "b", "c", "d", "e"], 0);

    let said = world.handed("agent_far", None);

    assert!(!said.contains("more"), "{said}");
    assert!(said.contains("- e"), "{said}");
}

#[test]
fn steps_said_done_by_an_agent_and_empty_steps_are_not_left() {
    let mut world = world();
    world.steps(&["ticked", "said", "  ", "open"], 1);
    world.state.tasks.get_mut(&world.task).unwrap().steps[1].said = true;

    let said = world.handed("agent_far", None);

    assert!(said.contains("Steps left:\n- open"), "{said}");
    assert!(!said.contains("- ticked"), "{said}");
    assert!(!said.contains("- said"), "{said}");
}

#[test]
fn the_last_note_is_the_newest_that_nothing_replaced() {
    let mut world = world();
    world.note(100, "first note", None);
    let middle = world.note(200, "middle note", None);
    world.note(300, "middle note, corrected", Some(middle));
    let newest = world.note(400, "newest note, before correction", None);
    world.note(350, "   ", None);
    world.note(450, "newest note, corrected", Some(newest));

    let said = world.handed("agent_far", None);

    assert!(said.contains("newest note, corrected"), "{said}");
    assert!(!said.contains("before correction"), "{said}");
    assert!(!said.contains("first note"), "{said}");
}

#[test]
fn the_last_note_is_cut_to_four_hundred_characters() {
    let mut world = world();
    world.note(100, &"n".repeat(900), None);

    let said = world.handed("agent_far", None);

    let body = after(&said, "):\n").lines().next().unwrap();
    assert_eq!(body.chars().count(), 400, "{body}");
    assert!(body.ends_with('…'));
}

#[test]
fn the_state_is_cut_to_twelve_hundred_characters() {
    let mut world = world();
    world.page(&"s".repeat(2_500));

    let said = world.handed("agent_far", None);

    let body = after(&said, "):\n").lines().next().unwrap();
    assert_eq!(body.chars().count(), 1_200, "{}", body.len());
    assert!(body.ends_with('…'));
}

#[test]
fn a_secret_and_an_address_in_every_part_are_masked() {
    let mut world = world();
    world.steps(&["Log in with password: hunter2xyz then continue"], 0);
    world.page("The key is client_secret=sk_live_abcdefgh12345678 and mail ana@example.com.");
    world.note(200, "Ask bob@example.org, token: topsecretvalue99", None);

    let said = world.handed("agent_far", None);

    for secret in [
        "hunter2xyz",
        "sk_live_abcdefgh12345678",
        "ana@example.com",
        "bob@example.org",
        "topsecretvalue99",
    ] {
        assert!(!said.contains(secret), "{secret} leaked: {said}");
    }
    assert!(said.contains("Log in with"), "{said}");
    assert!(said.contains("then continue"), "{said}");
}

#[test]
fn a_link_to_a_hidden_task_is_never_named_but_a_visible_one_is() {
    let mut world = world();
    let hidden = TaskId::generate();
    let mut secret = Task::new(hidden, "Surprise party", "a1");
    secret.hidden = true;
    world.state.tasks.insert(hidden, secret);
    let seen = TaskId::generate();
    world
        .state
        .tasks
        .insert(seen, Task::new(seen, "Pay rent", "a2"));
    world.note(
        200,
        &format!("See [Surprise party](tisty:task/{hidden}) and [Pay rent](tisty:task/{seen})."),
        None,
    );

    let said = world.handed("agent_far", None);

    assert!(!said.contains("Surprise party"), "{said}");
    assert!(said.contains("a task out of sight"), "{said}");
    assert!(said.contains("Pay rent"), "{said}");
}

#[test]
fn a_title_and_a_list_name_that_hide_a_task_or_a_secret_are_masked_too() {
    let mut world = world();
    let hidden = TaskId::generate();
    let mut secret = Task::new(hidden, "Hidden", "a1");
    secret.hidden = true;
    world.state.tasks.insert(hidden, secret);
    world.state.tasks.get_mut(&world.task).unwrap().title =
        format!("Do [Hidden](tisty:task/{hidden}) with password: hunter2xyz");

    let said = world.handed("agent_far", None);

    assert!(!said.contains("hunter2xyz"), "{said}");
    assert!(said.contains("a task out of sight"), "{said}");
}

fn heavy(world: &mut World, title: usize) {
    world.state.tasks.get_mut(&world.task).unwrap().title = "T".repeat(title);
    let long = "p".repeat(400);
    let texts: Vec<String> = (1..=8).map(|n| format!("S{n} {long}")).collect();
    let refs: Vec<&str> = texts.iter().map(String::as_str).collect();
    world.steps(&refs, 0);
    world.page(&"S".repeat(2_000));
    world.note(200, &"N".repeat(900), None);
}

#[test]
fn the_block_never_goes_past_three_thousand_characters() {
    for title in [10, 800, 1_400, 2_500, 6_000] {
        let mut world = world();
        heavy(&mut world, title);
        for stale in [false, true] {
            if stale {
                world.make_stale();
            }

            let said = world.handed("agent_far", Some("claude-code"));

            assert!(
                said.chars().count() <= HANDED_AT_MOST,
                "title {title} stale {stale}: {}",
                said.chars().count()
            );
        }
    }
}

#[test]
fn a_block_that_fits_keeps_everything_whole() {
    let mut world = world();
    world.steps(&["one", "two"], 0);
    world.page("Short state.");
    world.note(200, "Short note.", None);

    let said = world.handed("agent_far", None);

    assert!(said.chars().count() < HANDED_AT_MOST);
    assert!(said.contains("Short state."));
    assert!(said.contains("Short note."));
    assert!(said.contains("- one\n- two"));
    assert!(!said.contains('…'), "{said}");
}

fn maxed() -> World {
    let mut world = world();
    let list = *world.state.lists.keys().next().unwrap();
    world.state.lists.get_mut(&list).unwrap().name = "L".repeat(200);
    world.state.tasks.get_mut(&world.task).unwrap().title = "T".repeat(200);
    let long = "p".repeat(300);
    let texts: Vec<String> = (1..=5).map(|n| format!("S{n} {long}")).collect();
    let refs: Vec<&str> = texts.iter().map(String::as_str).collect();
    world.steps(&refs, 0);
    world.page(&"S".repeat(1_200));
    world.note(200, &"N".repeat(400), None);
    world
}

#[test]
fn a_fresh_state_loses_the_note_first_and_keeps_state_and_steps() {
    let world = maxed();
    assert!(!crate::relay::stale(
        &world.state,
        &world.state.tasks[&world.task]
    ));

    let said = world.handed("agent_far", None);

    assert!(said.chars().count() <= HANDED_AT_MOST);
    assert!(said.contains(&"S".repeat(1_200)), "state lost");
    for n in 1..=5 {
        assert!(said.contains(&format!("- S{n} ")), "step {n} lost");
    }
    assert!(!said.contains(&"N".repeat(400)), "note was kept whole");
    assert!(said.contains("Git: not known to Tisty."));
}

#[test]
fn an_old_state_loses_itself_first_and_keeps_the_note() {
    let mut world = maxed();
    world.make_stale();
    assert!(crate::relay::stale(
        &world.state,
        &world.state.tasks[&world.task]
    ));

    let said = world.handed("agent_far", None);

    assert!(said.contains("older than its steps or notes"), "{said}");
    assert!(said.contains(&"N".repeat(399)), "note lost: {said}");
    for n in 1..=5 {
        assert!(said.contains(&format!("- S{n} ")), "step {n} lost");
    }
    assert!(!said.contains(&"S".repeat(1_200)), "state kept whole");
    assert!(said.chars().count() <= HANDED_AT_MOST);
}

#[test]
fn a_stale_state_says_so_in_its_heading_and_a_fresh_one_does_not() {
    let mut world = world();
    world.page("Where it stands.");
    let fresh = world.handed("agent_far", None);
    world.make_stale();
    let old = world.handed("agent_far", None);

    assert!(!fresh.contains("older than its steps or notes"), "{fresh}");
    assert!(old.contains("older than its steps or notes"), "{old}");
}

#[test]
fn clipping_counts_characters_not_bytes_and_leaves_short_text_alone() {
    assert_eq!(clipped("short", 10), "short");
    assert_eq!(clipped("exact", 5), "exact");
    assert_eq!(clipped("abcdefgh", 5), "abcd…");
    assert_eq!(clipped("abc   defgh", 7), "abc…");
    let accents = "ñ".repeat(20);
    let cut = clipped(&accents, 10);
    assert_eq!(cut.chars().count(), 10);
    assert!(cut.ends_with('…'));
    assert_eq!(clipped("", 3), "");
}

#[test]
fn a_huge_title_and_list_name_are_cut_to_two_hundred_and_the_fixed_lines_stay() {
    let mut world = world();
    let list = *world.state.lists.keys().next().unwrap();
    world.state.lists.get_mut(&list).unwrap().name = "L".repeat(3_000);
    world.state.tasks.get_mut(&world.task).unwrap().title = "T".repeat(3_000);
    world.page(&"S".repeat(2_000));
    world.note(200, &"N".repeat(900), None);

    let said = world.handed("agent_far", None);

    assert!(said.chars().count() <= HANDED_AT_MOST);
    assert!(said.contains("Git: not known to Tisty."), "{said}");
    let link = crate::address::of_task(&world.task.to_string());
    assert!(said.contains(&link), "{said}");
    assert!(said.trim_end().ends_with("workspace_read."), "{said}");
    assert!(!said.contains(&"T".repeat(201)), "title not cut");
    assert!(!said.contains(&"L".repeat(201)), "list not cut");
    assert!(said.contains(&format!("{}…", "T".repeat(199))), "{said}");
    assert!(said.contains(&format!("{}…", "L".repeat(199))), "{said}");
}

fn minutes_ago(minutes: i64) -> jiff::Timestamp {
    jiff::Timestamp::now() - jiff::SignedDuration::from_mins(minutes)
}

fn recording(
    world: &World,
    task: Option<String>,
    git: Option<(&str, &str)>,
) -> crate::relay::record::Local {
    let last = minutes_ago(5);
    let mut one = crate::relay::record::Local::fresh("/work", last);
    one.origin = Some("github.com/a/b".into());
    one.client = Some("claude-code".into());
    one.task = task.or_else(|| Some(world.task.to_string()));
    one.git = Some(crate::relay::record::Git {
        branch: git
            .map(|(branch, _)| branch.to_string())
            .filter(|b| !b.is_empty()),
        commit: git
            .map(|(_, commit)| commit.to_string())
            .filter(|c| !c.is_empty()),
        uncommitted: 0,
        ahead: 0,
        behind: 0,
        upstream: Upstream::Set,
    });
    one.checked = Some(minutes_ago(4));
    one.ended = Some(last);
    one
}

fn kept_for(world: &World, local: &crate::relay::record::Local) {
    std::fs::create_dir_all(world._room.path().join("config")).unwrap();
    std::fs::write(
        world.paths.config_file(),
        format!(
            "device_id = \"pc_here\"\n[relay]\nsince = \"{}\"\nsends = [\"github.com/a/b\"]\n",
            minutes_ago(600)
        ),
    )
    .unwrap();
    assert!(crate::relay::record::keep(world.paths.cache(), "s1", local));
}

fn git_line_of(said: &str) -> String {
    said.lines()
        .find(|line| line.starts_with("Git:"))
        .unwrap_or_else(|| panic!("no Git line in {said}"))
        .to_string()
}

#[test]
fn without_a_record_the_git_line_is_the_fixed_one() {
    let world = world();
    let said = world.handed("agent_far", None);
    assert_eq!(git_line_of(&said), "Git: not known to Tisty.");
    assert!(!said.contains("did not reach its end"), "{said}");
}

#[test]
fn a_record_of_another_task_leaves_the_fixed_line() {
    let world = world();
    let other = TaskId::generate().to_string();
    let local = recording(&world, Some(other), Some(("feat/x", "a1b2c3d")));
    kept_for(&world, &local);
    let said = world.handed("agent_far", None);
    assert_eq!(git_line_of(&said), "Git: not known to Tisty.");
}

#[test]
fn a_record_of_the_same_task_with_a_clean_set_upstream_says_nothing_to_push() {
    let world = world();
    let local = recording(&world, None, Some(("feat/x", "a1b2c3d")));
    kept_for(&world, &local);
    let said = world.handed("agent_far", None);
    assert_eq!(
        git_line_of(&said),
        format!(
            "Git: feat/x at a1b2c3d on Desk, nothing uncommitted, nothing to push; checked {}.",
            when(local.checked.unwrap())
        )
    );
    assert!(!said.contains("did not reach its end"), "{said}");
}

#[test]
fn the_upstream_states_are_none_gone_and_set() {
    let world = world();
    for (upstream, ahead, words) in [
        (Upstream::None, 0, "no upstream set"),
        (
            Upstream::None,
            1,
            "no upstream set, 1 commit not on the main branch",
        ),
        (
            Upstream::None,
            4,
            "no upstream set, 4 commits not on the main branch",
        ),
        (Upstream::Gone, 0, "its upstream is gone"),
        (
            Upstream::Gone,
            2,
            "its upstream is gone, 2 commits not on the main branch",
        ),
        (Upstream::Set, 0, "nothing to push"),
        (Upstream::Set, 1, "1 commit not pushed"),
        (Upstream::Set, 7, "7 commits not pushed"),
    ] {
        let mut local = recording(&world, None, Some(("feat/x", "a1b2c3d")));
        local.git.as_mut().unwrap().upstream = upstream;
        local.git.as_mut().unwrap().ahead = ahead;
        kept_for(&world, &local);
        let line = git_line_of(&world.handed("agent_far", None));
        assert!(line.contains(&format!(", {words}; checked ")), "{line}");
    }
}

#[test]
fn the_uncommitted_count_is_nothing_one_file_or_many() {
    let world = world();
    for (count, words) in [
        (0, "nothing uncommitted"),
        (1, "1 file uncommitted"),
        (12, "12 files uncommitted"),
    ] {
        let mut local = recording(&world, None, Some(("feat/x", "a1b2c3d")));
        local.git.as_mut().unwrap().uncommitted = count;
        kept_for(&world, &local);
        let line = git_line_of(&world.handed("agent_far", None));
        assert!(line.contains(&format!("on Desk, {words}, ")), "{line}");
    }
}

#[test]
fn an_open_turn_adds_the_line_about_the_last_turn() {
    let world = world();
    let mut local = recording(&world, None, Some(("feat/x", "a1b2c3d")));
    local.ended = None;
    kept_for(&world, &local);
    let said = world.handed("agent_far", None);
    let lines: Vec<&str> = said.lines().collect();
    let at = lines
        .iter()
        .position(|line| line.starts_with("Git:"))
        .unwrap();
    assert_eq!(
        lines[at + 1],
        format!(
            "The last turn there did not reach its end; last heard {}.",
            when(local.last)
        )
    );
}

#[test]
fn a_closed_turn_adds_no_line_about_the_last_turn() {
    let world = world();
    let local = recording(&world, None, Some(("feat/x", "a1b2c3d")));
    kept_for(&world, &local);
    assert!(!world.handed("agent_far", None).contains("did not reach"));
}

#[test]
fn a_record_without_a_branch_says_detached_and_without_a_commit_says_no_commits_yet() {
    let world = world();
    for (git, head) in [
        (("", "a1b2c3d"), "detached at a1b2c3d on Desk"),
        (("feat/x", ""), "feat/x, no commits yet on Desk"),
        (("", ""), "no commits yet on Desk"),
    ] {
        let local = recording(&world, None, Some(git));
        kept_for(&world, &local);
        let line = git_line_of(&world.handed("agent_far", None));
        assert!(line.starts_with(&format!("Git: {head}, ")), "{line}");
    }
}

#[test]
fn the_git_line_stays_inside_the_limit_and_the_link_stays_last() {
    let mut world = world();
    world.page(&"S".repeat(2_000));
    world.note(200, &"N".repeat(900), None);
    let mut local = recording(&world, None, Some(("feat/x", "a1b2c3d")));
    local.ended = None;
    kept_for(&world, &local);
    let said = world.handed("agent_far", None);
    assert!(said.chars().count() <= HANDED_AT_MOST);
    assert!(said.contains("Git: feat/x at a1b2c3d"), "{said}");
    assert!(said.trim_end().ends_with("workspace_read."), "{said}");
}
