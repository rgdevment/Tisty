use serde::Serialize;
use serde_json::Value;
use tisty_plugin::record::Installed;
use tisty_plugin::targets::{self, Bases, MOST};

use super::Refused;
use super::lacks::Doors;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Target {
    pub pattern: String,
    pub at: String,
    pub approved: bool,
    /// The other patterns asked with it whose yes reaches this one too.
    pub inside: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Approval {
    pub pattern: String,
    /// None when this computer has no such place now.
    pub at: Option<String>,
    /// The other approved patterns that reach this one too: taking back this one alone cuts nothing off.
    pub inside: Vec<String>,
}

pub fn patterns(args: &Value) -> Result<Option<Vec<String>>, Refused> {
    let said = match &args["patterns"] {
        Value::Null => return Ok(None),
        Value::Array(said) if said.len() <= MOST => said,
        _ => return Err(Refused::Invalid),
    };
    said.iter()
        .map(|one| one.as_str().map(str::to_owned))
        .collect::<Option<Vec<_>>>()
        .map(Some)
        .ok_or(Refused::Invalid)
}

// Only among what the installed package names, and only what this computer has a place for.
pub fn targets(
    named: &[String],
    approved: &[String],
    asked: Option<&[String]>,
    bases: &Bases<'_>,
    doors: &Doors,
) -> Result<Vec<Target>, Refused> {
    if asked.is_some_and(|asked| asked.iter().any(|one| !named.contains(one))) {
        return Err(Refused::Invalid);
    }
    let wanted = |one: &&String| asked.is_none_or(|asked| asked.contains(one));
    let covers = |one: &String, other: &String| targets::covers(one, other, bases.case);
    let unasked = |one: &String| {
        targets::starts(std::slice::from_ref(one), bases)
            .iter()
            .any(|(_, at)| doors.unasked(bases.home, at).is_some())
    };
    Ok(named
        .iter()
        .filter(wanted)
        .filter(|pattern| !targets::only_own(pattern, bases))
        .filter_map(|pattern| {
            let at = targets::shown(pattern, bases)?;
            Some(Target {
                pattern: pattern.clone(),
                at: at.to_string_lossy().into_owned(),
                approved: approved.iter().any(|one| covers(one, pattern)) && !unasked(pattern),
                inside: named
                    .iter()
                    .filter(wanted)
                    .filter(|one| *one != pattern && covers(one, pattern))
                    .cloned()
                    .collect(),
            })
        })
        .collect())
}

/// Where each approved pattern is on this computer, for the person to see and take back.
pub fn approved(record: &Installed, bases: &Bases<'_>) -> Vec<Approval> {
    let place = |pattern: &String| Approval {
        pattern: pattern.clone(),
        at: targets::shown(pattern, bases).map(|at| at.to_string_lossy().into_owned()),
        inside: record
            .linked
            .iter()
            .filter(|one| *one != pattern && targets::covers(one, pattern, bases.case))
            .cloned()
            .collect(),
    };
    record.linked.iter().map(place).collect()
}

#[cfg(test)]
#[path = "plugin_bridge_asked_test.rs"]
mod tests;
