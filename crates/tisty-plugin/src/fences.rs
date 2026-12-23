//! The fences Tisty draws itself: which of them it hands to a plugin, to whom, and to only one at a time.

use crate::RESERVED_IDS;
use crate::contributes::{Block, Contributes};
use crate::trust::Provenance;

/// The one fence of Tisty's own a plugin may take over, once Tisty reviewed it.
pub const MERMAID: &str = "mermaid";
/// The short name the same fence goes by: whoever draws the one draws the other.
pub const MMD: &str = "mmd";
// Drawn by Tisty whatever is installed, so not even a plugin that goes by the name may claim one.
const NEVER_HANDED: &[&str] = &[MMD, "widget", "math"];

pub fn never_handed(language: &str) -> bool {
    NEVER_HANDED.contains(&language)
}

pub fn claims(contributes: &Contributes) -> bool {
    contributes.blocks.iter().any(|one| one.language == MERMAID)
}

pub fn may_claim(provenance: Provenance) -> bool {
    provenance >= Provenance::Reviewed
}

/// The claim taken out of what a plugin adds, whatever its manifest says.
pub fn withheld(contributes: &mut Contributes) {
    contributes
        .blocks
        .retain(|one| one.language != MERMAID && one.language != MMD);
    contributes
        .create
        .retain(|one| one.language != MERMAID && one.language != MMD);
}

/// The claim spelled out for each name its fence goes by, so what draws a block looks up only the name written.
pub fn spelled_out(contributes: &mut Contributes) {
    let Some(claimed) = contributes
        .blocks
        .iter()
        .find(|one| one.language == MERMAID)
        .cloned()
    else {
        return;
    };
    contributes.blocks.push(Block {
        language: MMD.to_owned(),
        ..claimed
    });
}

/// Who draws the fence among the open plugins that claim it. The one the person chose keeps it while it is installed,
/// even closed. With nobody chosen only Tisty's own takes it: another draws nothing until the person says so.
pub fn drawer<'a>(
    claimants: &[&'a str],
    chosen: Option<&str>,
    installed: impl Fn(&str) -> bool,
) -> Option<&'a str> {
    if let Some(chosen) = chosen {
        if let Some(open) = claimants.iter().find(|one| **one == chosen) {
            return Some(open);
        }
        if installed(chosen) {
            return None;
        }
    }
    claimants
        .iter()
        .find(|one| RESERVED_IDS.contains(one))
        .copied()
}

#[cfg(test)]
#[path = "fences_test.rs"]
mod tests;
