use std::collections::BTreeMap;

use serde::Serialize;
use tisty_plugin::locale::{self, Locales};
use tisty_plugin::manifest::{Permission, Reach};
use tisty_plugin::permission::{Narrowing, rule_of};
use tisty_plugin::record::Grant;
use tisty_plugin::runs::Stated;

use super::class_name;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Asked {
    pub(super) key: String,
    id: String,
    required: bool,
    class: &'static str,
    changes_tisty: bool,
    reach: Reach,
    chosen: Option<&'static str>,
    within: Option<String>,
    /// Why it asks, in its author's own words; none on what the person already gave it.
    why: Option<String>,
    /// The same by language, where its package says it: the window shows it in the one it speaks.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    whys: BTreeMap<String, String>,
}

pub(super) fn chosen_as(id: &str, reach: &Reach) -> Option<&'static str> {
    if matches!(reach, Reach::Diary | Reach::Root(_)) {
        return None;
    }
    match rule_of(id)?.narrowing {
        Narrowing::OptionalList => Some("list"),
        Narrowing::OptionalFolder => Some("folder"),
        Narrowing::Nothing
        | Narrowing::RequiredHosts
        | Narrowing::RequiredEvent
        | Narrowing::RequiredType => None,
    }
}

// A manifest may ask one permission twice with another reach, so the window names each by both.
pub fn key_of(id: &str, reach: &Reach) -> String {
    format!("{id} {}", serde_json::to_string(reach).unwrap_or_default())
}

pub(super) fn asked(permission: &Permission, locales: &Locales) -> Asked {
    Asked {
        key: key_of(permission.rule.id, &permission.reach),
        id: permission.rule.id.to_owned(),
        required: permission.required,
        class: class_name(permission.rule.class),
        changes_tisty: permission.rule.changes_tisty,
        reach: permission.reach.clone(),
        chosen: chosen_as(permission.rule.id, &permission.reach),
        within: None,
        why: Some(permission.why.clone()),
        whys: locale::whys(locales, permission.rule.id, &permission.reach),
    }
}

pub(super) fn granted(grant: &Grant) -> Asked {
    let rule = rule_of(&grant.id);
    Asked {
        key: key_of(&grant.id, &grant.reach),
        id: grant.id.clone(),
        required: grant.required,
        class: rule.map_or("critical", |rule| class_name(rule.class)),
        changes_tisty: rule.is_some_and(|rule| rule.changes_tisty),
        reach: grant.reach.clone(),
        chosen: chosen_as(&grant.id, &grant.reach),
        within: grant.within.clone(),
        why: None,
        whys: BTreeMap::new(),
    }
}

pub(super) fn offered(grant: &Grant, stated: &Stated, locales: &Locales) -> Asked {
    Asked {
        why: stated.why(grant).map(str::to_owned),
        whys: locale::whys(locales, &grant.id, &grant.reach),
        ..granted(grant)
    }
}
