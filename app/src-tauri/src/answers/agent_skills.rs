use std::collections::BTreeSet;
use std::path::PathBuf;
use std::sync::Mutex;

use tisty_core::Op;
use tisty_core::api::syncing::agents::{self, Card, Endings, GLOBAL, Kind, Ledger};
use tisty_core::event::{DeviceId, Filed};
use tisty_core::model::DocId;

use super::agent_docs::{global_made, named};
use super::agent_rewrite::{approved, put_back};
use super::agents_homes::Rooms;
use super::agents_sync::{bodies, here, homes, joined_here, rewritten, root_of, round_now};
use crate::wiring::agents::{self as places, Homes, Readers};
use crate::wiring::shared_skills;
use crate::{Answer, Refusal, Session, held};
use tisty_core::api::documents::docs;

const SKILL_FILE: &str = "SKILL.md";
const WHOM: [&str; 3] = [GLOBAL, "claude", shared_skills::LEVEL];
const NAME_AT_MOST: usize = 64;

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlanRow {
    pub folder: String,
    pub readers: Vec<String>,
    pub change: &'static str,
}

fn card_for(level: &str, name: &str) -> Card {
    Card {
        level: level.to_string(),
        kind: Kind::Skill,
        name: format!("{name}/{SKILL_FILE}"),
        endings: Endings::Lf,
        bom: false,
        open_end: false,
        computer: None,
        trigger: None,
    }
}

fn whom_fits(level: &str) -> bool {
    WHOM.contains(&level) || shared_skills::LEVELS.contains(&level)
}

fn same_whom(one: &str, other: &str) -> bool {
    let shared = |level: &str| shared_skills::LEVELS.contains(&level);
    one == other || (shared(one) && shared(other))
}

pub(crate) fn name_fits(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= NAME_AT_MOST
        && !name.starts_with('-')
        && !name.ends_with('-')
        && name
            .chars()
            .all(|one| one.is_ascii_lowercase() || one.is_ascii_digit() || one == '-')
}

pub(crate) fn plan(
    homes: &Homes,
    readers: &Readers,
    name: &str,
    from: Option<&str>,
    to: &str,
) -> Vec<PlanRow> {
    let copies = |level: &str| places::copies(homes, readers, &card_for(level, name));
    let before = from.map(copies).unwrap_or_default();
    let after = copies(to);
    let row = |(folder, ids): &(PathBuf, Vec<&'static str>), change: &'static str| PlanRow {
        folder: places::shown_home(homes, folder),
        readers: ids.iter().copied().map(named).collect(),
        change,
    };
    let kept = |folder: &PathBuf, all: &[(PathBuf, Vec<&'static str>)]| {
        all.iter().any(|(one, _)| agents::same_file(one, folder))
    };
    let mut rows: Vec<PlanRow> = after
        .iter()
        .map(|one| match kept(&one.0, &before) {
            true => row(one, "="),
            false => row(one, "+"),
        })
        .collect();
    rows.extend(
        before
            .iter()
            .filter(|one| !kept(&one.0, &after))
            .map(|one| row(one, "-")),
    );
    rows
}

fn readers_here(session: &Session) -> Readers {
    Ledger::open(session.paths.data(), &here()).readers()
}

#[tauri::command(async)]
pub fn agents_skill_plan(
    session: tauri::State<'_, Mutex<Session>>,
    name: String,
    from: Option<String>,
    to: String,
) -> Answer<Vec<PlanRow>> {
    let homes = homes()?;
    Ok(planned(&session, &homes, &name, from.as_deref(), &to))
}

pub(crate) fn planned(
    session: &Mutex<Session>,
    homes: &Homes,
    name: &str,
    from: Option<&str>,
    to: &str,
) -> Vec<PlanRow> {
    let readers = readers_here(&held(session));
    let name = match name_fits(name) {
        true => name,
        false => "skill",
    };
    plan(homes, &readers, name, from, to)
}

fn taken(session: &Session, name: &str, computer: Option<&DeviceId>) -> bool {
    bodies(session)
        .iter()
        .filter_map(|(_, body)| Card::of(body))
        .any(|card| {
            card.kind == Kind::Skill
                && card.computer.as_ref() == computer
                && agents::skill_of(&card.name).eq_ignore_ascii_case(name)
        })
}

const YAML_WORDS: [&str; 9] = ["y", "n", "yes", "no", "true", "false", "on", "off", "null"];

fn scalar(said: &str) -> String {
    let said = said.split_whitespace().collect::<Vec<_>>().join(" ");
    let plain = said.starts_with(char::is_alphabetic)
        && !YAML_WORDS
            .iter()
            .any(|word| said.eq_ignore_ascii_case(word))
        && !said.contains([
            ':', '#', '"', '\'', '\\', '[', ']', '{', '}', '&', '*', '!', '|', '>', '%', '@', '`',
        ]);
    match plain {
        true => said,
        false => format!("'{}'", said.replace('\'', "''")),
    }
}

fn skeleton(name: &str, about: &str) -> String {
    format!(
        "---\nname: {}\ndescription: {}\n---\n",
        scalar(name),
        scalar(about)
    )
}

pub(crate) fn seeded(
    session: &Session,
    name: &str,
    about: &str,
    level: &str,
    computer: Option<&DeviceId>,
) -> Answer<String> {
    if !WHOM.contains(&level) || !name_fits(name) {
        return Err(Refusal::of("agentSkillName"));
    }
    if about.trim().is_empty() {
        return Err(Refusal::of("agentSkillAbout"));
    }
    if taken(session, name, computer) {
        return Err(Refusal::about("agentSkillTaken", name.to_string()));
    }
    let file = skeleton(name, about);
    agents::doc_of(
        level,
        Kind::Skill,
        &format!("{name}/{SKILL_FILE}"),
        file.as_bytes(),
    )
    .map_err(|e| Refusal::about("cannotWrite", e.to_string()))
}

pub(crate) fn skill_made(
    session: &mut Session,
    name: &str,
    about: &str,
    level: &str,
    here: bool,
) -> Answer<docs::Doc> {
    let me = session.store.device().clone();
    let seed = seeded(session, name, about, level, here.then_some(&me))?;
    let (seed, folder) = match here {
        false => (seed, global_made(session)?),
        true => {
            let root = root_of(&session.state).ok_or_else(|| Refusal::of("noSuchFolder"))?;
            let mut rooms = Rooms::of(&session.state, root, &me);
            let into = rooms.of_assistant(&session.state, level);
            if !rooms.ops.is_empty() {
                session.commit_all(rooms.ops).map_err(|e| {
                    crate::or_behind(&e, Refusal::about("cannotWrite", e.to_string()))
                })?;
            }
            crate::folder_open(&session.state, into, true)?;
            super::placing::may_make(
                session,
                Some(into),
                None,
                tisty_core::api::documents::places::Making::Doc,
            )?;
            let seed =
                agents::meant_for(&seed, Some(&me)).ok_or_else(|| Refusal::of("agentSkillName"))?;
            (seed, into)
        }
    };
    super::papers::made_with(session, Some(folder), None, &seed)
}

#[tauri::command(async)]
pub fn agents_skill_new(
    session: tauri::State<'_, Mutex<Session>>,
    name: String,
    about: String,
    level: String,
    here: bool,
) -> Answer<docs::Doc> {
    skill_started(&mut held(&session), &name, &about, &level, here)
}

pub(crate) fn skill_started(
    session: &mut Session,
    name: &str,
    about: &str,
    level: &str,
    here: bool,
) -> Answer<docs::Doc> {
    joined_here(session)?;
    let made = skill_made(session, name, about, level, here)?;
    if let Ok(homes) = homes() {
        let mut ledger = Ledger::open(session.paths.data(), &super::agents_sync::here());
        round_now(session, &homes, &mut ledger);
    }
    Ok(made)
}

fn skill_docs(session: &Session, file: &str) -> Option<(Card, Vec<(String, String)>)> {
    let all = bodies(session);
    let card = all
        .iter()
        .find(|(one, _)| one == file)
        .and_then(|(_, body)| Card::of(body))
        .filter(|card| card.kind == Kind::Skill)?;
    let skill = agents::skill_of(&card.name).to_lowercase();
    let docs = all
        .into_iter()
        .filter(|(_, body)| {
            Card::of(body).is_some_and(|one| {
                one.kind == Kind::Skill
                    && one.computer == card.computer
                    && same_whom(&one.level, &card.level)
                    && agents::skill_of(&one.name).to_lowercase() == skill
            })
        })
        .collect();
    Some((card, docs))
}

fn id_of(session: &Session, file: &str) -> Option<DocId> {
    session
        .state
        .docs
        .values()
        .find(|one| one.file == file)
        .map(|one| one.id)
}

fn reach_meets(one: &str, other: &str) -> bool {
    one == GLOBAL || other == GLOBAL || same_whom(one, other)
}

fn clashes(session: &Session, card: &Card, moved: &[(String, String)], to: &str) -> bool {
    let skill = agents::skill_of(&card.name);
    bodies(session)
        .iter()
        .filter(|(file, _)| !moved.iter().any(|(one, _)| one == file))
        .filter_map(|(_, body)| Card::of(body))
        .any(|one| {
            one.kind == Kind::Skill
                && one.computer == card.computer
                && agents::skill_of(&one.name).eq_ignore_ascii_case(skill)
                && reach_meets(&one.level, to)
        })
}

/// A skill read whole, and what each of its documents would say at another level.
pub(crate) struct Moving {
    pub(crate) card: Card,
    pub(crate) docs: Vec<(String, String)>,
    pub(crate) rewrites: Vec<(String, String)>,
}

pub(crate) fn moving(session: &Session, file: &str, to: &str) -> Answer<Option<Moving>> {
    if !whom_fits(to) {
        return Err(Refusal::of("agentSkillName"));
    }
    let (card, docs) = skill_docs(session, file).ok_or_else(|| Refusal::of("agentNoCard"))?;
    if same_whom(&card.level, to) {
        return Ok(None);
    }
    if clashes(session, &card, &docs, to) {
        let skill = agents::skill_of(&card.name).to_string();
        return Err(Refusal::about("agentSkillTaken", skill));
    }
    let rewrites = docs
        .iter()
        .map(|(one, body)| agents::leveled(body, to).map(|now| (one.clone(), now)))
        .collect::<Option<Vec<_>>>()
        .ok_or_else(|| Refusal::of("agentSkillName"))?;
    Ok(Some(Moving {
        card,
        docs,
        rewrites,
    }))
}

pub(crate) fn whom_changed(session: &mut Session, file: &str, to: &str) -> Answer<()> {
    let Some(one) = moving(session, file, to)? else {
        return Ok(());
    };
    let was: Vec<Was> = one
        .docs
        .iter()
        .zip(&one.rewrites)
        .map(|(doc, (_, now))| Was::of(session, doc, now))
        .collect();
    whole(session, &was, |session| {
        for (file, now) in &one.rewrites {
            rewritten(session, file, now)?;
        }
        let ops = rehomed(session, &one, to);
        if ops.is_empty() {
            return Ok(());
        }
        session
            .commit_all(ops)
            .map_err(|e| crate::or_behind(&e, Refusal::about("cannotWrite", e.to_string())))
    })
}

pub(crate) struct Was {
    file: String,
    body: String,
    approved: bool,
    wrote: String,
}

impl Was {
    pub(crate) fn of(session: &Session, (file, body): &(String, String), now: &str) -> Self {
        Self {
            file: file.clone(),
            body: body.clone(),
            approved: approved(session, file, body),
            wrote: docs::print_of_text(&docs::settled(now)),
        }
    }

    fn back(&self, session: &mut Session) -> Answer<()> {
        let now = docs::read(&session.paths.docs(), &self.file)
            .map_err(|e| Refusal::about("cannotWrite", e.to_string()))?;
        // Words that are not the ones this change wrote are someone else's, and stay.
        if docs::print_of_text(&now) != self.wrote {
            return Ok(());
        }
        put_back(session, &self.file, &self.body, self.approved)
    }
}

// A skill split between two levels is taken for two, so a change that stops half way goes back to how it was.
pub(crate) fn whole(
    session: &mut Session,
    was: &[Was],
    change: impl FnOnce(&mut Session) -> Answer<()>,
) -> Answer<()> {
    let done = change(session);
    if done.is_err() {
        for one in was {
            if let Err(why) = one.back(session) {
                tisty_core::witness::warn(
                    tisty_core::witness::channel::AGENT,
                    "a file of a skill could not go back to how it was before a change that failed",
                    &[("why", tisty_core::witness::Fact::Why(why.code.to_string()))],
                );
            }
        }
    }
    done
}

/// A skill of this computer alone sits in the folder of its level; one for all of them stays where it is.
pub(crate) fn rehomed(session: &Session, one: &Moving, to: &str) -> Vec<Op> {
    let me = session.store.device();
    let own = one.card.computer.as_ref() == Some(me);
    let Some(root) = root_of(&session.state).filter(|_| own) else {
        return Vec::new();
    };
    let mut rooms = Rooms::of(&session.state, root, me);
    let into = rooms.of_assistant(&session.state, to);
    let mut ops = rooms.ops;
    ops.extend(
        one.docs
            .iter()
            .filter_map(|(file, _)| id_of(session, file))
            .map(|id| Op::DocMove {
                id,
                d: Filed {
                    folder: Some(Some(into)),
                    page_of: None,
                    order: None,
                },
            }),
    );
    ops
}

fn changed_round(session: &Session) {
    if let Ok(homes) = homes() {
        let mut ledger = Ledger::open(session.paths.data(), &here());
        round_now(session, &homes, &mut ledger);
    }
}

#[tauri::command(async)]
pub fn agents_skill_whom(
    session: tauri::State<'_, Mutex<Session>>,
    file: String,
    level: String,
) -> Answer<()> {
    let mut session = held(&session);
    joined_here(&mut session)?;
    whom_changed(&mut session, &file, &level)?;
    changed_round(&session);
    Ok(())
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Short {
    pub name: String,
    pub file: String,
    pub readers: Vec<String>,
}

pub(crate) fn short_of_claude(session: &Session, homes: &Homes) -> Vec<Short> {
    if !homes.detected().iter().any(|one| one.id == "claude") {
        return Vec::new();
    }
    let me = session.store.device().clone();
    let cards: Vec<(String, Card)> = bodies(session)
        .into_iter()
        .filter_map(|(file, body)| Some((file, Card::of(&body)?)))
        .filter(|(file, card)| {
            !agents::builtin(file)
                && card.kind == Kind::Skill
                && card.computer.as_ref().is_none_or(|one| *one == me)
        })
        .collect();
    let claudes: BTreeSet<String> = cards
        .iter()
        .filter(|(_, card)| card.level == "claude")
        .map(|(_, card)| agents::skill_of(&card.name).to_lowercase())
        .collect();
    let readers = Readers::new();
    let mut seen = BTreeSet::new();
    cards
        .iter()
        .filter(|(_, card)| card.computer.is_none() && shared_skills::shared(card))
        .filter(|(_, card)| {
            card.name
                .to_lowercase()
                .ends_with(&SKILL_FILE.to_lowercase())
        })
        .filter(|(_, card)| {
            let skill = agents::skill_of(&card.name).to_lowercase();
            !claudes.contains(&skill) && seen.insert(skill)
        })
        .map(|(file, card)| Short {
            name: agents::skill_of(&card.name).to_string(),
            file: file.clone(),
            readers: places::copies(homes, &readers, card)
                .into_iter()
                .flat_map(|(_, ids)| ids)
                .map(named)
                .collect(),
        })
        .collect()
}

#[tauri::command(async)]
pub fn agents_skills_short(session: tauri::State<'_, Mutex<Session>>) -> Answer<Vec<Short>> {
    let homes = homes()?;
    Ok(short_here(&held(&session), &homes, &here()))
}

pub(crate) fn short_here(session: &Session, homes: &Homes, here: &str) -> Vec<Short> {
    if !Ledger::open(session.paths.data(), here).consented() {
        return Vec::new();
    }
    short_of_claude(session, homes)
}

#[tauri::command(async)]
pub fn agents_skills_to_all(
    session: tauri::State<'_, Mutex<Session>>,
    files: Vec<String>,
) -> Answer<()> {
    let mut session = held(&session);
    joined_here(&mut session)?;
    for file in &files {
        whom_changed(&mut session, file, GLOBAL)?;
    }
    changed_round(&session);
    Ok(())
}
