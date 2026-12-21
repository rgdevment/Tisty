use serde::{Deserialize, Serialize};

use crate::Refusal;
use crate::contributes::{Command, bad, entry, key_well_formed, keyed};
use crate::documents::{DocumentType, Mode};
use crate::manifest::{Permission, Reach, id_well_formed};
use crate::record::Installed;

pub const OWN: &str = "ui.sheets";
pub const OTHERS: &str = "ui.sheets.others";

const KIND: &str = "sheets";
const MOST: usize = 5;
const MOST_CHOICES: usize = 3;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Layout {
    Own,
    Days,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Sheet {
    pub kind: String,
    pub entry: String,
    pub layout: Layout,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub menu: Vec<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct SaidSheet {
    kind: String,
    entry: String,
    layout: Layout,
    #[serde(default)]
    menu: Vec<String>,
}

/// The plugin a kind belongs to by its name; none for one of Tisty's.
pub fn owner_of(kind: &str) -> Option<&str> {
    kind.split_once('/').map(|(owner, _)| owner)
}

pub fn permission_for(plugin: &str, kind: &str) -> &'static str {
    match owner_of(kind) == Some(plugin) {
        true => OWN,
        false => OTHERS,
    }
}

pub(crate) fn kind_fits(kind: &str) -> bool {
    match kind.split_once('/') {
        Some((owner, name)) => id_well_formed(owner) && key_well_formed(name),
        None => key_well_formed(kind),
    }
}

// A permission with no sheet behind it would let an update bring one without the person hearing of it.
fn asked_for_nothing(
    plugin: &str,
    said: &[SaidSheet],
    permissions: &[Permission],
) -> Option<Refusal> {
    permissions.iter().find_map(|one| {
        let Reach::Kind(kind) = &one.reach else {
            return None;
        };
        let fits = one.rule.id == permission_for(plugin, kind)
            && said.iter().any(|sheet| sheet.kind == *kind);
        (!fits).then(|| Refusal::Unfitting {
            id: one.rule.id.to_owned(),
            field: "kind",
        })
    })
}

pub(crate) fn read(
    said: Vec<SaidSheet>,
    plugin: &str,
    documents: &[DocumentType],
    permissions: &[Permission],
    commands: &[Command],
) -> Result<Vec<Sheet>, Refusal> {
    if let Some(why) = asked_for_nothing(plugin, &said, permissions) {
        return Err(why);
    }
    keyed(said, KIND, MOST, |one| {
        if !kind_fits(&one.kind) {
            return Err(bad(KIND, &one.kind, "its kind is not the name of a type"));
        }
        let permission = permission_for(plugin, &one.kind);
        let own = documents.iter().find(|other| other.kind == one.kind);
        if permission == OWN && own.is_none() {
            return Err(bad(
                KIND,
                &one.kind,
                "it shows a type the plugin does not declare",
            ));
        }
        let asked = permissions.iter().any(|other| {
            other.rule.id == permission && other.reach == Reach::Kind(one.kind.clone())
        });
        if !asked {
            return Err(Refusal::ContributionUnasked {
                kind: KIND,
                permission,
            });
        }
        let undated = own.is_some_and(|other| other.write.mode != Mode::AppendDated);
        if one.layout == Layout::Days && undated {
            return Err(bad(
                KIND,
                &one.kind,
                "only a type written by days is drawn by days",
            ));
        }
        if one.menu.len() > MOST_CHOICES {
            return Err(bad(KIND, &one.kind, "its menu has more than 3 commands"));
        }
        let known = |id: &String| commands.iter().any(|command| command.id == *id);
        if !one.menu.iter().all(known) {
            return Err(bad(
                KIND,
                &one.kind,
                "its menu names a command the plugin does not declare",
            ));
        }
        Ok((
            one.kind.clone(),
            Sheet {
                entry: entry(one.entry, KIND, &one.kind)?,
                kind: one.kind,
                layout: one.layout,
                menu: one.menu,
            },
        ))
    })
}

pub fn may_show(record: &Installed, kind: &str) -> bool {
    let wanted = (
        permission_for(&record.id, kind),
        Reach::Kind(kind.to_owned()),
    );
    record.granted.iter().any(|grant| {
        (grant.id.as_str(), &grant.reach) == (wanted.0, &wanted.1) && record.within_ceiling(grant)
    })
}

#[cfg(test)]
#[path = "sheets_test.rs"]
mod tests;
