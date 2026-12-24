use serde::{Deserialize, Serialize};

use crate::Refusal;
use crate::bridge::holds;
use crate::contributes::{ICONS, bad, keyed, title};
use crate::manifest::text_well_formed;
use crate::record::Installed;

pub const PERMISSION: &str = "ui.capture";

const KIND: &str = "captures";
pub(crate) const MOST: usize = 5;
// What a mode may hold its own words to, and what any of them takes at most: past it the words stay where they are.
pub const LONGEST: usize = 100_000;
const LONGEST_ANSWER: usize = 200;

/// A mode of the quick capture: the window, the keys and the field are Tisty's, and the plugin only gets what was kept.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Capture {
    pub id: String,
    pub title: String,
    pub icon: String,
    /// What the empty field asks.
    pub hint: String,
    /// Where what is written goes, in the words the person reads.
    pub to: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub most: Option<usize>,
}

#[derive(Deserialize)]
#[cfg_attr(feature = "contract", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub(crate) struct SaidCapture {
    id: String,
    title: String,
    icon: String,
    hint: String,
    to: String,
    #[serde(default)]
    most: Option<usize>,
}

pub(crate) fn read(said: Vec<SaidCapture>) -> Result<Vec<Capture>, Refusal> {
    keyed(said, KIND, MOST, |one| {
        if !ICONS.contains(&one.icon.as_str()) {
            return Err(bad(KIND, &one.id, "its icon is not one Tisty draws"));
        }
        if one.most.is_some_and(|most| !(1..=LONGEST).contains(&most)) {
            return Err(bad(
                KIND,
                &one.id,
                "the most it takes is not between 1 and 100,000 characters",
            ));
        }
        Ok((
            one.id.clone(),
            Capture {
                title: title(one.title, KIND, &one.id)?,
                hint: title(one.hint, KIND, &one.id)?,
                to: title(one.to, KIND, &one.id)?,
                icon: one.icon,
                most: one.most,
                id: one.id,
            },
        ))
    })
}

/// Why the words were not handed over. Whichever it is, they are still the person's.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kept {
    Denied,
    NoMode,
    Empty,
    TooLong,
}

/// The mode the words go to, only if it is this plugin's own and the person still lets it take them.
pub fn taking<'a>(
    record: &Installed,
    modes: &'a [Capture],
    mode: &str,
    text: &str,
) -> Result<&'a Capture, Kept> {
    if !holds(record, PERMISSION) {
        return Err(Kept::Denied);
    }
    let mode = modes
        .iter()
        .find(|one| one.id == mode)
        .ok_or(Kept::NoMode)?;
    if text.trim().is_empty() {
        return Err(Kept::Empty);
    }
    if text.chars().count() > mode.most.unwrap_or(LONGEST) {
        return Err(Kept::TooLong);
    }
    Ok(mode)
}

/// What a plugin says of why it did not keep the words, only if it may be shown in Tisty's window.
pub fn reason(said: &str) -> Option<&str> {
    text_well_formed(said, LONGEST_ANSWER).then_some(said)
}

#[cfg(test)]
#[path = "capture_test.rs"]
mod tests;
