//! The types of document plugins declare: what each proposes, and what the person decides for it.

use std::collections::BTreeMap;
use std::path::Path;
use std::sync::Mutex;

use jiff::Timestamp;
use serde::Serialize;
use tisty_core::api::documents::policy::{Declared, Effective, POLICY_FROM, Word, marked, of};
use tisty_core::{Op, State};
use tisty_plugin::api::SERVED;
use tisty_plugin::approved;
use tisty_plugin::backing::Backs;
use tisty_plugin::documents::{Agents, Plugins, Proposal, Share, misnamed};
use tisty_plugin::locale;
#[cfg(not(tisty_flag = "plugins"))]
use tisty_plugin::package::Package;
#[cfg(not(tisty_flag = "plugins"))]
use tisty_plugin::record::Installed;
use tisty_plugin::record::RECORDS;

use super::policies::{behind, may_choose};
#[cfg(tisty_flag = "plugins")]
use crate::plugin_bundled::backs_at;
use crate::{Answer, Refusal, Session, held};

#[cfg(not(tisty_flag = "plugins"))]
fn backs_at(home: &Path) -> impl Fn(&Installed, &Package) -> bool + '_ {
    tisty_plugin::backing::judging(home, &[])
}

#[derive(Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TypeRow {
    pub kind: String,
    /// What its plugin calls it, from the manifest and by language; none for a type its plugin no longer declares here.
    pub title: Option<String>,
    pub titles: BTreeMap<String, String>,
    /// Nobody declares it here now: its plugin is off, stopped, changed, removed or was never on this computer.
    pub plugin: Option<String>,
    pub proposed: Option<Proposal>,
    pub decided: bool,
    pub rules: Proposal,
}

#[derive(Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DocumentTypes {
    pub types: Vec<TypeRow>,
    pub from: Option<String>,
    pub behind: Vec<String>,
}

fn said(rules: Effective) -> Proposal {
    use tisty_core::api::documents::policy;
    let counted = [
        ("brain", rules.indices.brain),
        ("alike", rules.indices.alike),
        ("review", rules.indices.review),
        ("forgotten", rules.indices.forgotten),
    ];
    Proposal {
        agents: Some(match rules.agents {
            policy::Agents::Closed => Agents::Closed,
            policy::Agents::Ask => Agents::Ask,
            policy::Agents::Open => Agents::Open,
        }),
        share: Some(match rules.share {
            policy::Share::Never => Share::Never,
            policy::Share::Yes => Share::Yes,
        }),
        plugins: Some(match rules.plugins {
            policy::Plugins::Hidden => Plugins::Hidden,
            policy::Plugins::Own => Plugins::Own,
            policy::Plugins::Visible => Plugins::Visible,
        }),
        indices: Some(
            counted
                .iter()
                .filter(|(_, on)| *on)
                .map(|(name, _)| (*name).to_owned())
                .collect(),
        ),
        notes: Some(rules.notes),
    }
}

struct Declaring {
    plugin: String,
    title: Option<String>,
    titles: BTreeMap<String, String>,
    proposed: Proposal,
}

fn declared(cache: &Path, community: bool, backs: Backs<'_>) -> BTreeMap<String, Declaring> {
    let Ok(entries) = std::fs::read_dir(cache.join(RECORDS)) else {
        return BTreeMap::new();
    };
    entries
        .flatten()
        .filter_map(|entry| {
            let path = entry.path();
            let id = path.file_stem()?.to_str()?;
            approved::let_in(cache, id, SERVED, community, backs)
        })
        .flat_map(|(record, manifest, package)| {
            let locales = locale::read(&manifest, &package).unwrap_or_default();
            manifest.documents.into_iter().map(move |one| {
                let titles = locales
                    .iter()
                    .filter_map(|(tongue, said)| {
                        let title = said.documents.get(&one.kind)?;
                        Some((tongue.clone(), title.clone()))
                    })
                    .collect();
                let declaring = Declaring {
                    plugin: record.name.clone(),
                    title: one.title,
                    titles,
                    proposed: one.policy,
                };
                (one.kind, declaring)
            })
        })
        .collect()
}

fn rows(state: &State, mut declared: BTreeMap<String, Declaring>) -> Vec<TypeRow> {
    let mut kinds: Vec<String> = declared.keys().cloned().collect();
    kinds.extend(marked::chosen(state).map(str::to_owned));
    kinds.sort();
    kinds.dedup();
    kinds
        .into_iter()
        .map(|kind| {
            let declaring = declared.remove(&kind);
            let (plugin, title, titles, proposed) = match declaring {
                Some(one) => (Some(one.plugin), one.title, one.titles, Some(one.proposed)),
                None => (None, None, BTreeMap::new(), None),
            };
            TypeRow {
                plugin,
                title,
                titles,
                proposed,
                decided: state.policies.kinds.contains_key(&kind),
                rules: said(of(state, &kind)),
                kind,
            }
        })
        .collect()
}

pub(crate) fn read(session: &Session, now: Timestamp) -> DocumentTypes {
    let home = session.paths.plugins();
    read_by(session, now, &backs_at(&home))
}

fn read_by(session: &Session, now: Timestamp, backs: Backs<'_>) -> DocumentTypes {
    let community = session.config.community_plugins();
    DocumentTypes {
        types: rows(
            &session.state,
            declared(&session.paths.plugins(), community, backs),
        ),
        from: (now < POLICY_FROM).then(|| POLICY_FROM.to_string()),
        behind: behind(session),
    }
}

// A decision is whole: every axis is written, so none is left to whatever rules the rest of the documents later.
fn whole(decided: &Proposal) -> bool {
    decided.agents.is_some()
        && decided.share.is_some()
        && decided.plugins.is_some()
        && decided.notes.is_some()
        && decided
            .indices
            .as_deref()
            .is_some_and(|named| misnamed(named).is_none())
}

pub(crate) fn set(
    session: &mut Session,
    kind: &str,
    decided: &Proposal,
    now: Timestamp,
) -> Answer<()> {
    let home = session.paths.plugins();
    set_by(session, kind, decided, now, &backs_at(&home))
}

fn set_by(
    session: &mut Session,
    kind: &str,
    decided: &Proposal,
    now: Timestamp,
    backs: Backs<'_>,
) -> Answer<()> {
    let known = read_by(session, now, backs);
    let Some(row) = known.types.iter().find(|one| one.kind == kind) else {
        return Err(Refusal::of("typeGone"));
    };
    if !whole(decided) {
        return Err(Refusal::of("invalid"));
    }
    may_choose(session, now)?;
    let word = serde_json::to_value(decided).map_err(|_| Refusal::of("invalid"))?;
    let word = Word::from(word);
    if row.decided && session.state.policies.kinds.get(kind) == Some(&word.0) {
        return Ok(());
    }
    session.commit(Op::DocPolicy(Declared {
        kind: kind.to_owned(),
        d: word,
    }))?;
    Ok(())
}

#[tauri::command(async)]
pub fn document_types(session: tauri::State<'_, Mutex<Session>>) -> DocumentTypes {
    read(&held(&session), Timestamp::now())
}

#[tauri::command(async)]
pub fn document_type_decide(
    app: tauri::AppHandle,
    session: tauri::State<'_, Mutex<Session>>,
    kind: String,
    decided: Proposal,
) -> Answer<DocumentTypes> {
    let told = {
        let mut session = held(&session);
        let now = Timestamp::now();
        set(&mut session, &kind, &decided, now)?;
        read(&session, now)
    };
    super::papers::marks_once(app);
    Ok(told)
}

// Their types come from a plugin Tisty did not make.
#[cfg(all(test, tisty_flag = "community_plugins"))]
#[path = "document_types_test.rs"]
mod tests;
