#![cfg_attr(not(tisty_flag = "relay"), allow(dead_code))]
use super::*;
use tisty_core::Op;
use tisty_core::event::Event;
#[cfg(tisty_flag = "relay")]
use tisty_core::relay::Here;

fn lines(count: usize, long: usize) -> Vec<String> {
    let mut all = vec!["head".to_string(), "Your last open tasks here:".to_string()];
    all.extend((0..count).map(|n| format!("- {n} {}", "x".repeat(long))));
    all.push("tail".to_string());
    all
}

#[test]
fn what_fits_goes_out_whole() {
    let said = capped(lines(3, 10));
    assert!(said.starts_with("head\n"));
    assert!(said.ends_with("\ntail"));
    assert_eq!(said.lines().count(), 6);
}

#[test]
fn past_the_cap_whole_list_lines_go_from_the_last_up_and_the_frame_stays() {
    let said = capped(lines(30, 200));
    assert!(said.chars().count() <= SAID_AT_MOST);
    assert!(said.starts_with("head\n"));
    assert!(said.ends_with("\ntail"));
    assert!(said.contains("- 0 "));
    assert!(!said.contains("- 29 "));
    assert!(
        said.lines()
            .all(|one| !one.starts_with("- ") || one.len() > 200)
    );
}

#[test]
fn a_frame_too_long_by_itself_is_cut_at_the_cap() {
    let said = capped(vec!["y".repeat(SAID_AT_MOST * 2)]);
    assert_eq!(said.chars().count(), SAID_AT_MOST);
    assert!(said.ends_with('…'));
}

fn headed(header: &str, count: usize, long: usize) -> Vec<String> {
    let mut all = vec![header.to_string()];
    all.extend((0..count).map(|n| format!("- {header} {n} {}", "x".repeat(long))));
    all
}

#[test]
fn a_header_left_with_no_bullets_goes_with_them() {
    let mut all = vec!["head".to_string(), "y".repeat(1_850)];
    all.extend(headed("First header:", 2, 10));
    all.extend(headed("Second header:", 5, 200));
    all.push("tail".to_string());

    let said = capped(all);

    assert!(said.chars().count() <= SAID_AT_MOST);
    assert!(said.contains("First header:\n- First header: 0 "), "{said}");
    assert!(said.contains("- First header: 1 "), "{said}");
    assert!(!said.contains("Second header:"), "{said}");
    assert!(said.starts_with("head\n"));
    assert!(said.ends_with("\ntail"));
}

#[test]
fn a_header_that_keeps_one_bullet_stays() {
    let mut all = vec!["head".to_string()];
    all.extend(headed("First header:", 30, 200));
    all.push("tail".to_string());

    let said = capped(all);

    assert!(said.contains("First header:\n- First header: 0 "), "{said}");
    assert!(!said.contains("- First header: 29 "), "{said}");
}

#[test]
fn every_header_goes_when_every_bullet_goes() {
    let mut all = vec!["head".to_string()];
    all.extend(headed("First header:", 15, 200));
    all.extend(headed("Second header:", 15, 200));
    all.push("y".repeat(SAID_AT_MOST));

    let said = capped(all);

    assert!(!said.contains("First header:"), "{said}");
    assert!(!said.contains("Second header:"), "{said}");
    assert_eq!(said.chars().count(), SAID_AT_MOST);
}

#[cfg(tisty_flag = "relay")]
#[test]
fn the_not_visible_line_is_dropped_before_anything_is_truncated() {
    let frame = "y".repeat(SAID_AT_MOST - 60);
    let said = capped(vec![
        "head".to_string(),
        frame.clone(),
        NOT_SEEN_HERE.to_string(),
        "tail".to_string(),
    ]);

    assert!(!said.contains("Not visible here"), "{said}");
    assert!(said.contains(&frame), "{said}");
    assert!(said.ends_with("\ntail"), "{said}");
    assert!(!said.contains('…'), "{said}");
}

#[cfg(tisty_flag = "relay")]
#[test]
fn the_not_visible_line_stays_when_everything_fits() {
    let said = capped(vec![
        "head".to_string(),
        NOT_SEEN_HERE.to_string(),
        "tail".to_string(),
    ]);

    assert_eq!(said, format!("head\n{NOT_SEEN_HERE}\ntail"));
}

#[cfg(tisty_flag = "relay")]
#[test]
fn the_not_visible_line_says_what_the_spec_says_in_one_run_of_words() {
    assert_eq!(
        NOT_SEEN_HERE,
        "Not visible here: commits another computer has not pushed, and what it wrote in Tisty since its last sync."
    );
}

#[cfg(tisty_flag = "relay")]
#[test]
fn the_git_line_is_kept_while_bullets_and_their_header_are_cut() {
    let git = "Git in this folder now: main at a1b2c3d, nothing uncommitted, nothing to push.";
    let mut all = vec!["head".to_string(), git.to_string()];
    all.extend(headed("Only header:", 30, 200));
    all.push("tail".to_string());

    let said = capped(all);

    assert!(said.starts_with(&format!("head\n{git}\n")), "{said}");
    assert!(said.ends_with("\ntail"), "{said}");
    assert!(said.chars().count() <= SAID_AT_MOST);
}

fn joined_machines(names: &[&str]) -> State {
    let log: Vec<tisty_core::event::Event> = names
        .iter()
        .map(|name| {
            let d = DeviceId((*name).into());
            tisty_core::event::Event::new(
                d.clone(),
                "2026-11-11T08:00:00Z".parse().unwrap(),
                tisty_core::Op::DeviceJoin {
                    d,
                    k: Some(tisty_core::event::DeviceKind::Machine),
                    p: None,
                },
            )
        })
        .collect();
    State::replay(&log)
}

#[cfg(tisty_flag = "relay")]
#[test]
fn another_computer_is_known_when_a_machine_other_than_ours_joined() {
    let state = joined_machines(&["laptop", "tower"]);
    let agent = DeviceId("agent".into());
    let laptop = DeviceId("laptop".into());
    let here = Here {
        agent: Some(&agent),
        machine: Some(&laptop),
    };

    assert!(here.another_computer(&state));
}

#[cfg(tisty_flag = "relay")]
#[test]
fn only_our_own_machine_is_no_other_computer() {
    let state = joined_machines(&["laptop"]);
    let agent = DeviceId("agent".into());
    let laptop = DeviceId("laptop".into());
    let here = Here {
        agent: Some(&agent),
        machine: Some(&laptop),
    };

    assert!(!here.another_computer(&state));
}

#[cfg(tisty_flag = "relay")]
#[test]
fn with_no_machine_and_no_host_known_no_computer_is_said_to_be_another() {
    let state = joined_machines(&["laptop", "tower"]);
    let agent = DeviceId("agent".into());
    let here = Here {
        agent: Some(&agent),
        machine: None,
    };

    assert!(!here.another_computer(&state));
}

#[cfg(tisty_flag = "relay")]
#[test]
fn a_known_host_alone_is_enough_to_tell_another_computer() {
    let mut state = joined_machines(&["laptop", "tower"]);
    let agent = DeviceId("agent".into());
    let tower = DeviceId("tower".into());
    state.hosts.insert(agent.clone(), tower);
    let here = Here {
        agent: Some(&agent),
        machine: None,
    };

    assert!(here.another_computer(&state));
}

struct Home {
    _tmp: tempfile::TempDir,
    paths: Paths,
}

fn home() -> Home {
    let tmp = tempfile::tempdir().unwrap();
    let paths = Paths::new(tmp.path().join("data"), tmp.path().join("config"));
    std::fs::create_dir_all(paths.config_file().parent().unwrap()).unwrap();
    std::fs::write(
        paths.config_file(),
        "agent_id = \"agent_here\"\ndevice_id = \"laptop\"\n",
    )
    .unwrap();
    Home { _tmp: tmp, paths }
}

fn at(hour: u32, minute: u32) -> jiff::Timestamp {
    format!("2026-11-11T{hour:02}:{minute:02}:00Z")
        .parse()
        .unwrap()
}

fn put(home: &Home, event: Event) {
    tisty_core::Store::open(home.paths.store(), event.device.clone())
        .unwrap()
        .append_event(&event)
        .unwrap();
}

fn joins(home: &Home, device: &str, kind: tisty_core::event::DeviceKind) {
    let d = DeviceId(device.into());
    let join = Op::DeviceJoin {
        d: d.clone(),
        k: Some(kind),
        p: None,
    };
    put(home, Event::new(d, at(7, 0), join));
}

fn hosts(home: &Home, agent: &str, machine: &str) {
    let d = DeviceId(agent.into());
    let host = Op::DeviceHost {
        d: d.clone(),
        of: DeviceId(machine.into()),
        p: None,
    };
    put(home, Event::new(d, at(7, 1), host));
}

fn names(home: &Home, machine: &str, name: &str) {
    let d = DeviceId(machine.into());
    let named = Op::DeviceNamed {
        d: d.clone(),
        name: name.into(),
        os: None,
    };
    put(home, Event::new(d, at(7, 2), named));
}

fn task_id(n: u128) -> TaskId {
    ulid::Ulid(n)
}

fn files(home: &Home, id: TaskId, title: &str) {
    let add = tisty_core::event::TaskAdd::new(title, "a0");
    put(
        home,
        Event::new(
            DeviceId("laptop".into()),
            at(8, id.0 as u32),
            Op::TaskAdd { id, d: add },
        ),
    );
}

fn writes(home: &Home, agent: &str, client: &str, when: (u32, u32), id: TaskId) {
    let log = tisty_core::event::LogAdd::new(ulid::Ulid(900 + id.0), "a note");
    let mut one = Event::new(
        DeviceId(agent.into()),
        at(when.0, when.1),
        Op::TaskLog { id, d: log },
    );
    one.via = Some(client.to_string());
    put(home, one);
}

fn world() -> Home {
    let home = home();
    joins(&home, "laptop", tisty_core::event::DeviceKind::Machine);
    joins(&home, "tower", tisty_core::event::DeviceKind::Machine);
    joins(&home, "desk", tisty_core::event::DeviceKind::Machine);
    names(&home, "tower", "Studio");
    for (agent, machine) in [
        ("agent_here", "laptop"),
        ("agent_claude", "laptop"),
        ("agent_codex", "laptop"),
        ("agent_studio", "tower"),
        ("agent_desk", "desk"),
    ] {
        joins(&home, agent, tisty_core::event::DeviceKind::Agent);
        hosts(&home, agent, machine);
    }
    home
}

fn redacted(said: &str) -> String {
    let shape = b"dddd-dd-dd dd:dd";
    let chars: Vec<char> = said.chars().collect();
    let mut out = String::new();
    let mut at = 0;
    while at < chars.len() {
        let fits = at + shape.len() <= chars.len()
            && shape.iter().enumerate().all(|(n, kind)| {
                let one = chars[at + n];
                match kind {
                    b'd' => one.is_ascii_digit(),
                    other => one == *other as char,
                }
            });
        match fits {
            true => {
                out.push_str("[when]");
                at += shape.len();
            }
            false => {
                out.push(chars[at]);
                at += 1;
            }
        }
    }
    out
}

fn opened(home: &Home, ours: &Ours) -> String {
    redacted(&opening(&home.paths, "claude-code", ours).unwrap())
}

fn four_tasks(home: &Home) {
    files(home, task_id(1), "Ship the export");
    files(home, task_id(2), "Fix the sync lag");
    files(home, task_id(3), "Rename the folders");
    files(home, task_id(4), "Review the report");
    writes(home, "agent_claude", "claude-code", (10, 0), task_id(1));
    writes(home, "agent_codex", "codex", (10, 30), task_id(2));
    writes(home, "agent_studio", "claude-code", (11, 0), task_id(3));
    writes(home, "agent_desk", "codex", (12, 0), task_id(4));
}

#[cfg(tisty_flag = "relay")]
#[test]
fn the_newest_three_open_tasks_name_the_client_and_the_computer_each_was_written_on() {
    let home = world();
    four_tasks(&home);

    insta::assert_snapshot!(opened(&home, &Ours::default()));
}

#[cfg(tisty_flag = "relay")]
#[test]
fn a_task_from_each_client_and_each_computer_is_told_with_the_not_visible_line() {
    let home = world();
    four_tasks(&home);
    let ours = Ours {
        project: vec![task_id(1).to_string()],
        ..Ours::default()
    };

    insta::assert_snapshot!(opened(&home, &ours));
}

#[cfg(tisty_flag = "relay")]
#[test]
fn this_session_the_project_the_old_state_and_the_git_line_are_told_together() {
    let home = world();
    four_tasks(&home);
    let mut store = tisty_core::Store::open(home.paths.store(), DeviceId("agent_claude".into()))
        .unwrap()
        .speaking_through(Some("claude-code".to_string()));
    let mut before = String::new();
    tisty_core::task_docs::wrote(&home.paths, &mut store, task_id(1), |body, _| {
        before = body.to_string();
        Some(tisty_core::task_state::stated(
            body,
            "Export built; upload is next.",
            "en",
        ))
    })
    .unwrap();
    let after = tisty_core::task_state::stated(&before, "Export built; upload is next.", "en");
    store
        .append_batch(tisty_core::paged::paged(task_id(1), &before, &after))
        .unwrap();
    let mut later = Event::new(
        DeviceId("agent_claude".into()),
        "2090-01-01T00:00:00Z".parse().unwrap(),
        Op::TaskLog {
            id: task_id(1),
            d: tisty_core::event::LogAdd::new(ulid::Ulid(999), "A later note"),
        },
    );
    later.via = Some("claude-code".to_string());
    store.append_event(&later).unwrap();
    let ours = Ours {
        here: vec![task_id(1).to_string()],
        project: vec![task_id(2).to_string()],
        edited_here: Some("2099-01-01T00:00:00Z".parse().unwrap()),
        git: Some(
            "Git in this folder now: main at a1b2c3d, nothing uncommitted, nothing to push."
                .to_string(),
        ),
        relayed: None,
    };

    insta::assert_snapshot!(opened(&home, &ours));
}

#[cfg(tisty_flag = "relay")]
#[test]
fn a_long_block_loses_task_lines_from_the_last_up_and_keeps_its_frame() {
    let home = world();
    let ids: Vec<TaskId> = (1..=7).map(task_id).collect();
    for (n, id) in ids.iter().enumerate() {
        let title = format!("Task {n} {}", "word ".repeat(40).trim_end());
        files(&home, *id, &title);
        let (agent, client) = match n % 2 {
            0 => ("agent_claude", "claude-code"),
            _ => ("agent_codex", "codex"),
        };
        writes(&home, agent, client, (10, n as u32), *id);
    }
    let ours = Ours {
        here: vec![ids[0].to_string(), ids[1].to_string()],
        project: vec![ids[2].to_string(), ids[3].to_string()],
        ..Ours::default()
    };

    let said = opened(&home, &ours);

    assert!(said.chars().count() <= SAID_AT_MOST);
    insta::assert_snapshot!(said);
}
