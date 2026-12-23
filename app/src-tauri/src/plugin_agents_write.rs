use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::sync::{Mutex, PoisonError};

use serde::Serialize;
use serde_json::Value;
use tisty_core::api::documents::docs;
use tisty_core::api::syncing::agents::{self, Card, Gate, Kind, Ledger, Seen};
use tisty_core::api::syncing::linked as files;
use tisty_core::model::FolderId;
use tisty_core::{Op, State};
use tisty_plugin::bridge::{Kind as DocKind, Method, Target, reaches};
use tisty_plugin::manifest::Root;
use tisty_plugin::record::Installed;

use super::named;
use crate::answers::agent_docs::{global_folder, rule_for_all, rule_made};
use crate::answers::agent_rule_copy::{self, copying};
use crate::answers::agent_skills::{self, Moving};
use crate::answers::agents_draft::{Drafts, UNMADE};
use crate::answers::agents_foreseen::{self as foreseeing, Aside, Expected, Left, Touched};
use crate::answers::agents_sync::{self, bodies, gated};
use crate::answers::papers::writable;
use crate::plugin_bridge::proposed::{Looked, asked_for};
use crate::plugin_bridge::{Refused, admitted, doc_reached, folders_up, json as said};
use crate::wiring::agents::{self as places, Homes};
use crate::{Refusal, Session, held};

const DOCS: &str = "docs.read";
const OWN: &str = "tisty";
const ABOUT_AT_MOST: usize = 1_000;

#[derive(Debug, Clone, PartialEq, Eq)]
enum Wish {
    Here {
        file: String,
        here: bool,
    },
    Lead,
    Rule {
        to: String,
    },
    Copy {
        file: String,
        to: String,
    },
    Skill {
        name: String,
        about: String,
        to: String,
    },
    Move {
        file: String,
        to: String,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Rule {
    into: Option<String>,
    was: String,
    now: String,
}

/// A file of the change that stays as it is.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
struct Untouched {
    at: String,
    why: Left,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Change {
    wish: Wish,
    title: Option<String>,
    to: Option<String>,
    prints: BTreeMap<String, String>,
    loses: Vec<String>,
    touched: Vec<Touched>,
    rule: Option<Rule>,
    loose: Vec<String>,
    untouched: Vec<Untouched>,
    everywhere: bool,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase", tag = "kind", rename = "agents")]
struct Question {
    ticket: String,
    print: String,
    does: &'static str,
    title: Option<String>,
    to: Option<String>,
    loses: Vec<String>,
    rule: Option<Looked>,
    files: Vec<Reached>,
    loose: Vec<String>,
    untouched: Vec<Untouched>,
    everywhere: bool,
}

#[derive(Debug, Serialize)]
struct Reached {
    assistant: String,
    #[serde(flatten)]
    looked: Looked,
}

#[derive(Debug, Default, PartialEq, Eq, Serialize)]
pub struct Written {
    pub id: Option<String>,
    pub left: Vec<String>,
}

static WAITING: Mutex<BTreeMap<String, (String, Change)>> = Mutex::new(BTreeMap::new());

struct Desk<'a> {
    session: &'a Session,
    record: &'a Installed,
    homes: &'a Homes,
    ledger: Ledger,
    gate: Gate,
}

impl Wish {
    const fn does(&self) -> &'static str {
        match self {
            Self::Here { here: true, .. } => "applies",
            Self::Here { here: false, .. } => "leaves",
            Self::Lead => "leads",
            Self::Rule { .. } => "makes",
            Self::Copy { .. } => "copies",
            Self::Skill { .. } => "starts",
            Self::Move { .. } => "moves",
        }
    }

    const fn method(&self) -> Method {
        match self {
            Self::Here { .. } => Method::AgentsSetHere,
            Self::Lead => Method::AgentsAddLead,
            Self::Rule { .. } => Method::AgentsCreateRule,
            Self::Copy { .. } => Method::AgentsCopyRule,
            Self::Skill { .. } => Method::AgentsCreateSkill,
            Self::Move { .. } => Method::AgentsMoveSkill,
        }
    }
}

pub const fn answers(method: Method) -> bool {
    matches!(
        method,
        Method::AgentsSetHere
            | Method::AgentsAddLead
            | Method::AgentsCreateRule
            | Method::AgentsCopyRule
            | Method::AgentsCreateSkill
            | Method::AgentsMoveSkill
    )
}

pub fn answered(
    session: &Mutex<Session>,
    record: &Installed,
    homes: &Homes,
    here: &str,
    method: Method,
    args: &Value,
) -> Result<Value, Refused> {
    let wish = wished(method, args)?;
    let mut session = held(session);
    session.reload().map_err(|_| Refused::Failed)?;
    let desk = Desk::over(&session, record, homes, here);
    let Some(change) = desk.worked_out(wish)? else {
        return said(&Looked::Settled);
    };
    let ticket = ulid::Ulid::generate().to_string();
    let question = question(&ticket, homes, &change)?;
    waiting().insert(record.id.clone(), (ticket, change));
    said(&question)
}

fn wished(method: Method, args: &Value) -> Result<Wish, Refused> {
    let known: &[&str] = match method {
        Method::AgentsSetHere => &["id", "here"],
        Method::AgentsAddLead => &[],
        Method::AgentsCreateRule => &["to"],
        Method::AgentsCopyRule => &["id", "to"],
        Method::AgentsCreateSkill => &["name", "about", "to"],
        Method::AgentsMoveSkill => &["ids", "to"],
        _ => return Err(Refused::Unknown),
    };
    let all = args.as_object().ok_or(Refused::Invalid)?;
    if !all.keys().all(|key| known.contains(&key.as_str())) {
        return Err(Refused::Invalid);
    }
    let text = |key| Ok(named(args, key)?.ok_or(Refused::Invalid)?.to_owned());
    Ok(match method {
        Method::AgentsSetHere => Wish::Here {
            file: text("id")?,
            here: args["here"].as_bool().ok_or(Refused::Invalid)?,
        },
        Method::AgentsCreateRule => Wish::Rule { to: text("to")? },
        Method::AgentsCopyRule => Wish::Copy {
            file: text("id")?,
            to: text("to")?,
        },
        Method::AgentsCreateSkill => Wish::Skill {
            name: text("name")?,
            about: args["about"].as_str().ok_or(Refused::Invalid)?.to_owned(),
            to: text("to")?,
        },
        // One at a time: the person reads what moves of a skill, and a list would hide the second behind the first.
        Method::AgentsMoveSkill => match args["ids"].as_array().map(Vec::as_slice) {
            Some([Value::String(file)]) => Wish::Move {
                file: file.clone(),
                to: text("to")?,
            },
            _ => return Err(Refused::Invalid),
        },
        _ => Wish::Lead,
    })
}

fn question(ticket: &str, homes: &Homes, change: &Change) -> Result<Question, Refused> {
    let mut files = Vec::with_capacity(change.touched.len());
    for one in &change.touched {
        let does = match (&one.was, &one.will) {
            (None, _) => "makes",
            (Some(_), Some(_)) => "changes",
            (Some(_), None) => "removes",
        };
        files.push(Reached {
            assistant: called(&one.assistant),
            looked: asked_for(
                ticket,
                does,
                &one.at,
                None,
                (one.was.as_deref(), one.will.as_deref()),
            )?,
        });
    }
    let rule = match &change.rule {
        Some(rule) => {
            let words = |body: &str| agents::rendered(body).map_err(|_| Refused::Unfit);
            let (was, now) = (words(&rule.was)?, words(&rule.now)?);
            let sides = (Some(was.as_slice()), Some(now.as_slice()));
            Some(asked_for(ticket, "takes", Path::new(""), None, sides)?)
        }
        None => None,
    };
    let print = printed(homes, change);
    Ok(Question {
        ticket: ticket.to_owned(),
        print,
        does: change.wish.does(),
        title: change.title.clone(),
        to: change.to.clone(),
        loses: change.loses.clone(),
        rule,
        files,
        loose: change.loose.clone(),
        untouched: change.untouched.clone(),
        everywhere: change.everywhere,
    })
}

fn printed(homes: &Homes, change: &Change) -> String {
    let side = |bytes: &Option<Vec<u8>>| bytes.as_deref().map(files::printed).unwrap_or_default();
    let mut all = vec![format!("{:?}", change.wish)];
    for one in &change.touched {
        all.extend([
            places::shown_home(homes, &one.at),
            side(&one.was),
            side(&one.will),
        ]);
    }
    if let Some(rule) = &change.rule {
        all.push(docs::print_of_text(&rule.now));
    }
    files::printed(all.join("\0").as_bytes())
}

fn called(id: &str) -> String {
    places::assistant(id).map_or_else(|| id.to_owned(), |one| one.name.to_owned())
}

impl<'a> Desk<'a> {
    fn over(session: &'a Session, record: &'a Installed, homes: &'a Homes, here: &str) -> Self {
        let ledger = Ledger::open(session.paths.data(), here);
        let gate = gated(session, &ledger);
        Self {
            session,
            record,
            homes,
            ledger,
            gate,
        }
    }

    fn worked_out(&self, wish: Wish) -> Result<Option<Change>, Refused> {
        if !self.ledger.consented() {
            return Err(Refused::Closed);
        }
        match wish.clone() {
            Wish::Here { file, here } => self.choice(wish, &file, here),
            Wish::Lead => self.lead(wish),
            Wish::Rule { to } => self.made(wish, &to).map(Some),
            Wish::Copy { file, to } => self.copy(wish, &file, &to).map(Some),
            Wish::Skill { name, about, to } => self.skill(wish, &name, &about, &to).map(Some),
            Wish::Move { file, to } => self.moved(wish, &file, &to),
        }
    }

    fn choice(&self, wish: Wish, file: &str, here: bool) -> Result<Option<Change>, Refused> {
        let card = self.carried(file)?;
        if matches!(card.kind, Kind::Hook | Kind::Memory) {
            return Err(Refused::Unfit);
        }
        self.awake(&card.level)?;
        let seen = self.gate.seen(file).ok_or(Refused::Missing)?;
        if !stands_here(seen) {
            return Err(Refused::Unfit);
        }
        let one = foreseeing::here(self.session, self.homes, &self.ledger, file, here);
        if here && one.held.contains(file) {
            return Err(Refused::Unfit);
        }
        let already = match here {
            true => seen == Seen::Admitted,
            false => seen == Seen::DeclinedHere,
        };
        if already && one.touched.is_empty() {
            return Ok(None);
        }
        let title = Some(self.titled(file));
        let one = one.into();
        let untouched = match here {
            true => self.untouched(&one, &[file]),
            false => Vec::new(),
        };
        let mut change = self.over_files(wish, title, None, one)?;
        change.untouched = untouched;
        Ok(Some(change))
    }

    fn lead(&self, wish: Wish) -> Result<Option<Change>, Refused> {
        let one = foreseeing::led_again(self.session, self.homes, &self.ledger);
        match one.touched.is_empty() {
            true => Ok(None),
            false => self.over_files(wish, None, None, one.into()).map(Some),
        }
    }

    fn made(&self, wish: Wish, to: &str) -> Result<Change, Refused> {
        let level = self.rules_of(to)?;
        self.globals_reached()?;
        if to != agents::GLOBAL && rule_for_all(self.session, to).is_none() {
            return Err(Refused::Unfit);
        }
        Ok(Change {
            wish,
            title: None,
            to: level,
            prints: BTreeMap::new(),
            loses: Vec::new(),
            touched: Vec::new(),
            rule: None,
            loose: Vec::new(),
            untouched: Vec::new(),
            everywhere: false,
        })
    }

    fn copy(&self, wish: Wish, file: &str, to: &str) -> Result<Change, Refused> {
        self.carried(file)?;
        if !self.gate.seen(file).is_some_and(stands_here) {
            return Err(Refused::Unfit);
        }
        let level = self.rules_of(to)?;
        let copying =
            copying(self.session, self.homes, file, to).map_err(|why| match why.code {
                "agentNoPlace" => Refused::Missing,
                "cannotWrite" => Refused::Failed,
                _ => Refused::Unfit,
            })?;
        let drafts = match &copying.into {
            Some(into) => {
                self.carried(into)?;
                self.free(into)?;
                Drafts::over(self.session).rewritten(into, &copying.now)
            }
            None => Drafts::over(self.session).made(&copying.now, self.globals_reached()?),
        };
        let one = self.expected(&drafts);
        let untouched = self.untouched(&one, &[copying.into.as_deref().unwrap_or(UNMADE)]);
        let mut change = self.over_files(wish, Some(self.titled(file)), level, one)?;
        change.untouched = untouched;
        for one in std::iter::once(file).chain(copying.into.as_deref()) {
            change.prints.insert(one.to_owned(), self.print_of(one)?);
        }
        change.rule = Some(Rule {
            into: copying.into,
            was: copying.was,
            now: copying.now,
        });
        Ok(change)
    }

    fn skill(&self, wish: Wish, name: &str, about: &str, to: &str) -> Result<Change, Refused> {
        let level = self.rules_of(to)?;
        let global = self.globals_reached()?;
        let one_line = !about.contains(['\n', '\r']) && about.chars().count() <= ABOUT_AT_MOST;
        if !one_line || !agent_skills::name_fits(name) {
            return Err(Refused::Invalid);
        }
        if own(name) || tisty_core::agent::secret_in(about.as_bytes()).is_some() {
            return Err(Refused::Unfit);
        }
        let seed = agent_skills::seeded(self.session, name, about, to, None).map_err(|why| {
            match why.code {
                "agentSkillTaken" => Refused::Unfit,
                "cannotWrite" => Refused::Failed,
                _ => Refused::Invalid,
            }
        })?;
        let one = self.expected(&Drafts::over(self.session).made(&seed, global));
        // Where other words stand under that name, they would stay and the skill would start apart from them.
        let of_it = |one: &&Aside| one.files.iter().any(|file| file == UNMADE);
        let mut places = one.aside.iter().filter(of_it);
        if places.any(|one| one.why == Left::Asks) {
            return Err(Refused::Unfit);
        }
        let untouched = self.untouched(&one, &[UNMADE]);
        let mut change = self.over_files(wish, Some(name.to_owned()), level, one)?;
        change.untouched = untouched;
        change.everywhere = true;
        Ok(change)
    }

    fn moved(&self, wish: Wish, file: &str, to: &str) -> Result<Option<Change>, Refused> {
        let card = self.carried(file)?;
        if card.kind != Kind::Skill {
            return Err(Refused::Unfit);
        }
        self.awake(&card.level)?;
        let level = self.rules_of(to)?;
        let one = agent_skills::moving(self.session, file, to).map_err(|why| match why.code {
            "agentSkillTaken" => Refused::Unfit,
            _ => Refused::Invalid,
        })?;
        let Some(one) = one else {
            return Ok(None);
        };
        for (doc, _) in &one.docs {
            self.carried(doc)?;
            self.free(doc)?;
        }
        let ops = agent_skills::rehomed(self.session, &one, to);
        self.room_free(&ops)?;
        let drafts = one
            .rewrites
            .iter()
            .fold(Drafts::over(self.session), |all, (doc, now)| {
                all.rewritten(doc, now)
            })
            .told(ops);
        let expected = self.expected(&drafts);
        let docs: Vec<&str> = one.docs.iter().map(|(doc, _)| doc.as_str()).collect();
        let untouched = self.untouched(&expected, &docs);
        let title = Some(agents::skill_of(&card.name).to_owned());
        let mut change = self.over_files(wish, title, level, expected)?;
        change.untouched = untouched;
        for (doc, _) in &one.docs {
            change.prints.insert(doc.clone(), self.print_of(doc)?);
        }
        change.loose = self.left_loose(&one, to);
        change.everywhere = card.computer.is_none();
        Ok(Some(change))
    }

    fn untouched(&self, expected: &Expected, docs: &[&str]) -> Vec<Untouched> {
        let of_them = |file: &String| docs.contains(&file.as_str());
        expected
            .aside
            .iter()
            .filter(|one| one.files.iter().any(of_them))
            .map(|one| Untouched {
                at: places::shown_home(self.homes, &one.at),
                why: one.why,
            })
            .collect()
    }

    fn left_loose(&self, one: &Moving, to: &str) -> Vec<String> {
        let (name, from) = (agents::skill_of(&one.card.name), one.card.level.as_str());
        agent_skills::plan(self.homes, &self.ledger.readers(), name, Some(from), to)
            .into_iter()
            .filter(|row| row.change == "-")
            .map(|row| row.folder)
            .collect()
    }

    fn room_free(&self, ops: &[Op]) -> Result<(), Refused> {
        let state = &self.session.state;
        let into = ops.iter().find_map(|op| match op {
            Op::DocMove { d, .. } => d.folder.flatten(),
            _ => None,
        });
        match into.filter(|at| state.folders.contains_key(at)) {
            Some(at) => crate::folder_open(state, at, true).map_err(|_| Refused::Locked),
            None => Ok(()),
        }
    }

    fn expected(&self, drafts: &Drafts) -> Expected {
        foreseeing::drafted(self.session, self.homes, &self.ledger, drafts)
    }

    fn over_files(
        &self,
        wish: Wish,
        title: Option<String>,
        to: Option<String>,
        one: Expected,
    ) -> Result<Change, Refused> {
        let told: BTreeSet<&str> = one
            .files
            .iter()
            .chain(&one.loses)
            .map(String::as_str)
            .chain(
                one.touched
                    .iter()
                    .flat_map(|it| self.ledger.applied_at(&it.at)),
            )
            .filter(|file| !agents::builtin(file) && self.kept(file))
            .collect();
        if !told.iter().all(|file| self.reached(file)) {
            return Err(Refused::Denied);
        }
        let mut prints = BTreeMap::new();
        for file in told {
            if self.gate.seen(file) == Some(Seen::NotAgreed) {
                return Err(Refused::Unfit);
            }
            prints.insert(file.to_owned(), self.print_of(file)?);
        }
        Ok(Change {
            wish,
            title,
            to,
            prints,
            loses: one
                .loses
                .iter()
                .filter(|file| self.kept(file))
                .map(|file| self.titled(file))
                .collect(),
            touched: one.touched,
            rule: None,
            loose: Vec::new(),
            untouched: Vec::new(),
            everywhere: false,
        })
    }

    // A file keeps the record of the document that wrote it after the person deletes that document.
    fn kept(&self, file: &str) -> bool {
        let mut all = self.session.state.docs.values();
        all.any(|kept| kept.file == file)
    }

    fn reached(&self, file: &str) -> bool {
        let mut all = self.session.state.docs.values();
        all.any(|kept| kept.file == file && doc_reached(&self.session.state, self.record, kept))
    }

    fn carried(&self, file: &str) -> Result<Card, Refused> {
        if !self.reached(file) {
            return Err(Refused::Denied);
        }
        let mut all = bodies(self.session).into_iter();
        all.find(|(one, _)| one == file)
            .and_then(|(_, body)| Card::of(&body))
            .ok_or(Refused::Missing)
    }

    fn free(&self, file: &str) -> Result<(), Refused> {
        writable(&self.session.state, file).map_err(|_| Refused::Locked)?;
        match self.gate.seen(file).is_some_and(stands_here) {
            true => Ok(()),
            false => Err(Refused::Unfit),
        }
    }

    fn awake(&self, level: &str) -> Result<(), Refused> {
        match level == agents::GLOBAL || self.ledger.syncs(level) {
            true => Ok(()),
            false => Err(Refused::Closed),
        }
    }

    fn rules_of(&self, to: &str) -> Result<Option<String>, Refused> {
        if to == agents::GLOBAL {
            return Ok(None);
        }
        let name = places::assistant(to).ok_or(Refused::Invalid)?.name;
        self.awake(to)?;
        Ok(Some(name.to_owned()))
    }

    // The folder shared by all, or the one it will be made in.
    fn globals_reached(&self) -> Result<FolderId, Refused> {
        let state = &self.session.state;
        let root = agents_sync::root_of(state).ok_or(Refused::Missing)?;
        let at = global_folder(state, root).unwrap_or(root);
        made_in(state, self.record, at).map(|()| at)
    }

    fn print_of(&self, file: &str) -> Result<String, Refused> {
        docs::read(&self.session.paths.docs(), file)
            .map(|body| docs::print_of_text(&body))
            .map_err(|_| Refused::Failed)
    }

    fn titled(&self, file: &str) -> String {
        crate::answers::agent_docs::titled(&self.session.state, file)
    }
}

/// Whether the plugin may make a document in that folder of AGENTS. The root itself is closed to nobody: what is made
/// goes to a folder of its own under it.
pub(super) fn made_in(state: &State, record: &Installed, at: FolderId) -> Result<(), Refused> {
    let own = agents_sync::root_of(state) != Some(at);
    if own && crate::folder_open(state, at, true).is_err() {
        return Err(Refused::Locked);
    }
    let folders = folders_up(state, Some(at));
    let target = Target::Doc {
        folders: &folders,
        root: Some(Root::Agents),
        held_back: false,
        kind: DocKind::DOC,
    };
    match reaches(record, DOCS, target) {
        true => Ok(()),
        false => Err(Refused::Denied),
    }
}

// Tisty ships skills under these names, and takes back its own.
fn own(name: &str) -> bool {
    let name = name.to_lowercase();
    name == OWN
        || name
            .strip_prefix(OWN)
            .is_some_and(|rest| rest.starts_with('-'))
        || agents::shipped()
            .iter()
            .any(|one| one.skill.eq_ignore_ascii_case(&name))
}

const fn stands_here(seen: Seen) -> bool {
    matches!(
        seen,
        Seen::Admitted | Seen::WaitingHere | Seen::DeclinedHere
    )
}

pub fn said_yes(
    session: &Mutex<Session>,
    record: &Installed,
    ticket: &str,
) -> Result<Written, Refused> {
    let homes = agents_sync::homes().map_err(|_| Refused::Failed)?;
    write(session, record, &homes, &agents_sync::here(), ticket)
}

fn write(
    session: &Mutex<Session>,
    record: &Installed,
    homes: &Homes,
    here: &str,
    ticket: &str,
) -> Result<Written, Refused> {
    let mut session = held(session);
    let shown = waiting()
        .get(&record.id)
        .filter(|(one, _)| one == ticket)
        .map(|(_, change)| change.clone())
        .ok_or(Refused::Missing)?;
    if let Err(why) = admitted(record, shown.wish.method()) {
        disown(&record.id);
        return Err(why);
    }
    session.reload().map_err(|_| Refused::Failed)?;
    let done = done(&mut session, record, homes, here, &shown);
    if done != Err(Refused::Failed) {
        waiting().remove(&record.id);
    }
    done
}

fn done(
    session: &mut Session,
    record: &Installed,
    homes: &Homes,
    here: &str,
    shown: &Change,
) -> Result<Written, Refused> {
    let failed = |_: Refusal| Refused::Failed;
    agents_sync::joined_here(session).map_err(failed)?;
    let now = Desk::over(session, record, homes, here).worked_out(shown.wish.clone())?;
    if now.as_ref() != Some(shown) {
        return Err(Refused::Changed);
    }
    let ledger = Ledger::open(session.paths.data(), here);
    let (id, left) = match &shown.wish {
        Wish::Here { file, here: on } => {
            let one = foreseeing::here(session, homes, &ledger, file, *on);
            (
                None,
                foreseeing::done(session, homes, here, one).map_err(failed)?,
            )
        }
        Wish::Lead => {
            let one = foreseeing::led_again(session, homes, &ledger);
            (
                None,
                foreseeing::done(session, homes, here, one).map_err(failed)?,
            )
        }
        Wish::Rule { to } => {
            let made = match to == agents::GLOBAL {
                true => agent_rule_copy::global_rule_made(session, here),
                false => rule_made(session, to),
            };
            (Some(made.map_err(failed)?.id), Vec::new())
        }
        Wish::Copy { file, to } => {
            let one = copying(session, homes, file, to).map_err(failed)?;
            let made = agent_rule_copy::copied(session, &one).map_err(failed)?;
            let left = foreseeing::caught_up(session, homes, here, &shown.touched);
            (Some(made.id), left)
        }
        Wish::Skill { name, about, to } => {
            let made = agent_skills::skill_made(session, name, about, to, false).map_err(failed)?;
            let left = foreseeing::caught_up(session, homes, here, &shown.touched);
            (Some(made.id), left)
        }
        Wish::Move { file, to } => {
            agent_skills::whom_changed(session, file, to).map_err(failed)?;
            (
                None,
                foreseeing::caught_up(session, homes, here, &shown.touched),
            )
        }
    };
    Ok(Written {
        id,
        left: left
            .iter()
            .map(|at| at.to_string_lossy().into_owned())
            .collect(),
    })
}

fn waiting() -> std::sync::MutexGuard<'static, BTreeMap<String, (String, Change)>> {
    WAITING.lock().unwrap_or_else(PoisonError::into_inner)
}

pub fn disown(plugin: &str) {
    waiting().remove(plugin);
}

#[cfg(test)]
#[path = "plugin_agents_write_test.rs"]
mod tests;
