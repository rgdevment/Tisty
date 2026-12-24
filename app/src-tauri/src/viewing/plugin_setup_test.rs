use tisty_markdown::diagrams::Place;

use super::*;
use crate::viewing::{Fenced, Paper};

const JUDGED: [(&str, &str); 13] = [
    ("plugin_kept", include_str!("../answers/plugins.rs")),
    ("plugin_remove", include_str!("../answers/plugins.rs")),
    ("plugin_grant", include_str!("../answers/plugins.rs")),
    (
        "plugin_update_approve",
        include_str!("../answers/plugins.rs"),
    ),
    (
        "plugin_linked_withdraw",
        include_str!("../answers/plugins.rs"),
    ),
    ("plugin_turn_on", include_str!("../plugin_health.rs")),
    ("plugin_turn_off", include_str!("../plugin_health.rs")),
    ("plugin_hide", include_str!("../plugin_health.rs")),
    ("plugins_resume", include_str!("../plugin_launch.rs")),
    ("plugin_settings", include_str!("../plugin_settings.rs")),
    ("plugin_setting_set", include_str!("../plugin_settings.rs")),
    (
        "plugin_setting_lists",
        include_str!("../plugin_settings.rs"),
    ),
    ("plugin_secret_set", include_str!("../plugin_settings.rs")),
];

fn setup(id: &str) -> Shown {
    Shown::Plugin {
        id: id.into(),
        name: id.into(),
        permission: None,
    }
}

fn block(plugin: &str) -> Shown {
    Shown::Block(Fenced {
        paper: Paper {
            id: "D1".into(),
            file: "dev_a-1".into(),
            title: "Notes".into(),
            place: String::new(),
        },
        place: Place { at: 0, nth: 0 },
        was: String::new(),
        knew: "".into(),
        language: format!("{plugin}:chart"),
        plugin: plugin.into(),
    })
}

fn views(shown: impl IntoIterator<Item = (&'static str, Shown)>) -> Views {
    let views = Views::default();
    views.shown.lock().unwrap().extend(
        shown
            .into_iter()
            .map(|(label, one)| (label.to_owned(), one)),
    );
    views
}

fn body_of(command: &str, source: &'static str) -> &'static str {
    let after = source
        .split_once(&format!("fn {command}("))
        .unwrap_or_else(|| panic!("{command} is not where it was"))
        .1;
    after.split_once("\n}\n").map_or(after, |(body, _)| body)
}

#[test]
fn the_main_window_keeps_any_plugin_and_a_setup_window_only_its_own() {
    let views = views([("view-1", setup("probe")), ("view-2", setup("other"))]);
    assert!(judged(&views, MAIN, Some("probe")).is_ok());
    assert!(judged(&views, "view-1", Some("probe")).is_ok());
    assert!(judged(&views, "view-1", Some("other")).is_err());
    assert!(judged(&views, "view-2", Some("probe")).is_err());
}

#[test]
fn no_other_window_keeps_a_plugin_not_even_the_one_that_shows_its_block() {
    let views = views([
        ("view-1", block("probe")),
        ("view-2", Shown::File("notes.md".into())),
    ]);
    for label in ["view-1", "view-2", "view-9", "quick", "capture"] {
        assert!(judged(&views, label, Some("probe")).is_err(), "{label}");
    }
}

#[test]
fn a_setup_window_stops_keeping_its_plugin_once_it_is_gone() {
    let views = views([("view-1", setup("probe"))]);
    views.shown.lock().unwrap().remove("view-1");
    assert!(judged(&views, "view-1", Some("probe")).is_err());
}

#[test]
fn a_setup_window_opens_from_the_main_one_or_from_a_block_of_the_same_plugin() {
    let views = views([("view-1", block("probe")), ("view-2", setup("probe"))]);
    assert!(opens(&views, MAIN, "probe"));
    assert!(opens(&views, "view-1", "probe"));
    assert!(!opens(&views, "view-1", "other"));
    assert!(!opens(&views, "view-2", "other"));
    assert!(!opens(&views, "quick", "probe"));
}

#[test]
fn what_changed_is_told_to_the_main_window_and_every_setup_but_the_one_that_asked() {
    let views = views([
        ("view-1", setup("probe")),
        ("view-2", setup("other")),
        ("view-3", block("probe")),
    ]);
    let mut told = told_of(&views, "view-1");
    told.sort();
    assert_eq!(told, [MAIN, "view-2"]);
    let mut told = told_of(&views, MAIN);
    told.sort();
    assert_eq!(told, ["view-1", "view-2"]);
}

#[test]
fn a_stop_is_told_to_main_once_to_every_setup_and_to_the_blocks_of_that_plugin_only() {
    let views = views([
        ("view-1", setup("probe")),
        ("view-2", setup("other")),
        ("view-3", block("probe")),
        ("view-4", block("other")),
        ("view-5", block("probe")),
        ("view-6", Shown::File("notes.md".into())),
    ]);
    let mut told = told_stopped(&views, "probe");
    told.sort();
    assert_eq!(told, [MAIN, "view-1", "view-2", "view-3", "view-5"]);
}

#[test]
fn only_the_windows_of_its_blocks_are_named_as_blocks_of_a_plugin() {
    let views = views([
        ("view-1", setup("probe")),
        ("view-2", block("probe")),
        ("view-3", block("other")),
    ]);
    assert_eq!(blocks_of(&views, "probe"), ["view-2"]);
    assert!(blocks_of(&views, "absent").is_empty());
}

#[test]
fn what_changed_says_whether_the_plugin_stopped() {
    assert_eq!(
        serde_json::to_value(Changed::stopped("probe")).unwrap(),
        serde_json::json!({ "plugin": "probe", "taken": null, "stopped": true })
    );
    assert_eq!(
        serde_json::to_value(Changed::of("probe")).unwrap(),
        serde_json::json!({ "plugin": "probe", "taken": null, "stopped": false })
    );
}

#[test]
fn what_takes_a_plugin_out_tells_the_windows_of_its_blocks_too() {
    for (command, source) in [
        ("plugin_failed", include_str!("../plugin_health.rs")),
        ("directory_refresh", include_str!("../answers/directory.rs")),
    ] {
        assert!(
            body_of(command, source).contains("plugin_setup::tell_stopped("),
            "{command} leaves the windows of its blocks with a frame of it"
        );
    }
}

#[test]
fn a_plugin_put_back_from_the_installer_lets_no_healthy_window_go() {
    let body = body_of("plugin_failed", include_str!("../plugin_health.rs"));
    assert!(
        body.contains(
            "Told::Restored => plugin_setup::tell(&app, window.label(), Changed::of(&id))"
        )
    );
    assert!(body.contains("Told::Stopped => plugin_setup::tell_stopped(&app, &id)"));
}

#[test]
fn every_command_that_keeps_a_plugin_asks_first_which_window_calls_it() {
    for (command, source) in JUDGED {
        assert!(
            body_of(command, source).contains("plugin_setup::main_or_"),
            "{command} answers any window"
        );
    }
}
