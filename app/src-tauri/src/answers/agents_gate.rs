use std::collections::BTreeSet;

use tisty_core::api::syncing::agents::{self, Gate, Ledger};
use tisty_core::event::DeviceId;
use tisty_core::{Paths, State};

use super::agents_sync::root_of;

/// What may be written, weighed on a snapshot: the session stays free while every document of Agents is read.
#[cfg(tisty_flag = "plugins")]
pub fn gated_on(here: (&State, &Paths, &DeviceId), ledger: &Ledger) -> Gate {
    let bundled = super::tisty_skills::bundled_here;
    gate_of(here, ledger, &BTreeSet::new(), bundled)
}

/// The same, over a state that was already told words no document on the disk says yet.
#[cfg(tisty_flag = "plugins")]
pub(super) fn gated_saying(
    (state, paths, me): (&State, &Paths, &DeviceId),
    ledger: &Ledger,
    words: &std::collections::BTreeMap<String, String>,
) -> Gate {
    let asked = agents::Asked {
        state,
        docs: &paths.docs(),
        root: root_of(state),
        ledger,
        me,
    };
    let mut gate = agents::gate_saying(&asked, words);
    if ledger.tisty_skills() {
        gate.admit_builtins(ledger, &super::tisty_skills::bundled_here());
    }
    gate
}

pub(super) fn gate_of(
    (state, paths, me): (&State, &Paths, &DeviceId),
    ledger: &Ledger,
    going: &BTreeSet<String>,
    bundled: impl FnOnce() -> Vec<agents::Bundled>,
) -> Gate {
    let mut gate = agents::gate(&agents::Asked {
        state,
        docs: &paths.docs(),
        root: root_of(state),
        ledger,
        me,
    })
    .without(going);
    if ledger.tisty_skills() {
        gate.admit_builtins(ledger, &bundled());
    }
    gate
}
