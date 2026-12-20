use serde::Serialize;
use serde_json::Value;
use tisty_plugin::targets::{self, Bases, MOST};

use super::Refused;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Target {
    pub pattern: String,
    pub at: String,
    pub approved: bool,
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
) -> Result<Vec<Target>, Refused> {
    if asked.is_some_and(|asked| asked.iter().any(|one| !named.contains(one))) {
        return Err(Refused::Invalid);
    }
    Ok(named
        .iter()
        .filter(|one| asked.is_none_or(|asked| asked.contains(one)))
        .filter_map(|pattern| {
            let at = targets::shown(pattern, bases)?;
            Some(Target {
                pattern: pattern.clone(),
                at: at.to_string_lossy().into_owned(),
                approved: approved.contains(pattern),
            })
        })
        .collect())
}

#[cfg(test)]
#[path = "plugin_bridge_asked_test.rs"]
mod tests;
