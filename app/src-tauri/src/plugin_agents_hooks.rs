use std::collections::BTreeMap;
use std::path::Path;
use std::sync::Mutex;

use serde::Serialize;
use serde_json::Value;
use tisty_core::api::mcp::hook_runs;
use tisty_core::api::syncing::agents::{self, Card, Event, Kind, Ledger, TIMEOUT_AT_MOST};
use tisty_core::api::syncing::linked as files;
use tisty_plugin::bridge::{Method, holds};
use tisty_plugin::record::Installed;

use super::form::Blank;
use super::named;
use super::tickets::Tickets;
use super::write::{Written, made_in};
use crate::answers::agent_docs::global_folder;
use crate::answers::agent_rows;
use crate::answers::agents_sync::{self, bodies, gated};
use crate::answers::hooks_foreseen::{self as foreseeing, Coming, writes};
use crate::answers::hooks_found::{self, Bringing, FoundHook};
use crate::answers::hooks_original;
use crate::answers::user_hooks::{self, Came, DistroHook, NewHook};
use crate::plugin_bridge::process::{ends_a_line_unseen, read_as_other_words};
use crate::plugin_bridge::proposed::plain_to_see;
use crate::plugin_bridge::{Refused, admitted, doc_reached, json as said};
use crate::plugin_journal::hand_named;
use crate::wiring::hooks::Kind as Agent;
use crate::wiring::places::Place;
use crate::wiring::user_hooks::AgentHook;
use crate::wiring::{self, agents as places};
use crate::{Refusal, Session, held};

const WSL: &str = "platform.wsl";
const AGENTS_AT_MOST: usize = 32;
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

#[derive(Debug, Serialize)]
struct Items<T> {
    items: Vec<T>,
    next: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct Listed {
    id: String,
    name: String,
    event: &'static str,
    tools: &'static str,
    timeout_seconds: u32,
    agents: Vec<String>,
    state: String,
    everyone: bool,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct Loose {
    key: String,
    name: String,
    command: Option<String>,
    agents: Vec<String>,
    event: Option<String>,
    tools: Option<String>,
    timeout_seconds: u32,
    unfit: Option<String>,
    matcher: Option<String>,
    fits: Vec<String>,
    warns: Vec<&'static str>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct Whole {
    id: String,
    name: String,
    script: Option<String>,
    event: String,
    tools: String,
    timeout_seconds: u32,
    agents: Vec<String>,
    state: String,
    kept: bool,
    needs: Option<String>,
    /// As a meter names the version its calls ran under.
    version: Option<String>,
    came: Option<Came>,
    places: Vec<Stands>,
    distros: Vec<DistroHook>,
    originals: Vec<Original>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct Stands {
    agent: String,
    name: String,
    at: String,
    stands: &'static str,
    sought: Option<String>,
    trusted_by_hand: bool,
}

#[derive(Debug, Serialize)]
struct Original {
    agent: String,
    at: String,
    state: String,
}

const NOT_INSTALLED: &str = "not-installed";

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
) -> Result<Value, Refused> {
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
) -> Result<Value, Refused> {
    match method {
        Method::AgentsListHooks => {
            only(args, &["kind"])?;
            let mut session = held(session);
            session.reload().map_err(|_| Refused::Failed)?;
            match args["kind"].as_str() {
                Some("tisty") => said(&listed(&session, record)),
                Some("found") => said(&loose(&session, place)),
                _ => Err(Refused::Invalid),
            }
        }
        Method::AgentsGetHook => {
            only(args, &["id", "distro"])?;
            let file = named(args, "id")?.ok_or(Refused::Invalid)?;
            let distro = distro(record, args)?;
            // Reading a distribution starts it, and no reading does that on its own.
            if distro
                .as_ref()
                .is_some_and(|name| !wiring::running_distros().contains(name))
            {
                return Err(Refused::Closed);
            }
            let mut session = held(session);
            session.reload().map_err(|_| Refused::Failed)?;
            said(&whole(&session, record, place, file, distro.as_deref())?)
        }
        _ => {
            if let Some(blank) = blank(method, args)? {
                let mut session = held(session);
                session.reload().map_err(|_| Refused::Failed)?;
                return super::form::asked(&session, record, blank);
            }
            let wish = wished(record, method, args)?;
            let mut session = held(session);
            session.reload().map_err(|_| Refused::Failed)?;
            let Some(change) = worked_out(&session, record, place, wish)? else {
                return said(&serde_json::json!({ "kind": "settled" }));
            };
            said(&Question {
                print: printed(&change),
                shown: change.shown.clone(),
                ticket: WAITING.put(&record.id, change),
            })
        }
    }
}

pub(super) fn only(args: &Value, known: &[&str]) -> Result<(), Refused> {
    let all = args.as_object().ok_or(Refused::Invalid)?;
    match all.keys().all(|key| known.contains(&key.as_str())) {
        true => Ok(()),
        false => Err(Refused::Invalid),
    }
}

pub(super) fn distro(record: &Installed, args: &Value) -> Result<Option<String>, Refused> {
    let Some(name) = named(args, "distro")? else {
        return Ok(None);
    };
    if !enters(record, Some(name)) {
        return Err(Refused::Denied);
    }
    let known = wiring::distros().iter().any(|one| one == name);
    known.then(|| Some(name.to_owned())).ok_or(Refused::Missing)
}

/// Asked again at the yes, which comes later: the permission may be gone by then.
pub(super) fn enters(record: &Installed, distro: Option<&str>) -> bool {
    distro.is_none() || holds(record, WSL)
}

/// Whether what runs would not be what the dialog shows.
pub(super) fn misread(name: &str, script: &str) -> bool {
    ends_a_line_unseen(script) || read_as_other_words(name, script)
}

fn wished(record: &Installed, method: Method, args: &Value) -> Result<Wish, Refused> {
    if method == Method::AgentsSetHook {
        only(args, &["id", "on", "distro"])?;
        let file = named(args, "id")?.ok_or(Refused::Invalid)?.to_owned();
        let on = args["on"].as_bool().ok_or(Refused::Invalid)?;
        let distro = distro(record, args)?;
        return Ok(match on {
            true => Wish::On { file, distro },
            false => Wish::Off { file, distro },
        });
    }
    match args["kind"].as_str() {
        Some("found") => {
            only(args, &["kind", "key"])?;
            let key = named(args, "key")?.ok_or(Refused::Invalid)?;
            Ok(Wish::Bring(key.to_owned()))
        }
        Some("new") => new(args).map(Wish::New),
        _ => Err(Refused::Invalid),
    }
}

const NEW: [&str; 6] = [
    "name",
    "event",
    "tools",
    "timeoutSeconds",
    "agents",
    "everyone",
];

// A new one told in part: the person fills in the rest, so what is told has to fit as if all of it were.
fn blank(method: Method, args: &Value) -> Result<Option<Blank>, Refused> {
    let whole = NEW.iter().all(|key| args.get(key).is_some());
    if method != Method::AgentsCreateHook || args["kind"] != "new" || whole {
        return Ok(None);
    }
    let mut all = args.clone();
    let told = all.as_object_mut().ok_or(Refused::Invalid)?;
    let free = || format!("{}.sh", ulid::Ulid::generate()).to_lowercase();
    told.entry("name").or_insert_with(|| free().into());
    let event = told.entry("event").or_insert("before-tool".into()).clone();
    let tools = match Event::read(event.as_str().unwrap_or_default()) {
        Some(one) if one.on_tools() => "shell",
        _ => "any",
    };
    told.entry("tools").or_insert(tools.into());
    told.entry("timeoutSeconds")
        .or_insert(TIMEOUT_AT_MOST.into());
    told.entry("agents").or_insert(serde_json::json!(["codex"]));
    told.entry("everyone").or_insert(false.into());
    Ok(Some(Blank::Hook {
        told: args.clone(),
        filled: new(&all)?,
    }))
}

fn new(args: &Value) -> Result<NewHook, Refused> {
    only(args, &[&["kind"], NEW.as_slice()].concat())?;
    let text = |key| Ok(named(args, key)?.ok_or(Refused::Invalid)?.to_owned());
    let agents = args["agents"].as_array().ok_or(Refused::Invalid)?;
    if agents.is_empty() || agents.len() > AGENTS_AT_MOST {
        return Err(Refused::Invalid);
    }
    let agents = agents
        .iter()
        .map(|one| one.as_str().filter(|id| known_agent(id)).map(str::to_owned))
        .collect::<Option<Vec<_>>>()
        .ok_or(Refused::Invalid)?;
    let timeout = args["timeoutSeconds"]
        .as_u64()
        .and_then(|said| u32::try_from(said).ok())
        .filter(|said| (1..=TIMEOUT_AT_MOST).contains(said))
        .ok_or(Refused::Invalid)?;
    Ok(NewHook {
        name: text("name")?,
        event: text("event")?,
        tools: text("tools")?,
        timeout,
        agents,
        everyone: args["everyone"].as_bool().ok_or(Refused::Invalid)?,
    })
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

fn listed(session: &Session, record: &Installed) -> Items<Listed> {
    let ledger = Ledger::open(session.paths.data(), &agents_sync::here());
    let gate = gated(session, &ledger);
    let (_, order) = agent_rows::listed(session);
    let mut bodies: BTreeMap<String, String> = bodies(session).into_iter().collect();
    let items = order
        .into_iter()
        .filter_map(|file| bodies.remove(&file).map(|body| (file, body)))
        .filter(|(file, _)| reached(session, record, file))
        .filter_map(|(file, body)| {
            let card = Card::of(&body).filter(|card| card.kind == Kind::Hook)?;
            let trigger = card.trigger?;
            let seen = gate.seen(&file).unwrap_or(agents::Seen::Away);
            Some(Listed {
                state: kebab(user_hooks::state_of(seen, ledger.hook_yes(&file))),
                id: file,
                name: card.name,
                event: trigger.event.word(),
                tools: trigger.tools.word(),
                timeout_seconds: trigger.timeout,
                agents: trigger.agents,
                everyone: card.computer.is_none(),
            })
        })
        .collect();
    Items { items, next: None }
}

fn loose(session: &Session, place: &Place) -> Items<Loose> {
    let taken = hooks_found::hook_names(session);
    let items = hooks_found::found(place, &taken)
        .into_iter()
        .map(|one| Loose {
            warns: warned(&one),
            command: told(place, &one.command),
            matcher: one.matcher.as_deref().and_then(|said| told(place, said)),
            unfit: one.unfit.map(kebab),
            key: one.key,
            name: one.name,
            agents: one.agents,
            event: one.event,
            tools: one.tools,
            timeout_seconds: one.timeout,
            fits: one.fits,
        })
        .collect();
    Items { items, next: None }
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

// What an agent's own file says: nothing of it with a secret, and the person's folder as `~`.
fn told(place: &Place, words: &str) -> Option<String> {
    if tisty_core::api::mcp::agent::secret_in(words.as_bytes()).is_some() {
        return None;
    }
    let home = place.home.display().to_string();
    let slashed = home.replace('\\', "/");
    Some(words.replace(&home, "~").replace(&slashed, "~"))
}

fn whole(
    session: &Session,
    record: &Installed,
    place: &Place,
    file: &str,
    distro: Option<&str>,
) -> Result<Whole, Refused> {
    if !reached(session, record, file) {
        return Err(Refused::Denied);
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
    Ok(Whole {
        id: look.file,
        name: look.name,
        script: quiet.then_some(look.script),
        event: look.event,
        tools: look.tools,
        timeout_seconds: look.timeout,
        agents: look.agents,
        state: kebab(now.state),
        kept: now.kept,
        needs: look.missing.filter(|_| distro.is_none()),
        version: hook_runs::version_of(&look.print),
        came: look.came.map(|came| Came {
            via: came.via.as_deref().map(hand_named),
            ..came
        }),
        places: now
            .rows
            .iter()
            .map(|row| Stands {
                agent: row.agent.clone(),
                name: row.name.clone(),
                at: there.as_ref().unwrap_or(place).shown(Path::new(&row.at)),
                stands: stands(row),
                sought: row.sought.clone().filter(|_| stands(row) == NOT_INSTALLED),
                trusted_by_hand: row.trusted_by_hand,
            })
            .collect(),
        distros: match holds(record, WSL) {
            true => look.distros,
            false => Vec::new(),
        },
        originals: originals
            .into_iter()
            .map(|one| Original {
                at: place.shown(Path::new(&one.at)),
                agent: one.agent,
                state: kebab(one.state),
            })
            .collect(),
    })
}

fn stands(row: &AgentHook) -> &'static str {
    match row.stuck.as_deref() {
        _ if !row.takes => "no-moment",
        _ if row.unread => "unread",
        _ if row.apart => "apart",
        Some("puzzling") => "puzzling",
        Some("linked") => "linked",
        _ if row.present && !row.here => "astray",
        _ if row.present => "there",
        _ if row.installed => "missing",
        _ => NOT_INSTALLED,
    }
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

fn worked_out(
    session: &Session,
    record: &Installed,
    place: &Place,
    wish: Wish,
) -> Result<Option<Change>, Refused> {
    match wish.clone() {
        Wish::New(asked) => made(session, record, wish, &asked).map(Some),
        Wish::Bring(key) => brought(session, record, place, wish, &key).map(Some),
        Wish::On { file, distro } | Wish::Off { file, distro } => {
            if !reached(session, record, &file) || !enters(record, distro.as_deref()) {
                return Err(Refused::Denied);
            }
            let there = distro.is_none().then_some(place);
            let on = matches!(wish, Wish::On { .. });
            let coming = match on {
                true => foreseeing::registering(session, &file, distro.as_deref(), there),
                false => foreseeing::unregistering(session, &file, distro.as_deref(), there),
            }
            .map_err(refused)?;
            if on && misread(&coming.look.name, &coming.look.script) {
                return Err(Refused::Unfit);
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
) -> Result<Change, Refused> {
    mine(session, record)?;
    let Bringing {
        one,
        script,
        trigger,
    } = hooks_found::bringing(session, place, key).map_err(refused)?;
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
                    why: stands(row),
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
) -> Result<Written, Refused> {
    let place = wiring::hooks_place(None).map_err(|_| Refused::Failed)?;
    write(session, record, &place, ticket)
}

fn write(
    session: &Mutex<Session>,
    record: &Installed,
    place: &Place,
    ticket: &str,
) -> Result<Written, Refused> {
    let mut session = held(session);
    let shown = WAITING.of(&record.id, ticket)?;
    if let Err(why) = admitted(record, shown.wish.method()) {
        disown(&record.id);
        return Err(why);
    }
    session.reload().map_err(|_| Refused::Failed)?;
    let done = done(&mut session, record, place, &shown);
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
) -> Result<Written, Refused> {
    let failed = |_: Refusal| Refused::Failed;
    let now = worked_out(session, record, place, shown.wish.clone())?;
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
            turned(foreseeing::unregister(session, file, distro.as_deref(), there).map_err(failed)?)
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
