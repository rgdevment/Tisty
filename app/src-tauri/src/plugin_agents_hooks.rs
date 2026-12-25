use std::collections::BTreeMap;
use std::path::Path;
use std::sync::Mutex;

use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;
use tisty_core::api::mcp::hook_runs;
use tisty_core::api::syncing::agents::{self, Card, Event, Kind, Ledger, TIMEOUT_AT_MOST, Tools};
use tisty_core::api::syncing::linked as files;
use tisty_plugin::bridge::{Method, holds};
use tisty_plugin::calls::agents::hooks::{
    HookCame, HookDistro, HookEntry, HookEntryState, HookEvent, HookListed, HookLook, HookOverride,
    HookOverrideWhy, HookPlace, HookTools, HookWarning,
};
use tisty_plugin::calls::agents::{
    AgentsCreateHook, AgentsGetHook, AgentsListHooks, AgentsSetHook, HookKind, HookSource,
    LONGEST_HOOK_SECONDS, LONGEST_NAME,
};
use tisty_plugin::calls::{Fault, Listed, Maybe, Text, read};
use tisty_plugin::record::Installed;

use super::form::Blank;
use super::named_places::hook_named;
use super::tickets::Tickets;
use super::told::as_declared;
use super::write::{Written, made_in};
use crate::answers::agent_docs::global_folder;
use crate::answers::agent_rows;
use crate::answers::agents_sync::{self, bodies, gated};
use crate::answers::hooks_foreseen::{self as foreseeing, Coming, writes};
use crate::answers::hooks_found::{self, Bringing, FoundHook};
use crate::answers::hooks_original;
use crate::answers::user_hooks::{self, Came, DistroHook, NewHook};
use crate::plugin_bridge::lacks;
use crate::plugin_bridge::process::{ends_a_line_unseen, read_as_other_words};
use crate::plugin_bridge::proposed::plain_to_see;
use crate::plugin_bridge::why::because;
use crate::plugin_bridge::{Refused, admitted, doc_reached, json as said};
use crate::plugin_journal::hand_named;
use crate::wiring::hooks::{Kind as Agent, Why};
use crate::wiring::places::Place;
use crate::wiring::user_hooks::AgentHook;
use crate::wiring::{self, agents as places};
use crate::{Refusal, Session, held};

pub(super) const WSL: &str = "platform.wsl";
const COPILOT: &str = "copilot@";

#[derive(Debug, Clone, PartialEq, Eq)]
enum Wish {
    New(NewHook),
    Bring(String),
    On {
        file: String,
        distro: Option<String>,
    },
    Off {
        file: String,
        distro: Option<String>,
    },
}

/// All the person is shown, so a yes is only for this.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
struct Shown {
    does: &'static str,
    name: String,
    script: Option<String>,
    event: String,
    tools: String,
    seconds: u32,
    agents: Vec<String>,
    source: Option<String>,
    distro: Option<String>,
    came: Option<Came>,
    needs: Option<String>,
    warns: Vec<&'static str>,
    everywhere: bool,
    door: bool,
    files: Vec<Reached>,
    idle: Vec<Idle>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
struct Reached {
    agent: String,
    at: String,
    does: &'static str,
    raw: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
struct Idle {
    agent: String,
    why: &'static str,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Change {
    wish: Wish,
    print: String,
    shown: Shown,
}

#[derive(Debug, Serialize)]
#[serde(tag = "kind", rename = "hook")]
struct Question {
    ticket: String,
    print: String,
    #[serde(flatten)]
    shown: Shown,
}

const NOT_INSTALLED: &str = "not-installed";
const WOULD_OVERRIDE: &str = "would-override";
const _: () = assert!(LONGEST_HOOK_SECONDS == TIMEOUT_AT_MOST);

static WAITING: Tickets<Change> = Tickets::new();

impl Wish {
    const fn method(&self) -> Method {
        match self {
            Self::New(_) | Self::Bring(_) => Method::AgentsCreateHook,
            Self::On { .. } | Self::Off { .. } => Method::AgentsSetHook,
        }
    }
}

pub const fn answers(method: Method) -> bool {
    matches!(
        method,
        Method::AgentsListHooks
            | Method::AgentsGetHook
            | Method::AgentsCreateHook
            | Method::AgentsSetHook
            | Method::AgentsRunHook
            | Method::AgentsSetHookEntry
    )
}

pub fn call(
    session: &Mutex<Session>,
    record: &Installed,
    method: Method,
    args: &Value,
) -> Result<Value, Fault> {
    match method {
        Method::AgentsRunHook => super::trying::answered(session, record, args),
        Method::AgentsSetHookEntry => super::entry::call(session, record, args),
        _ => {
            let place = wiring::hooks_place(None).map_err(|_| Refused::Failed)?;
            answered(session, record, &place, method, args)
        }
    }
}

fn answered(
    session: &Mutex<Session>,
    record: &Installed,
    place: &Place,
    method: Method,
    args: &Value,
) -> Result<Value, Fault> {
    Ok(match method {
        Method::AgentsListHooks => {
            let AgentsListHooks { kind } = read(args)?;
            let mut session = held(session);
            session.reload().map_err(|_| Refused::Failed)?;
            said(&match kind {
                HookKind::Tisty => listed(&session, record)?,
                HookKind::Found => loose(&session, place)?,
            })?
        }
        Method::AgentsGetHook => {
            let AgentsGetHook { id, distro: asked } = read(args)?;
            let distro = distro(record, asked)?;
            // Reading a distribution starts it, and no reading does that on its own.
            if distro
                .as_ref()
                .is_some_and(|name| !wiring::running_distros().contains(name))
            {
                return Err(Refused::NotRunning.into());
            }
            let mut session = held(session);
            session.reload().map_err(|_| Refused::Failed)?;
            said(&whole(
                &session,
                record,
                place,
                id.as_str(),
                distro.as_deref(),
            )?)?
        }
        _ => {
            let wish = match wished(record, method, args)? {
                Ok(wish) => wish,
                Err(blank) => {
                    let mut session = held(session);
                    session.reload().map_err(|_| Refused::Failed)?;
                    return Ok(super::form::asked(&session, record, blank)?);
                }
            };
            let mut session = held(session);
            session.reload().map_err(|_| Refused::Failed)?;
            let Some(change) = worked_out(&session, record, place, wish)? else {
                return Ok(said(&serde_json::json!({ "kind": "settled" }))?);
            };
            said(&Question {
                print: printed(&change),
                shown: change.shown.clone(),
                ticket: WAITING.put(&record.id, change),
            })?
        }
    })
}

pub(super) fn distro(
    record: &Installed,
    asked: Maybe<Text<LONGEST_NAME>>,
) -> Result<Option<String>, Refused> {
    let Some(id) = asked.0 else {
        return Ok(None);
    };
    if !holds(record, WSL) {
        return Err(lacks::of(record, WSL));
    }
    wiring::distro_named(id.as_str())
        .filter(|name| wiring::distros().contains(name))
        .map(Some)
        .ok_or(Refused::Missing)
}

/// Asked again at the yes, which comes later: the permission may be gone by then.
pub(super) fn enters(record: &Installed, distro: Option<&str>) -> bool {
    distro.is_none() || holds(record, WSL)
}

/// Whether what runs would not be what the dialog shows.
pub(super) fn misread(name: &str, script: &str) -> bool {
    ends_a_line_unseen(script) || read_as_other_words(name, script)
}

// A new one told in part is a form: the person fills in the rest, so what is told has to fit as if all of it were.
fn wished(record: &Installed, method: Method, args: &Value) -> Result<Result<Wish, Blank>, Fault> {
    if method == Method::AgentsSetHook {
        let AgentsSetHook {
            id,
            on,
            distro: asked,
        } = read(args)?;
        let file = id.into_string();
        let distro = distro(record, asked)?;
        return Ok(Ok(match on {
            true => Wish::On { file, distro },
            false => Wish::Off { file, distro },
        }));
    }
    let asked: AgentsCreateHook = read(args)?;
    if asked.kind == HookSource::Found {
        let extra = [
            ("name", asked.name.0.is_some()),
            ("event", asked.event.0.is_some()),
            ("tools", asked.tools.0.is_some()),
            ("timeoutSeconds", asked.timeout_seconds.0.is_some()),
            ("agents", asked.agents.0.is_some()),
            ("everyone", asked.everyone.0.is_some()),
        ];
        if let Some((field, _)) = extra.into_iter().find(|(_, told)| *told) {
            return Err(Fault::invalid(field));
        }
        let key = asked.key.0.ok_or_else(|| Fault::invalid("key"))?;
        return Ok(Ok(Wish::Bring(key.into_string())));
    }
    if asked.key.0.is_some() {
        return Err(Fault::invalid("key"));
    }
    let whole = asked.name.0.is_some()
        && asked.event.0.is_some()
        && asked.tools.0.is_some()
        && asked.timeout_seconds.0.is_some()
        && asked.agents.0.is_some()
        && asked.everyone.0.is_some();
    let filled = new(asked)?;
    Ok(match whole {
        true => Ok(Wish::New(filled)),
        false => Err(Blank::Hook {
            told: args.clone(),
            filled,
        }),
    })
}

fn new(asked: AgentsCreateHook) -> Result<NewHook, Fault> {
    let event = asked.event.0.map_or(Event::BeforeTool, event_of);
    let tools = asked.tools.0.map_or_else(
        || match event.on_tools() {
            true => Tools::Shell,
            false => Tools::Any,
        },
        tools_of,
    );
    let agents = asked
        .agents
        .0
        .map(|all| all.into_iter().map(Text::into_string).collect())
        .unwrap_or_else(|| vec!["codex".to_owned()]);
    if agents.is_empty() || !agents.iter().all(|id| known_agent(id)) {
        return Err(Fault::invalid("agents"));
    }
    let timeout = asked.timeout_seconds.0.unwrap_or(TIMEOUT_AT_MOST);
    if !(1..=TIMEOUT_AT_MOST).contains(&timeout) {
        return Err(Fault::invalid("timeoutSeconds"));
    }
    let free = || format!("{}.sh", ulid::Ulid::generate()).to_lowercase();
    Ok(NewHook {
        name: asked.name.0.map_or_else(free, Text::into_string),
        event: event.word().to_owned(),
        tools: tools.word().to_owned(),
        timeout,
        agents,
        everyone: asked.everyone.0.unwrap_or(false),
    })
}

const fn event_of(asked: HookEvent) -> Event {
    match asked {
        HookEvent::Start => Event::Start,
        HookEvent::Prompt => Event::Prompt,
        HookEvent::BeforeTool => Event::BeforeTool,
        HookEvent::AfterTool => Event::AfterTool,
        HookEvent::Stop => Event::Stop,
    }
}

const fn tools_of(asked: HookTools) -> Tools {
    match asked {
        HookTools::Any => Tools::Any,
        HookTools::Shell => Tools::Shell,
        HookTools::Write => Tools::Write,
        HookTools::Mcp => Tools::Mcp,
    }
}

fn known_agent(id: &str) -> bool {
    let home = |one: &str| {
        !one.is_empty()
            && one
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
    };
    Agent::named(id).is_some() || id.strip_prefix(COPILOT).is_some_and(home)
}

fn listed(session: &Session, record: &Installed) -> Result<Listed<HookListed>, Refused> {
    let ledger = Ledger::open(session.paths.data(), &agents_sync::here());
    let gate = gated(session, &ledger);
    let (_, order) = agent_rows::listed(session);
    let mut bodies: BTreeMap<String, String> = bodies(session).into_iter().collect();
    let items: Result<_, Refused> = order
        .into_iter()
        .filter_map(|file| bodies.remove(&file).map(|body| (file, body)))
        .filter(|(file, _)| reached(session, record, file))
        .filter_map(|(file, body)| {
            let card = Card::of(&body).filter(|card| card.kind == Kind::Hook)?;
            let trigger = card.trigger.clone()?;
            Some((file, card, trigger))
        })
        .map(|(file, card, trigger)| {
            let seen = gate.seen(&file).unwrap_or(agents::Seen::Away);
            Ok(HookListed::Tisty {
                state: worded_as(user_hooks::state_of(seen, ledger.hook_yes(&file)))?,
                id: file,
                name: card.name,
                event: worded_as(trigger.event.word())?,
                tools: worded_as(trigger.tools.word())?,
                timeout_seconds: trigger.timeout,
                agents: trigger.agents,
                everyone: card.computer.is_none(),
            })
        })
        .collect();
    Ok(Listed::whole(items?))
}

fn loose(session: &Session, place: &Place) -> Result<Listed<HookListed>, Refused> {
    let taken = hooks_found::hook_names(session);
    let items: Result<_, Refused> = hooks_found::found(place, &taken)
        .into_iter()
        .map(|one| {
            Ok(HookListed::Found {
                warns: as_declared::<Vec<HookWarning>>(&warned(&one))?,
                command: told(place, &one.command),
                matcher: one.matcher.as_deref().and_then(|said| told(place, said)),
                unfit: one.unfit.map(worded_as).transpose()?,
                key: one.key,
                name: Some(one.name).filter(|name| !name.is_empty()),
                agents: one.agents,
                event: one.event.as_deref().map(worded_as).transpose()?,
                tools: one.tools.as_deref().map(worded_as).transpose()?,
                timeout_seconds: one.timeout,
                fits: one.fits,
            })
        })
        .collect();
    Ok(Listed::whole(items?))
}

fn warned(one: &FoundHook) -> Vec<&'static str> {
    [
        (one.third_party, "third-party"),
        (one.speaks, "speaks"),
        (one.beside, "beside"),
    ]
    .into_iter()
    .filter_map(|(so, word)| so.then_some(word))
    .collect()
}

// What an agent's own file says: nothing of it with a secret, and the person's folder as `{home}`.
fn told(place: &Place, words: &str) -> Option<String> {
    if tisty_core::api::mcp::agent::secret_in(words.as_bytes()).is_some() {
        return None;
    }
    let home = place.home.display().to_string();
    let slashed = home.replace('\\', "/");
    Some(words.replace(&home, "{home}").replace(&slashed, "{home}"))
}

fn whole(
    session: &Session,
    record: &Installed,
    place: &Place,
    file: &str,
    distro: Option<&str>,
) -> Result<HookLook, Refused> {
    if !reached(session, record, file) {
        return Err(Refused::Missing);
    }
    let there = match distro {
        Some(name) => Some(wiring::hooks_place(Some(name)).map_err(|_| Refused::Missing)?),
        None => None,
    };
    let now = foreseeing::standing(session, file, distro, there.as_ref().or(Some(place)))
        .map_err(refused)?;
    let look = now.look;
    let quiet = tisty_core::api::mcp::agent::secret_in(look.script.as_bytes()).is_none();
    let originals = match distro {
        None => hooks_original::originals_of(session, place, file).map_err(refused)?,
        Some(_) => Vec::new(),
    };
    let places: Result<Vec<_>, Refused> = now
        .rows
        .iter()
        .map(|row| {
            Ok(HookPlace {
                agent: row.agent.clone(),
                name: row.name.clone(),
                path: (!row.at.is_empty())
                    .then(|| hook_named(there.as_ref().unwrap_or(place), Path::new(&row.at))),
                state: worded_as(stands(row))?,
                would_override: overridden(row),
                sought: row.sought.clone().filter(|_| stands(row) == NOT_INSTALLED),
                trusted_by_hand: row.trusted_by_hand,
            })
        })
        .collect();
    let originals: Result<Vec<_>, Refused> = originals
        .into_iter()
        .map(|one| {
            Ok(HookEntry {
                path: hook_named(place, Path::new(&one.at)),
                agent: one.agent,
                // The window calls it by what the person may do next; a plugin, by how it stands.
                state: match one.state {
                    "putBack" => HookEntryState::LeftOut,
                    said => worded_as(said)?,
                },
            })
        })
        .collect();
    Ok(HookLook {
        id: look.file,
        name: look.name,
        script: quiet.then_some(look.script),
        event: worded_as(&look.event)?,
        tools: worded_as(&look.tools)?,
        timeout_seconds: look.timeout,
        agents: look.agents,
        state: worded_as(now.state)?,
        door_open: look.door,
        kept: now.kept,
        needs: look.missing.filter(|_| distro.is_none()),
        version: hook_runs::version_of(&look.print),
        came: look.came.map(|came| HookCame {
            via: came.via.as_deref().map(hand_named),
            at: came.at,
        }),
        places: places?,
        distros: match holds(record, WSL) {
            true => seats(&look.distros)?,
            false => Vec::new(),
        },
        originals: originals?,
    })
}

// One unregistered meanwhile has no id to be named by.
fn seats(all: &[DistroHook]) -> Result<Vec<HookDistro>, Refused> {
    all.iter()
        .filter_map(|one| Some((one, wiring::distro_id(&one.name)?)))
        .map(|(one, id)| {
            Ok(HookDistro {
                id,
                name: one.name.clone(),
                state: worded_as(one.state)?,
                kept: one.kept,
            })
        })
        .collect()
}

fn stands(row: &AgentHook) -> &'static str {
    match row.stuck.as_deref() {
        _ if !row.takes => "no-moment",
        _ if row.unread => "unread",
        _ if row.shadow.is_some() => WOULD_OVERRIDE,
        _ if row.apart => "apart",
        // Its entry runs, though Tisty could not write there again.
        _ if row.present && row.here => "there",
        Some("puzzling") => "puzzling",
        Some("linked") => "linked",
        _ if row.present => "astray",
        _ if row.installed => "missing",
        _ => NOT_INSTALLED,
    }
}

// What keeps its file from being written, which an entry already there does not answer.
fn idles(row: &AgentHook) -> &'static str {
    match (stands(row), row.stuck.as_deref()) {
        ("there" | "astray", Some("linked")) => "linked",
        ("there" | "astray", Some("puzzling")) => "puzzling",
        ("there" | "astray", Some("notInstalled")) => NOT_INSTALLED,
        (said, _) => said,
    }
}

fn overridden(row: &AgentHook) -> Option<HookOverride> {
    let shadow = row
        .shadow
        .as_ref()
        .filter(|_| stands(row) == WOULD_OVERRIDE)?;
    Some(HookOverride {
        why: match shadow.why {
            Why::Settings => HookOverrideWhy::Settings,
            Why::Legacy => HookOverrideWhy::Legacy,
            Why::Emptied => HookOverrideWhy::Emptied,
        },
        event: Some(shadow.event.clone()).filter(|event| !event.is_empty()),
    })
}

fn worded_as<T: DeserializeOwned>(word: &str) -> Result<T, Refused> {
    as_declared(&kebab(word))
}

pub(super) fn kebab(word: &str) -> String {
    let mut out = String::with_capacity(word.len() + 2);
    for one in word.chars() {
        if one.is_ascii_uppercase() {
            out.push('-');
        }
        out.push(one.to_ascii_lowercase());
    }
    out
}

pub(super) fn reached(session: &Session, record: &Installed, file: &str) -> bool {
    let mut all = session.state.docs.values();
    all.any(|kept| kept.file == file && doc_reached(&session.state, record, kept))
}

pub(super) fn refused(why: Refusal) -> Refused {
    match why.code {
        "noSuchDoc" | "agentHookUnread" | "agentHookFoundGone" | "wslUnread" | "wslHome" => {
            Refused::Missing
        }
        "agentName" | "agentHookNameBad" => Refused::Invalid,
        "cannotWrite" => Refused::Failed,
        _ => Refused::Unfit,
    }
}

fn reasoned(why: Refusal) -> Fault {
    because(refused(why.clone()), why)
}

fn worked_out(
    session: &Session,
    record: &Installed,
    place: &Place,
    wish: Wish,
) -> Result<Option<Change>, Fault> {
    match wish.clone() {
        Wish::New(asked) => Ok(Some(made(session, record, wish, &asked)?)),
        Wish::Bring(key) => brought(session, record, place, wish, &key).map(Some),
        Wish::On { file, distro } | Wish::Off { file, distro } => {
            if !enters(record, distro.as_deref()) {
                return Err(lacks::of(record, WSL).into());
            }
            if !reached(session, record, &file) {
                return Err(Refused::Missing.into());
            }
            let there = distro.is_none().then_some(place);
            let on = matches!(wish, Wish::On { .. });
            let coming = match on {
                true => foreseeing::registering(session, &file, distro.as_deref(), there),
                false => foreseeing::unregistering(session, &file, distro.as_deref(), there),
            }
            .map_err(reasoned)?;
            if on && misread(&coming.look.name, &coming.look.script) {
                return Err(reasoned(Refusal::of("agentHookUnseen")));
            }
            Ok((!coming.settled).then(|| turned(wish, on, distro, coming)))
        }
    }
}

fn made(
    session: &Session,
    record: &Installed,
    wish: Wish,
    asked: &NewHook,
) -> Result<Change, Refused> {
    let state = &session.state;
    let root = agents_sync::root_of(state).ok_or(Refused::Missing)?;
    match asked.everyone {
        true => made_in(state, record, global_folder(state, root).unwrap_or(root))?,
        false => mine(session, record)?,
    }
    let body = worded(session, asked)?;
    let script = agents::rendered(&body).map_err(|_| Refused::Failed)?;
    Ok(Change {
        wish,
        print: files::printed(body.as_bytes()),
        shown: Shown {
            does: "makes",
            name: asked.name.clone(),
            script: Some(String::from_utf8_lossy(&script).into_owned()),
            event: asked.event.clone(),
            tools: asked.tools.clone(),
            seconds: asked.timeout,
            agents: asked.agents.iter().map(|id| called(id)).collect(),
            source: None,
            distro: None,
            came: None,
            needs: None,
            warns: Vec::new(),
            everywhere: asked.everyone,
            door: true,
            files: Vec::new(),
            idle: Vec::new(),
        },
    })
}

pub(super) fn worded(session: &Session, asked: &NewHook) -> Result<String, Refused> {
    user_hooks::worded(session, asked).map_err(|why| match why.code {
        "agentHookNameTaken" => Refused::Unfit,
        _ => Refused::Invalid,
    })
}

fn brought(
    session: &Session,
    record: &Installed,
    place: &Place,
    wish: Wish,
    key: &str,
) -> Result<Change, Fault> {
    mine(session, record)?;
    let Bringing {
        one,
        script,
        trigger,
    } = hooks_found::bringing(session, place, key).map_err(reasoned)?;
    Ok(Change {
        wish,
        print: files::printed(script.text.as_bytes()),
        shown: Shown {
            does: "brings",
            warns: warned(&one),
            name: script.name,
            script: Some(seen(&script.text)),
            event: trigger.event.word().to_owned(),
            tools: trigger.tools.word().to_owned(),
            seconds: trigger.timeout,
            agents: trigger.agents.iter().map(|id| called(id)).collect(),
            source: Some(script.path.display().to_string()),
            distro: None,
            came: None,
            needs: None,
            everywhere: false,
            door: true,
            files: one
                .files
                .iter()
                .map(|at| Reached {
                    agent: String::new(),
                    at: at.clone(),
                    does: "stays",
                    raw: None,
                })
                .collect(),
            idle: Vec::new(),
        },
    })
}

// This computer's own folder in AGENTS, or the one it will be made in.
fn mine(session: &Session, record: &Installed) -> Result<(), Refused> {
    let state = &session.state;
    let root = agents_sync::root_of(state).ok_or(Refused::Missing)?;
    let (at, made) = agents::computer_folder(state, root, &session.config.device_id);
    made_in(state, record, if made.is_some() { root } else { at })
}

fn turned(wish: Wish, on: bool, distro: Option<String>, coming: Coming) -> Change {
    let Coming {
        look,
        rows,
        leaves,
        returns,
        ..
    } = coming;
    let mut files: Vec<Reached> = Vec::new();
    let mut touched = |rows: &[&AgentHook], does| {
        files.extend(rows.iter().map(|row| Reached {
            agent: row.name.clone(),
            at: row.at.clone(),
            does,
            raw: None,
        }));
    };
    touched(
        &rows.iter().filter(|row| writes(row)).collect::<Vec<_>>(),
        "writes",
    );
    touched(&leaves.iter().collect::<Vec<_>>(), "leaves");
    files.extend(returns.into_iter().map(|one| Reached {
        agent: called(&one.agent),
        at: one.at,
        does: "returns",
        raw: Some(seen(&one.raw)),
    }));
    Change {
        wish,
        print: look.print,
        shown: Shown {
            does: if on { "registers" } else { "unregisters" },
            name: look.name,
            script: on.then(|| seen(&look.script)),
            event: look.event,
            tools: look.tools,
            seconds: look.timeout,
            agents: look.agents.iter().map(|id| called(id)).collect(),
            source: None,
            needs: look.missing.filter(|_| on && distro.is_none()),
            distro,
            came: look.came.filter(|_| on),
            warns: Vec::new(),
            everywhere: false,
            door: look.door,
            files,
            idle: rows
                .iter()
                .filter(|row| !writes(row))
                .map(|row| Idle {
                    agent: row.name.clone(),
                    why: idles(row),
                })
                .collect(),
        },
    }
}

// What hides or reorders itself is spelled out, so the script reads as it runs.
pub(super) fn seen(text: &str) -> String {
    String::from_utf8_lossy(&plain_to_see(text.as_bytes())).into_owned()
}

pub(super) fn called(id: &str) -> String {
    wiring::hook_agent_named(id).unwrap_or_else(|| {
        places::assistant(id).map_or_else(|| id.to_owned(), |one| one.name.to_owned())
    })
}

fn printed(change: &Change) -> String {
    let shown = serde_json::to_string(&change.shown).unwrap_or_default();
    let all = [format!("{:?}", change.wish), change.print.clone(), shown];
    files::printed(all.join("\0").as_bytes())
}

pub fn said_yes(
    session: &Mutex<Session>,
    record: &Installed,
    ticket: &str,
    back: bool,
) -> Result<Written, Refused> {
    let place = wiring::hooks_place(None).map_err(|_| Refused::Failed)?;
    write(session, record, &place, ticket, back)
}

fn write(
    session: &Mutex<Session>,
    record: &Installed,
    place: &Place,
    ticket: &str,
    back: bool,
) -> Result<Written, Refused> {
    let mut session = held(session);
    let shown = WAITING.of(&record.id, ticket)?;
    if let Err(why) = admitted(record, shown.wish.method()) {
        disown(&record.id);
        return Err(why);
    }
    session.reload().map_err(|_| Refused::Failed)?;
    let done = done(&mut session, record, place, &shown, back);
    if done != Err(Refused::Failed) {
        WAITING.drop(&record.id);
    }
    done
}

fn done(
    session: &mut Session,
    record: &Installed,
    place: &Place,
    shown: &Change,
    back: bool,
) -> Result<Written, Refused> {
    let failed = |_: Refusal| Refused::Failed;
    let now = worked_out(session, record, place, shown.wish.clone()).map_err(|fault| fault.why)?;
    if now.as_ref() != Some(shown) {
        return Err(Refused::Changed);
    }
    let made = |id| Written {
        id: Some(id),
        left: Vec::new(),
    };
    let turned = |left| Written { id: None, left };
    Ok(match &shown.wish {
        Wish::New(asked) => made(user_hooks::made(session, asked).map_err(failed)?.id),
        Wish::Bring(key) => {
            let one = hooks_found::bringing(session, place, key).map_err(refused)?;
            if shown.print != files::printed(one.script.text.as_bytes()) {
                return Err(Refused::Changed);
            }
            made(hooks_found::brought_as(session, &one).map_err(failed)?.id)
        }
        Wish::On { file, distro } => {
            let there = distro.is_none().then_some(place);
            let print = &shown.print;
            turned(
                foreseeing::register(session, file, print, distro.as_deref(), there).map_err(
                    |why| match why.code {
                        "agentHookChangedSince" => Refused::Changed,
                        _ => Refused::Failed,
                    },
                )?,
            )
        }
        Wish::Off { file, distro } => {
            let there = distro.is_none().then_some(place);
            turned(
                foreseeing::unregister(session, file, distro.as_deref(), back, there)
                    .map_err(failed)?,
            )
        }
    })
}

pub fn disown(plugin: &str) {
    super::form::disown(plugin);
    WAITING.drop(plugin);
    super::entry::disown(plugin);
    super::trying::disown(plugin);
}

#[cfg(test)]
#[path = "plugin_agents_hooks_test.rs"]
pub(crate) mod tests;
