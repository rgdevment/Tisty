use std::collections::BTreeSet;

use super::declined;
use super::{
    WakeOffer, brought_with, connect_stuck, marked, read_well, readable, reminded, stamped, stuck,
    unasked, wake_offer,
};
use crate::waking::Waking;
use crate::wiring::{Bringer, Manual, Seen, Stuck, hooks::Hooks};

fn standing(offered: bool, wakes: bool) -> Waking {
    Waking {
        offered,
        wakes,
        theirs: false,
    }
}

#[test]
fn the_first_reminder_on_a_copy_that_does_not_start_with_the_machine_asks() {
    assert_eq!(
        wake_offer(false, true, || standing(true, false)),
        WakeOffer::Ask(standing(true, false))
    );
}

#[test]
fn with_no_reminder_yet_nothing_is_asked_and_the_machine_is_not_read() {
    assert_eq!(
        wake_offer(false, false, || unreachable!("nothing to ask about")),
        WakeOffer::Not
    );
}

#[test]
fn once_asked_it_is_never_asked_again() {
    assert_eq!(
        wake_offer(true, true, || unreachable!("already asked")),
        WakeOffer::Not
    );
}

#[test]
fn a_copy_that_already_starts_with_the_machine_settles_the_question() {
    assert_eq!(
        wake_offer(false, true, || standing(true, true)),
        WakeOffer::Settled
    );
}

#[test]
fn a_startup_windows_holds_is_not_offered_from_the_window() {
    let held = Waking {
        offered: true,
        wakes: false,
        theirs: true,
    };
    assert_eq!(wake_offer(false, true, || held), WakeOffer::Not);
}

#[test]
fn a_copy_that_cannot_start_with_the_machine_is_not_asked() {
    assert_eq!(
        wake_offer(false, true, || standing(false, false)),
        WakeOffer::Not
    );
}

#[test]
fn only_an_open_task_with_a_reminder_counts() {
    let mut state = tisty_core::State::default();
    let id = ulid::Ulid::generate();
    let mut add = tisty_core::event::TaskAdd::new("comprar pan", "a0");
    add.reminders = vec![tisty_core::DateSpec::floating(
        "2026-08-12T09:00:00".parse().unwrap(),
        "America/Santiago",
    )];
    let fired = |op| {
        tisty_core::Event::new(
            tisty_core::DeviceId("a".into()),
            jiff::Timestamp::UNIX_EPOCH,
            op,
        )
    };
    assert!(!reminded(&state));

    state.apply(&fired(tisty_core::Op::TaskAdd { id, d: add }));
    assert!(reminded(&state));

    state.apply(&fired(tisty_core::Op::TaskDone { id, filled: false }));
    assert!(!reminded(&state));
}

fn row(id: &str, place: Option<&str>, hooked: bool) -> Seen {
    Seen {
        id: id.into(),
        name: id.into(),
        also: None,
        place: place.map(str::to_string),
        at: String::new(),
        wired: true,
        astray: false,
        gone: false,
        apart: false,
        unread: false,
        installed: true,
        points: None,
        maybe: false,
        by_hand: false,
        by_plugin: false,
        manual: Manual {
            file: String::new(),
            snippet: String::new(),
            cli: None,
        },
        hooks: hooked.then(|| Hooks {
            on: false,
            at: "~/.claude/settings.json".into(),
            ..Hooks::default()
        }),
        linked: None,
    }
}

fn plugged_rows(seen: Vec<Seen>, brought: &[&str]) -> Vec<Option<bool>> {
    marked(seen, &brought.iter().copied().collect::<BTreeSet<_>>())
        .into_iter()
        .map(|one| one.hooks.map(|hooks| hooks.plugged))
        .collect()
}

#[test]
fn claude_codes_hooks_row_says_the_plugin_brings_them_on_this_computer_only() {
    let seen = vec![
        row("claude-code", None, true),
        row("claude-code", Some("Ubuntu"), true),
        row("cursor", None, true),
        row("codex", None, false),
    ];
    assert_eq!(
        plugged_rows(seen, &["claude-code"]),
        vec![Some(true), Some(false), Some(false), None]
    );
}

#[test]
fn geminis_hooks_row_says_the_extension_brings_them_on_this_computer_only() {
    let seen = vec![
        row("gemini-cli", None, true),
        row("gemini-cli", Some("Ubuntu"), true),
        row("claude-code", None, true),
        row("cursor", None, true),
    ];
    assert_eq!(
        plugged_rows(seen, &["gemini-cli"]),
        vec![Some(true), Some(false), Some(false), Some(false)]
    );
}

#[test]
fn each_hooks_row_follows_only_what_brings_its_own_hooks() {
    let seen = vec![
        row("claude-code", None, true),
        row("gemini-cli", None, true),
        row("cursor", None, true),
    ];
    assert_eq!(
        plugged_rows(seen.clone(), &["claude-code", "gemini-cli"]),
        vec![Some(true), Some(true), Some(false)]
    );
    assert_eq!(
        plugged_rows(seen.clone(), &["cursor"]),
        vec![Some(false), Some(false), Some(false)],
        "an agent with nothing that brings hooks is never marked"
    );
    assert_eq!(
        plugged_rows(seen, &["claude"]),
        vec![Some(false), Some(false), Some(false)],
        "a skill id is not a client id"
    );
}

#[test]
fn a_look_with_no_click_never_says_whether_the_plugin_or_the_extension_brings_them() {
    let seen = unasked(vec![
        row("claude-code", None, true),
        row("gemini-cli", None, true),
        row("gemini-cli", Some("Ubuntu"), true),
        row("cursor", None, true),
        row("codex", None, false),
    ]);
    let unknown: Vec<_> = seen
        .iter()
        .map(|one| one.hooks.as_ref().map(|it| it.plugin_unknown))
        .collect();
    assert_eq!(
        unknown,
        vec![Some(true), Some(true), Some(true), Some(false), None]
    );
    assert!(
        seen.iter()
            .all(|one| one.hooks.as_ref().is_none_or(|it| !it.plugged))
    );
}

#[test]
fn without_the_plugin_or_the_extension_no_hooks_row_says_it() {
    let seen = vec![
        row("claude-code", None, true),
        row("gemini-cli", None, true),
        row("cursor", None, true),
    ];
    assert_eq!(
        plugged_rows(seen, &[]),
        vec![Some(false), Some(false), Some(false)]
    );
}

fn records_of(home: &std::path::Path) {
    let installed = home.join(".claude/plugins/installed_plugins.json");
    std::fs::create_dir_all(installed.parent().unwrap()).unwrap();
    std::fs::write(
        &installed,
        r#"{"plugins":{"tisty@rgdevment":[{"scope":"user"}]}}"#,
    )
    .unwrap();
    let extension = home.join(".gemini/extensions/tisty");
    std::fs::create_dir_all(extension.join("hooks")).unwrap();
    std::fs::write(
        extension.join("gemini-extension.json"),
        r#"{"name":"tisty"}"#,
    )
    .unwrap();
    std::fs::write(extension.join("hooks/hooks.json"), "{}").unwrap();
}

#[test]
fn the_records_of_the_plugin_and_the_extension_are_read_only_after_this_computers_yes() {
    let home = tempfile::tempdir().unwrap();
    records_of(home.path());
    let mut ledger = tisty_core::agents::Ledger::fresh("machine-a");
    let refused = brought_with(&ledger, || unreachable!("never looked before the yes"));
    assert!(refused.is_empty());

    ledger.consent(true);
    let homes = || Some(crate::wiring::agents::Homes::with(home.path(), &[]));
    assert_eq!(
        brought_with(&ledger, homes),
        BTreeSet::from(["claude-code", "gemini-cli"])
    );

    ledger.consent(false);
    ledger.take_tisty_skills(true);
    assert_eq!(
        brought_with(&ledger, homes),
        BTreeSet::from(["claude-code", "gemini-cli"]),
        "the skills' own yes reads them too"
    );
}

#[test]
fn with_the_yes_but_no_homes_nothing_is_brought() {
    let mut ledger = tisty_core::agents::Ledger::fresh("machine-a");
    ledger.consent(true);

    assert!(brought_with(&ledger, || None).is_empty());
}

#[test]
fn a_refusal_names_who_brings_the_hooks_the_plugin_or_the_extension() {
    let code = |why| stuck(why).code;
    assert_eq!(code(Stuck::Plugged(Bringer::Plugin)), "hooksByPlugin");
    assert_eq!(code(Stuck::Plugged(Bringer::Extension)), "hooksByExtension");
    assert_eq!(code(Stuck::Unplugged(Bringer::Plugin)), "hooksNotByPlugin");
    assert_eq!(
        code(Stuck::Unplugged(Bringer::Extension)),
        "hooksNotByExtension"
    );
    assert_eq!(
        code(Stuck::PluginUnread(Bringer::Plugin, "a".into())),
        "hooksRecordUnread"
    );
    assert_eq!(
        code(Stuck::PluginUnread(Bringer::Extension, "a".into())),
        "hooksExtensionUnread"
    );
}

#[test]
fn an_unread_record_carries_the_file_that_could_not_be_read() {
    let said = stuck(Stuck::PluginUnread(
        Bringer::Extension,
        "/x/settings.json".into(),
    ));

    assert_eq!(said.name.as_deref(), Some("/x/settings.json"));
    assert_eq!(stuck(Stuck::Plugged(Bringer::Extension)).name, None);
}

const STAMP: i128 = 1_700_000_000_000_000_000;

fn ran_of(seen: Vec<Seen>, cache: &std::path::Path) -> Vec<Option<jiff::Timestamp>> {
    stamped(seen, cache)
        .into_iter()
        .map(|one| one.hooks.and_then(|hooks| hooks.ran))
        .collect()
}

#[test]
fn a_local_row_says_when_its_hooks_last_ran() {
    let cache = tempfile::tempdir().unwrap();
    tisty_core::hook_ran::record(cache.path(), "claude-code", STAMP);
    let ran = ran_of(vec![row("claude-code", None, true)], cache.path());
    assert_eq!(
        ran,
        vec![Some(jiff::Timestamp::from_nanosecond(STAMP).unwrap())]
    );
}

#[test]
fn a_row_in_a_distro_never_says_when_its_hooks_ran_even_with_a_stamp_for_its_agent() {
    let cache = tempfile::tempdir().unwrap();
    tisty_core::hook_ran::record(cache.path(), "claude-code", STAMP);
    let ran = ran_of(
        vec![
            row("claude-code", Some("Ubuntu"), true),
            row("claude-code", None, true),
        ],
        cache.path(),
    );
    assert_eq!(ran[0], None);
    assert!(ran[1].is_some());
}

#[test]
fn a_row_with_no_stamp_says_nothing_of_when_its_hooks_ran() {
    let cache = tempfile::tempdir().unwrap();
    tisty_core::hook_ran::record(cache.path(), "cursor", STAMP);
    let ran = ran_of(
        vec![row("claude-code", None, true), row("cursor", None, true)],
        cache.path(),
    );
    assert_eq!(ran[0], None);
    assert!(ran[1].is_some());
}

#[test]
fn each_row_takes_the_stamp_of_its_own_agent() {
    let cache = tempfile::tempdir().unwrap();
    tisty_core::hook_ran::record(cache.path(), "claude-code", STAMP);
    tisty_core::hook_ran::record(cache.path(), "cursor", STAMP + 1_000_000_000);
    let ran = ran_of(
        vec![row("cursor", None, true), row("claude-code", None, true)],
        cache.path(),
    );
    assert_eq!(
        ran,
        vec![
            Some(jiff::Timestamp::from_nanosecond(STAMP + 1_000_000_000).unwrap()),
            Some(jiff::Timestamp::from_nanosecond(STAMP).unwrap()),
        ]
    );
}

#[test]
fn a_row_with_no_hooks_stays_without_them_whatever_the_stamp() {
    let cache = tempfile::tempdir().unwrap();
    tisty_core::hook_ran::record(cache.path(), "codex", STAMP);
    let seen = stamped(vec![row("codex", None, false)], cache.path());
    assert!(seen[0].hooks.is_none());
}

#[test]
fn an_unreadable_stamp_is_no_stamp() {
    let cache = tempfile::tempdir().unwrap();
    let folder = cache.path().join("hooks-ran");
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join("claude-code"), "not a number").unwrap();
    assert_eq!(
        ran_of(vec![row("claude-code", None, true)], cache.path()),
        vec![None]
    );
}

#[test]
fn every_bringer_is_readable_with_a_yes_and_only_the_recorded_ones_without() {
    let mut ledger = tisty_core::agents::Ledger::fresh("machine-a");
    assert!(readable(&ledger).is_empty());

    ledger.read_records("claude-code", true);
    assert_eq!(readable(&ledger), BTreeSet::from(["claude-code"]));

    ledger.consent(true);
    assert_eq!(
        readable(&ledger),
        BTreeSet::from(["claude-code", "gemini-cli"])
    );

    ledger.consent(false);
    ledger.take_tisty_skills(true);
    assert_eq!(
        readable(&ledger),
        BTreeSet::from(["claude-code", "gemini-cli"])
    );
}

#[test]
fn a_ledger_without_a_name_reads_nothing() {
    let mut ledger = tisty_core::agents::Ledger::fresh("");
    ledger.read_records("claude-code", true);
    ledger.consent(true);

    assert!(readable(&ledger).is_empty());
}

#[test]
fn only_a_local_claude_code_row_is_connected_by_its_plugin() {
    let mut elsewhere = row("claude-code", Some("Ubuntu"), true);
    elsewhere.wired = false;
    let mut local_claude = row("claude-code", None, true);
    local_claude.wired = false;
    let mut local_gemini = row("gemini-cli", None, true);
    local_gemini.wired = false;
    let seen = vec![
        elsewhere,
        local_claude,
        local_gemini,
        row("cursor", None, false),
    ];

    let by: Vec<bool> = marked(seen, &BTreeSet::from(["claude-code", "gemini-cli"]))
        .into_iter()
        .map(|one| one.by_plugin)
        .collect();

    assert_eq!(by, vec![false, true, false, false]);
}

#[test]
fn a_claude_code_row_the_plugin_does_not_bring_is_not_marked() {
    let by: Vec<bool> = marked(vec![row("claude-code", None, true)], &BTreeSet::new())
        .into_iter()
        .map(|one| one.by_plugin)
        .collect();

    assert_eq!(by, vec![false]);
}

#[test]
fn a_refusal_for_a_connection_the_plugin_already_makes_has_its_own_code() {
    assert_eq!(stuck(Stuck::Connected).code, "wiredByPlugin");
}

fn done(result: Result<(), Stuck>) -> bool {
    read_well(&result)
}

#[test]
fn an_action_that_went_well_counts_as_having_read_the_plugin_records() {
    assert!(done(Ok(())));
}

#[test]
fn a_plugin_or_extension_that_already_brings_it_counts_as_read() {
    assert!(done(Err(Stuck::Plugged(Bringer::Plugin))));
    assert!(done(Err(Stuck::Plugged(Bringer::Extension))));
    assert!(done(Err(Stuck::Connected)));
}

#[test]
fn unreadable_records_do_not_count_as_read() {
    assert!(!done(Err(Stuck::PluginUnread(
        Bringer::Plugin,
        "x".to_string()
    ))));
    assert!(!done(Err(Stuck::Unread("x".to_string()))));
}

#[test]
fn a_missing_or_moved_agent_does_not_count_as_read() {
    assert!(!done(Err(Stuck::NoSuch)));
    assert!(!done(Err(Stuck::Moved("x".to_string()))));
}

#[test]
fn connecting_with_unreadable_plugin_records_says_so_and_names_the_file() {
    let said = connect_stuck(Stuck::PluginUnread(
        Bringer::Plugin,
        "/x/plugins.json".into(),
    ));

    assert_eq!(said.code, "wiredRecordUnread");
    assert_eq!(said.name.as_deref(), Some("/x/plugins.json"));
}

#[test]
fn connecting_leaves_every_other_refusal_as_it_was() {
    let extension = connect_stuck(Stuck::PluginUnread(Bringer::Extension, "/x/e.json".into()));
    let expected = stuck(Stuck::PluginUnread(Bringer::Extension, "/x/e.json".into()));
    assert_eq!(extension.code, "hooksExtensionUnread");
    assert_eq!(extension.code, expected.code);
    assert_eq!(extension.name, expected.name);

    let connected = connect_stuck(Stuck::Connected);
    assert_eq!(connected.code, "wiredByPlugin");
    assert_eq!(connected.code, stuck(Stuck::Connected).code);
}

#[test]
fn a_no_turns_the_entry_off_only_when_it_wakes() {
    let turned = std::cell::Cell::new(0);
    let off = || {
        turned.set(turned.get() + 1);
        Ok(standing(true, false))
    };
    assert!(declined(|| standing(true, true), off).is_ok());
    assert_eq!(turned.get(), 1);
}

#[test]
fn a_no_does_nothing_when_starting_is_already_off() {
    assert!(
        declined(
            || standing(true, false),
            || unreachable!("nothing to turn off")
        )
        .is_ok()
    );
}

#[test]
fn a_no_passes_on_the_error_of_turning_it_off() {
    let failed = declined(
        || standing(true, true),
        || Err(std::io::Error::other("the key is locked")),
    );
    assert_eq!(failed.unwrap_err().to_string(), "the key is locked");
}
