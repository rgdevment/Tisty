use tisty_plugin::contributes::{Block, Contributes};
use tisty_plugin::manifest::Reach;
use tisty_plugin::record::Grant;
use tisty_plugin::trust::Provenance;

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
        locales: Default::default(),
        hears: Vec::new(),
        theme: None,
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

fn record(granted: &[&str]) -> Installed {
    let granted: Vec<Grant> = granted
        .iter()
        .map(|id| Grant {
            id: (*id).to_owned(),
            required: false,
            reach: Reach::Everything,
            within: None,
        })
        .collect();
    Installed {
        id: "probe".into(),
        name: "Probe".into(),
        version: "1.0.0".into(),
        api: "1.0.0".into(),
        print: "abc".into(),
        provenance: Provenance::Loose,
        declared: granted.clone(),
        granted,
        guides: Default::default(),
        linked: Vec::new(),
    }
}

#[test]
fn a_plugin_writes_alone_only_with_blocks_write_and_a_proposal_needs_only_its_blocks() {
    let both = ["ui.blocks", WRITE];
    assert!(may_write(Some(record(&both)), true).is_ok());
    assert!(may_write(Some(record(&["ui.blocks"])), true).is_err());
    assert!(may_write(Some(record(&["ui.blocks"])), false).is_ok());
    assert!(may_write(Some(record(&[WRITE])), true).is_err());
    assert!(may_write(Some(record(&[WRITE])), false).is_err());
}

#[test]
fn a_plugin_turned_off_writes_nothing() {
    assert!(may_write(None, true).is_err());
    assert!(may_write(None, false).is_err());
}

#[test]
fn history_marks_a_plugin_by_its_id_never_by_its_name() {
    assert_eq!(via_of("claude-code"), "plugin:claude-code");
}
