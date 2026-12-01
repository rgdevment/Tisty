use super::*;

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

#[test]
fn the_not_visible_line_stays_when_everything_fits() {
    let said = capped(vec![
        "head".to_string(),
        NOT_SEEN_HERE.to_string(),
        "tail".to_string(),
    ]);

    assert_eq!(said, format!("head\n{NOT_SEEN_HERE}\ntail"));
}

#[test]
fn the_not_visible_line_says_what_the_spec_says_in_one_run_of_words() {
    assert_eq!(
        NOT_SEEN_HERE,
        "Not visible here: commits another computer has not pushed, and what it wrote in Tisty since its last sync."
    );
}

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

#[test]
fn another_computer_is_known_when_a_machine_other_than_ours_joined() {
    let state = joined_machines(&["laptop", "tower"]);
    let agent = DeviceId("agent".into());
    let laptop = DeviceId("laptop".into());
    let here = Here {
        agent: &agent,
        machine: Some(&laptop),
        host: None,
    };

    assert!(another_computer(&state, here));
}

#[test]
fn only_our_own_machine_is_no_other_computer() {
    let state = joined_machines(&["laptop"]);
    let agent = DeviceId("agent".into());
    let laptop = DeviceId("laptop".into());
    let here = Here {
        agent: &agent,
        machine: Some(&laptop),
        host: None,
    };

    assert!(!another_computer(&state, here));
}

#[test]
fn with_no_machine_and_no_host_known_no_computer_is_said_to_be_another() {
    let state = joined_machines(&["laptop", "tower"]);
    let agent = DeviceId("agent".into());
    let here = Here {
        agent: &agent,
        machine: None,
        host: None,
    };

    assert!(!another_computer(&state, here));
}

#[test]
fn a_known_host_alone_is_enough_to_tell_another_computer() {
    let state = joined_machines(&["laptop", "tower"]);
    let agent = DeviceId("agent".into());
    let tower = DeviceId("tower".into());
    let here = Here {
        agent: &agent,
        machine: None,
        host: Some(&tower),
    };

    assert!(another_computer(&state, here));
}
