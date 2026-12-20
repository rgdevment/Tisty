use tisty_plugin::contributes::{Block, Contributes};

use super::*;

fn plugin(granted: &[&str], window: Option<&str>) -> Opened {
    Opened {
        id: "probe".into(),
        name: "Probe".into(),
        contributes: Contributes {
            blocks: vec![Block {
                language: "probe:chart".into(),
                title: "Chart".into(),
                entry: "block.html".into(),
                window: window.map(str::to_owned),
            }],
            ..Contributes::default()
        },
        granted: granted.iter().map(|one| (*one).to_owned()).collect(),
        hears: Vec::new(),
    }
}

#[test]
fn a_block_opens_its_window_only_with_its_blocks_granted_and_a_window_declared() {
    let open = plugin(&["ui.blocks"], Some("window.html"));
    assert_eq!(
        window_of(&open, "probe:chart").ok().as_deref(),
        Some("window.html")
    );
    assert!(window_of(&open, "probe:other").is_err());
    assert!(window_of(&plugin(&[], Some("window.html")), "probe:chart").is_err());
    assert!(window_of(&plugin(&["ui.blocks"], None), "probe:chart").is_err());
}

#[test]
fn a_plugin_writes_on_its_own_only_with_blocks_write_and_its_window() {
    assert!(
        may_write(
            &plugin(&["ui.blocks", WRITE], Some("window.html")),
            "probe:chart"
        )
        .is_ok()
    );
    assert!(may_write(&plugin(&["ui.blocks"], Some("window.html")), "probe:chart").is_err());
    assert!(may_write(&plugin(&[WRITE], Some("window.html")), "probe:chart").is_err());
    assert!(may_write(&plugin(&["ui.blocks", WRITE], None), "probe:chart").is_err());
}

#[test]
fn history_marks_a_plugin_by_its_id_never_by_its_name() {
    assert_eq!(via_of("claude-code"), "plugin:claude-code");
}
