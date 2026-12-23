pub mod agents;
mod catalog;
mod copilot_homes;
mod files;
pub(crate) mod found_hooks;
mod gemini_extension;
mod hook_clients;
mod hooked;
pub(crate) mod hooks;
mod json;
mod leads;
mod opencode_plugin;
mod patch;
pub(crate) mod places;
mod restoring;
mod running;
mod shape;
pub(crate) mod shared_skills;
pub(crate) mod skill_readers;
mod toml;
mod user_hook_table;
pub mod user_hooks;

use std::path::{Path, PathBuf};

use catalog::{Client, Found, Shape};
use files::{Read, Writes};
use hooked::Hooked;
use leads::{Leads, leads};
use places::Place;

use crate::command;
use crate::platform::{Current, Distros};

const NAME: &str = "tisty";
const WSL: &str = "wsl:";
const COPILOT: &str = "copilot";

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Manual {
    pub file: String,
    pub snippet: String,
    pub cli: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Seen {
    pub id: String,
    pub name: String,
    pub also: Option<String>,
    pub place: Option<String>,
    pub at: String,
    /// It points at this Tisty.
    pub wired: bool,
    /// It points at a Tisty that is not this one.
    pub astray: bool,
    /// Told apart from astray so "Repair" can say the old Tisty was deleted, not just moved.
    pub gone: bool,
    /// It holds an entry of Tisty's that nothing here can tell, so it is left as the person wrote it.
    pub apart: bool,
    pub unread: bool,
    pub installed: bool,
    pub points: Option<String>,
    /// Only a folder that outlives an uninstall says it is here.
    pub maybe: bool,
    /// Its shape is not one Tisty writes, so it is connected by hand.
    pub by_hand: bool,
    pub by_plugin: bool,
    pub manual: Manual,
    /// Only the assistants that run hooks have them.
    pub hooks: Option<hooks::Hooks>,
    /// Another Copilot home that reaches its files through a link, so Tisty leaves it as it is.
    pub linked: Option<copilot_homes::Linked>,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Distro {
    pub name: String,
    /// Windows programs may not run there, so nothing in it can start Tisty.
    pub shut: bool,
    pub command: Option<String>,
}

#[derive(Debug, Clone)]
pub enum Stuck {
    NoSuch,
    Shut,
    /// The Store's alias is turned off, so what would be written runs nowhere.
    AliasOff,
    Unread(String),
    Moved(String),
    Plugged(Bringer),
    Unplugged(Bringer),
    Connected,
    PluginUnread(Bringer, String),
    Puzzling(String),
    Unfixable(String),
    HooksApart(String),
    HooksPuzzling(String),
    Unborn(String),
    Cannot(String),
    Linked(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Bringer {
    Plugin,
    Extension,
}

const BRINGERS: [(&str, Bringer); 2] = [
    ("claude-code", Bringer::Plugin),
    ("gemini-cli", Bringer::Extension),
];

fn bringer(client: &str) -> Option<Bringer> {
    BRINGERS
        .iter()
        .find(|(id, _)| *id == client)
        .map(|(_, by)| *by)
}

pub fn brings(client: &str) -> bool {
    bringer(client).is_some()
}

const PLUGIN_CONNECTS: &str = "claude-code";

pub fn plugin_connects(client: &str) -> bool {
    client == PLUGIN_CONNECTS
}

pub fn bringers() -> impl Iterator<Item = &'static str> {
    BRINGERS.iter().map(|(id, _)| *id)
}

pub fn hooks_brought(
    homes: &agents::Homes,
    readable: &std::collections::BTreeSet<&str>,
) -> std::collections::BTreeSet<&'static str> {
    BRINGERS
        .iter()
        .filter(|(id, _)| readable.contains(id))
        .filter(|(_, by)| brought_by(*by, homes).unwrap_or(false))
        .map(|(id, _)| *id)
        .collect()
}

fn brought_by(by: Bringer, homes: &agents::Homes) -> Result<bool, PathBuf> {
    match by {
        Bringer::Plugin => homes.plugin_brings_hooks(),
        Bringer::Extension => homes.extension_brings_hooks(),
    }
}

fn here() -> Option<Place> {
    Place::here(command::calling())
}

pub fn seen() -> Vec<Seen> {
    here().map(|place| seen_in(&place)).unwrap_or_default()
}

/// Every assistant Tisty knows, whether or not it is here, with how to connect it by hand.
pub fn known() -> Vec<Seen> {
    let Some(place) = here() else {
        return Vec::new();
    };
    catalog::all()
        .iter()
        .filter_map(|client| told(client, &place, None))
        .collect()
}

pub fn distros() -> Vec<String> {
    places::distros()
        .into_iter()
        .map(|(name, _)| name)
        .collect()
}

/// Looked into only when asked: reading a distro's files starts it.
pub fn seen_in_distro(name: &str) -> Option<(Distro, Vec<Seen>)> {
    let place = distro(name)?;
    let found = seen_in(&place);
    Some((
        Distro {
            name: name.to_string(),
            shut: !place.open,
            command: Some(place.command.clone()),
        },
        found,
    ))
}

/// Reading a stopped distro would start it, so only those already running are looked into.
pub fn seen_in_running(names: &[String]) -> Vec<Seen> {
    if names.is_empty() || alias_off() {
        return Vec::new();
    }
    Current
        .running()
        .iter()
        .filter(|one| names.contains(one))
        .filter_map(|one| seen_in_distro(one))
        .flat_map(|(_, seen)| seen)
        .collect()
}

pub use places::DistroHome;

fn registered(name: &str) -> Option<places::Registered> {
    Current
        .registered()
        .into_iter()
        .find(|one| one.name == name)
}

pub fn distro_named(id: &str) -> Option<String> {
    Current
        .registered()
        .into_iter()
        .find(|one| one.id == id)
        .map(|one| one.name)
}

/// The registry's id, which a distro made again under the same name does not keep.
pub fn distro_id(name: &str) -> Option<String> {
    registered(name).map(|one| one.id)
}

/// For Agents, which needs no Windows command to reach it: only a home its default user owns.
pub fn distro_home(name: &str) -> Option<DistroHome> {
    let one = registered(name)?;
    places::distro_home(&one.name, one.uid).filter(|home| Current.owned_by(&one.name, home))
}

pub fn running_distros() -> Vec<String> {
    Current.running()
}

pub fn hooks_place(named: Option<&str>) -> Result<Place, Stuck> {
    match named {
        Some(_) if alias_off() => Err(Stuck::AliasOff),
        Some(named) => distro(named).ok_or(Stuck::NoSuch),
        None => here().ok_or(Stuck::NoSuch),
    }
}

fn distro(name: &str) -> Option<Place> {
    let (_, uid) = places::distros().into_iter().find(|(one, _)| one == name)?;
    places::distro(name, uid, &command::calling())
}

fn seen_in(place: &Place) -> Vec<Seen> {
    let place = &Place {
        copilot: None,
        ..place.clone()
    };
    let all = catalog::all();
    let mut seen: Vec<Seen> = all
        .iter()
        .filter_map(|client| {
            let found = client.found(place)?;
            told(client, place, Some(found))
        })
        .collect();
    if let Some(copilot) = all.iter().find(|client| client.id == COPILOT) {
        seen.extend(copilot_places(place).iter().filter_map(|other| {
            let found = copilot.found(other).unwrap_or(Found::Maybe);
            told(copilot, other, Some(found))
        }));
    }
    seen
}

fn copilot_told(place: &Place) -> Option<PathBuf> {
    place
        .distro
        .is_none()
        .then(copilot_homes::here_told)
        .flatten()
}

fn copilot_places(place: &Place) -> Vec<Place> {
    copilot_homes::homes(place, copilot_told(place).as_deref())
        .into_iter()
        .map(|home| place.with_copilot(home))
        .collect()
}

fn copilot_linked(place: &Place) -> Option<copilot_homes::Linked> {
    place
        .copilot
        .as_ref()
        .and_then(|home| copilot_homes::linked(place, home))
}

/// The place an agent id names: `copilot@work` is Copilot with its files in `~/.copilot-work`.
pub(crate) fn agent_place(place: &Place, id: &str) -> Option<(String, Place)> {
    placed_by(place, id, copilot_homes::home_named)
}

/// The same, also finding a home that lost Copilot's shape: only to take away what was written there.
pub(crate) fn agent_place_left(place: &Place, id: &str) -> Option<(String, Place)> {
    placed_by(place, id, copilot_homes::home_left)
}

/// The name a person knows an agent of a hook by; another Copilot home keeps its id beside it.
#[cfg(tisty_flag = "plugins")]
pub(crate) fn hook_agent_named(id: &str) -> Option<String> {
    let (client, home) = id
        .split_once('@')
        .map_or((id, None), |(one, _)| (one, Some(id)));
    let name = catalog::all()
        .iter()
        .find(|one| one.id == client)?
        .name
        .clone();
    Some(home.map_or_else(|| name.clone(), |home| format!("{name} · {home}")))
}

type HomeFinder = fn(&Place, Option<&Path>, &str) -> Option<places::CopilotHome>;

fn placed_by(place: &Place, id: &str, find: HomeFinder) -> Option<(String, Place)> {
    let Some((client, suffix)) = id.split_once('@') else {
        return Some((id.to_string(), place.clone()));
    };
    if client != COPILOT {
        return None;
    }
    let home = find(place, copilot_told(place).as_deref(), suffix)?;
    Some((client.to_string(), place.with_copilot(home)))
}

pub(crate) fn writable(place: &Place) -> Result<(), Stuck> {
    match (&place.copilot, copilot_linked(place)) {
        (Some(home), Some(_)) => Err(Stuck::Linked(place.shown(&home.root))),
        _ => Ok(()),
    }
}

fn row_id(client: &Client, place: &Place) -> String {
    match &place.copilot {
        Some(home) if client.id == COPILOT => format!("{}@{}", client.id, home.suffix),
        _ => client.id.clone(),
    }
}

fn told(client: &Client, place: &Place, found: Option<Found>) -> Option<Seen> {
    let at = client.file(place)?;
    let (text, unread) = match files::read(&at) {
        Read::Text(text) => (text, false),
        Read::Missing => (String::new(), false),
        Read::Unread => (String::new(), true),
    };
    let points = client.reads(&text);
    let leads = points.as_deref().map(|one| leads(place, one));
    let wired = leads == Some(Leads::Here);
    let astray = leads.is_some_and(Leads::astray);
    let row = row_id(client, place);
    let id = match &place.distro {
        Some(named) => format!("{WSL}{named}:{row}"),
        None => row,
    };
    Some(Seen {
        id,
        name: copilot_named(client, place),
        also: client.also.clone(),
        place: place.distro.clone(),
        at: at.display().to_string(),
        wired,
        astray,
        gone: leads == Some(Leads::Gone),
        apart: !wired && !astray && client.holds(&text),
        unread,
        installed: client.installed(place),
        points,
        maybe: found == Some(Found::Maybe),
        by_hand: client.shape == Shape::Manual,
        by_plugin: false,
        manual: Manual {
            file: at.display().to_string(),
            snippet: client.snippet(NAME, &place.command),
            cli: client
                .cli
                .as_ref()
                .map(|said| said.replace("{command}", &shown(&place.command))),
        },
        hooks: Hooked::of(&client.id).and_then(|kind| kind.seen(place)),
        linked: copilot_linked(place),
    })
}

fn shown(command: &str) -> String {
    match command.contains(' ') {
        true => format!("\"{command}\""),
        false => command.to_string(),
    }
}

pub fn wire(id: &str) -> Result<Vec<Seen>, Stuck> {
    let (client, place, at) = asked(id)?;
    if plugin_connects(&client.id) && brought(Bringer::Plugin, homes_of(&place))? {
        return Err(Stuck::Connected);
    }
    wire_at(&client, &place, &at)?;
    Ok(seen_in(&place))
}

pub fn leave_to_plugin(id: &str) -> Result<Vec<Seen>, Stuck> {
    let (client, place, at) = asked(id)?;
    if !plugin_connects(&client.id) || !brought(Bringer::Plugin, homes_of(&place))? {
        return Err(Stuck::Unplugged(Bringer::Plugin));
    }
    let was = files::text(&at)?;
    if client.holds(&was) {
        let before = files::before(&at);
        let now = disconnected(&client, &was, before.as_deref())
            .ok_or_else(|| Stuck::Unfixable(at.display().to_string()))?;
        let out = Out::of(&was, now, before, lined(&client));
        taken_away(&place, &at, out, &mut Writes::default())?;
    }
    Ok(seen_in(&place))
}

fn wire_at(client: &Client, place: &Place, at: &Path) -> Result<(), Stuck> {
    reachable(place)?;
    let was = files::text(at)?;
    let there = client.holds(&was);
    let told = client.reads(&was).map(|one| leads(place, &one));
    if there && matches!(told, None | Some(Leads::Unsaid)) {
        return Err(Stuck::Moved(at.display().to_string()));
    }
    let puzzling = || match there {
        true => Stuck::Unfixable(at.display().to_string()),
        false => Stuck::Puzzling(at.display().to_string()),
    };
    let now = match client.shape {
        Shape::Manual => return Err(Stuck::NoSuch),
        Shape::Toml => toml::set(&was, &client.key, NAME, &place.command),
        Shape::TomlArray => toml::set_array(&was, &client.key, NAME, &place.command),
        Shape::Patch => patch::set(&was, &client.key, NAME, &place.command),
        _ => json::set_fields(
            &was,
            &client.key,
            NAME,
            &shape::fields(client.shape, &place.command),
        )
        .filter(|now| client.sound(&was, now)),
    }
    .ok_or_else(puzzling)?;
    if client.reads(&now).as_deref() != Some(place.command.as_str()) {
        return Err(puzzling());
    }
    let aside = place.moved_aside(at);
    if aside && !at.is_file() {
        return Err(Stuck::Unborn(at.display().to_string()));
    }
    Writes::default().change(at, &was, &now, aside)
}

pub fn unwire(id: &str) -> Result<Vec<Seen>, Stuck> {
    let (client, place, at) = asked(id)?;
    unwire_at(&client, &place, &at)?;
    Ok(seen_in(&place))
}

// Both texts are worked out before either is written, so a file that cannot be read leaves both as they were.
fn unwire_at(client: &Client, place: &Place, at: &Path) -> Result<(), Stuck> {
    let was = files::text(at)?;
    let before = files::before(at);
    let now = match client.holds(&was) {
        true => disconnected(client, &was, before.as_deref())
            .ok_or_else(|| Stuck::Unfixable(at.display().to_string()))?,
        false => was.clone(),
    };
    let mut writes = Writes::default();
    let hooked = Hooked::of(&client.id).and_then(|kind| Some((kind, kind.file(place)?)));
    let Some((kind, beside)) = hooked else {
        return taken_away(
            place,
            at,
            Out::of(&was, now, before, lined(client)),
            &mut writes,
        );
    };
    if beside == at {
        let now = unhooked(kind, at, &now, before.as_deref())?;
        return taken_away(
            place,
            at,
            Out::of(&was, now, before, lined(client)),
            &mut writes,
        );
    }
    let hooks_was = files::text(&beside)?;
    let hooks_before = files::before(&beside);
    let hooks_now = unhooked(kind, &beside, &hooks_was, hooks_before.as_deref())?;
    taken_away(
        place,
        at,
        Out::of(&was, now, before, lined(client)),
        &mut writes,
    )?;
    let out = Out::of(&hooks_was, hooks_now, hooks_before, false);
    unhook_written(kind, place, &beside, out, &mut writes)
}

fn disconnected(client: &Client, was: &str, before: Option<&str>) -> Option<String> {
    match client.shape {
        Shape::Manual => None,
        Shape::Toml => toml::unset(was, &client.key, NAME),
        Shape::TomlArray => toml::unset_array(was, &client.key, NAME),
        Shape::Patch => patch::unset(was, &client.key, NAME),
        _ => json::unset(was, &client.key, NAME)
            .map(|now| restoring::pruned(now, &client.key, before))
            .filter(|now| client.sound(was, now)),
    }
}

fn lined(client: &Client) -> bool {
    matches!(client.shape, Shape::Toml | Shape::TomlArray | Shape::Patch)
}

struct Out<'a> {
    was: &'a str,
    now: String,
    before: Option<String>,
    lined: bool,
    gone: bool,
}

impl<'a> Out<'a> {
    fn of(was: &'a str, now: String, before: Option<String>, lined: bool) -> Self {
        Out {
            was,
            now,
            before,
            lined,
            gone: false,
        }
    }
}

// Only taking Tisty out comes here: a refresh that pruned would lay `hooks` again at the top of the file.
fn taken_away(place: &Place, at: &Path, out: Out, writes: &mut Writes) -> Result<(), Stuck> {
    let aside = place.moved_aside(at);
    let linked = std::fs::symlink_metadata(at).is_ok_and(|meta| meta.is_symlink());
    let left = match out.gone {
        true => None,
        false => restoring::left(&out.now, out.before.as_deref(), out.lined, aside || linked),
    };
    match &left {
        None => writes.remove(at, out.was)?,
        Some(text) => writes.change(at, out.was, text, aside)?,
    }
    if !tisty_in(place, at, left.as_deref().unwrap_or_default()) {
        writes.forget(at);
    }
    Ok(())
}

fn tisty_in(place: &Place, at: &Path, text: &str) -> bool {
    catalog::all().iter().any(|client| {
        let connected = client.files(place).iter().any(|one| one == at) && client.holds(text);
        let hooked = Hooked::of(&client.id)
            .is_some_and(|kind| kind.file(place).as_deref() == Some(at) && kind.left_in(text));
        connected || hooked
    })
}

pub fn hook(id: &str, skill_use: bool) -> Result<Vec<Seen>, Stuck> {
    let (client, place, _) = asked(id)?;
    unplugged(&client, homes_of(&place))?;
    hook_at_as(&client, &place, skill_use)?;
    Ok(seen_in(&place))
}

#[cfg(test)]
fn hook_at(client: &Client, place: &Place) -> Result<(), Stuck> {
    hook_at_as(client, place, true)
}

fn hook_at_as(client: &Client, place: &Place, skill_use: bool) -> Result<(), Stuck> {
    reachable(place)?;
    let (kind, at) = hooks_of(client, place)?;
    let was = files::text(&at)?;
    if kind.apart_here(&was, place) {
        return Err(Stuck::HooksApart(at.display().to_string()));
    }
    let now = kind
        .with(&was, place, skill_use)
        .ok_or_else(|| Stuck::HooksPuzzling(at.display().to_string()))?;
    Writes::default().change(&at, &was, &now, place.moved_aside(&at))
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct Refreshed {
    pub id: String,
    pub name: String,
}

pub fn hooks_round(readable: &std::collections::BTreeSet<&str>, skill_use: bool) -> Vec<Refreshed> {
    let Some(place) = here().filter(|place| reachable(place).is_ok()) else {
        return Vec::new();
    };
    let all = catalog::all();
    let mut done: Vec<Refreshed> = all
        .iter()
        .filter(|client| refreshed_as(client, &place, readable, skill_use))
        .map(|client| Refreshed {
            id: client.id.clone(),
            name: client.name.clone(),
        })
        .collect();
    if let Some(copilot) = all.iter().find(|client| client.id == COPILOT) {
        done.extend(
            copilot_places(&place)
                .iter()
                .filter(|other| writable(other).is_ok())
                .filter(|other| refreshed_as(copilot, other, readable, skill_use))
                .map(|other| Refreshed {
                    id: row_id(copilot, other),
                    name: copilot_named(copilot, other),
                }),
        );
    }
    done
}

pub(crate) fn copilot_named(client: &Client, place: &Place) -> String {
    match &place.copilot {
        Some(home) => format!("{} · {}", client.name, place.shown(&home.root)),
        None => client.name.clone(),
    }
}

#[cfg(test)]
fn refreshed_at(
    client: &Client,
    place: &Place,
    readable: &std::collections::BTreeSet<&str>,
) -> bool {
    refreshed_as(client, place, readable, true)
}

fn refreshed_as(
    client: &Client,
    place: &Place,
    readable: &std::collections::BTreeSet<&str>,
    skill_use: bool,
) -> bool {
    let Ok((kind, at)) = hooks_of(client, place) else {
        return false;
    };
    if !client.installed(place) {
        return false;
    }
    let unread = !readable.contains(client.id.as_str());
    if brings(&client.id) && (unread || unplugged(client, homes_of(place)).is_err()) {
        return false;
    }
    let Ok(was) = files::text(&at) else {
        return false;
    };
    let Some(now) = kind.refreshed(&was, place, skill_use) else {
        return false;
    };
    Writes::default()
        .change(&at, &was, &now, place.moved_aside(&at))
        .is_ok()
}

fn reachable(place: &Place) -> Result<(), Stuck> {
    match (place.open, place.alias_off()) {
        (false, _) => Err(Stuck::Shut),
        (true, true) => Err(Stuck::AliasOff),
        (true, false) => Ok(()),
    }
}

/// A distro reaches Tisty through this computer's command, so with the alias off it has nothing to run.
pub fn alias_off() -> bool {
    here().is_some_and(|place| place.alias_off())
}

fn homes_of(place: &Place) -> Option<agents::Homes> {
    match place.distro {
        Some(_) => agents::Homes::of(&place.home),
        None => agents::Homes::here(),
    }
}

// The plugin's or the extension's own hooks would run beside these, so without their records read none is written.
fn unplugged(client: &Client, homes: Option<agents::Homes>) -> Result<(), Stuck> {
    let Some(by) = bringer(&client.id) else {
        return Ok(());
    };
    match brought(by, homes)? {
        false => Ok(()),
        true => Err(Stuck::Plugged(by)),
    }
}

fn brought(by: Bringer, homes: Option<agents::Homes>) -> Result<bool, Stuck> {
    homes
        .map_or(Ok(false), |homes| brought_by(by, &homes))
        .map_err(|at| Stuck::PluginUnread(by, at.display().to_string()))
}

fn still_plugged(client: &Client, homes: Option<agents::Homes>) -> Result<(), Stuck> {
    let by = bringer(&client.id).unwrap_or(Bringer::Plugin);
    match brings(&client.id) && brought(by, homes)? {
        true => Ok(()),
        false => Err(Stuck::Unplugged(by)),
    }
}

fn hooks_of(client: &Client, place: &Place) -> Result<(Hooked, PathBuf), Stuck> {
    let kind = Hooked::of(&client.id).ok_or(Stuck::NoSuch)?;
    let at = kind.file(place).ok_or(Stuck::NoSuch)?;
    Ok((kind, at))
}

pub fn unhook(id: &str) -> Result<Vec<Seen>, Stuck> {
    let (client, place, _) = asked(id)?;
    unhook_at(&client, &place)?;
    Ok(seen_in(&place))
}

fn unhook_at(client: &Client, place: &Place) -> Result<(), Stuck> {
    let (kind, at) = hooks_of(client, place)?;
    let was = files::text(&at)?;
    let before = files::before(&at);
    let now = unhooked(kind, &at, &was, before.as_deref())?;
    let out = Out::of(&was, now, before, false);
    unhook_written(kind, place, &at, out, &mut Writes::default())
}

fn unhooked(kind: Hooked, at: &Path, was: &str, before: Option<&str>) -> Result<String, Stuck> {
    match kind.hooked(was) {
        true => kind
            .taken_away(was, before)
            .ok_or_else(|| Stuck::HooksPuzzling(at.display().to_string())),
        false => Ok(was.to_string()),
    }
}

fn unhook_written(
    kind: Hooked,
    place: &Place,
    at: &Path,
    out: Out,
    writes: &mut Writes,
) -> Result<(), Stuck> {
    let gone = kind.gone_when(out.was, &out.now);
    taken_away(place, at, Out { gone, ..out }, writes)
}

#[derive(Debug, Clone, Default, serde::Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Mend {
    /// What the connection was said to point at, so nothing that changed since is written over.
    pub connection: Option<String>,
    pub hooks: Vec<String>,
    /// The plugin brings them too, so the ones left behind go instead of running twice.
    pub hooks_out: bool,
}

#[derive(Debug)]
pub struct Mended {
    pub seen: Vec<Seen>,
    pub connection: Option<Stuck>,
    pub hooks: Option<Stuck>,
}

pub fn mend(id: &str, ask: &Mend) -> Result<Mended, Stuck> {
    let (client, place, at) = asked(id)?;
    let (connection, hooks) = mend_guarded(&client, &place, &at, ask, homes_of(&place));
    Ok(Mended {
        seen: seen_in(&place),
        connection,
        hooks,
    })
}

fn mend_guarded(
    client: &Client,
    place: &Place,
    at: &Path,
    ask: &Mend,
    homes: Option<agents::Homes>,
) -> (Option<Stuck>, Option<Stuck>) {
    let refused = match (ask.hooks.is_empty(), ask.hooks_out) {
        (true, _) => Ok(()),
        (false, true) => still_plugged(client, homes),
        (false, false) => unplugged(client, homes),
    };
    let Err(why) = refused else {
        return mend_at(client, place, at, ask);
    };
    let connection = Mend {
        hooks: Vec::new(),
        ..ask.clone()
    };
    (mend_at(client, place, at, &connection).0, Some(why))
}

fn mend_at(
    client: &Client,
    place: &Place,
    at: &Path,
    ask: &Mend,
) -> (Option<Stuck>, Option<Stuck>) {
    if let Err(why) = reachable(place) {
        return (Some(why.clone()), Some(why));
    }
    let mut writes = Writes::default();
    let connection = ask
        .connection
        .as_deref()
        .and_then(|named| repointed(client, place, at, named, &mut writes).err());
    let hooks = match ask.hooks.is_empty() {
        true => None,
        false => hooks_repointed(client, place, ask, &mut writes).err(),
    };
    (connection, hooks)
}

fn repointed(
    client: &Client,
    place: &Place,
    at: &Path,
    named: &str,
    writes: &mut Writes,
) -> Result<(), Stuck> {
    let was = files::text(at)?;
    if client.reads(&was).as_deref() != Some(named) || !leads(place, named).astray() {
        return Err(Stuck::Moved(at.display().to_string()));
    }
    let now = match client.shape {
        Shape::Manual => None,
        Shape::Toml => toml::repoint(&was, &client.key, NAME, &place.command),
        Shape::TomlArray => toml::repoint_array(&was, &client.key, NAME, &place.command),
        Shape::Patch => patch::repoint(&was, &client.key, NAME, &place.command),
        _ => json::repoint(&was, &client.key, NAME, &place.command)
            .filter(|now| client.sound(&was, now)),
    }
    .ok_or_else(|| Stuck::Unfixable(at.display().to_string()))?;
    writes.change(at, &was, &now, place.moved_aside(at))
}

fn hooks_repointed(
    client: &Client,
    place: &Place,
    ask: &Mend,
    writes: &mut Writes,
) -> Result<(), Stuck> {
    let (kind, at) = hooks_of(client, place)?;
    let shown = at.display().to_string();
    let was = files::text(&at)?;
    let before = files::before(&at);
    let own = match ask.hooks_out {
        true => kind.without_those(&was, place, &ask.hooks, before.as_deref()),
        false => kind.repointed(&was, place, &ask.hooks),
    }
    .ok_or_else(|| Stuck::HooksPuzzling(shown.clone()))?;
    // The person's hooks that cannot move cleanly stay as they were and keep asking; Tisty's own are fixed anyway.
    let now = kind.theirs_repointed(own, place, &ask.hooks);
    match now == was {
        true => Err(Stuck::Moved(shown)),
        false if ask.hooks_out => {
            let now = kind
                .pruned(now, before.as_deref())
                .ok_or_else(|| Stuck::HooksPuzzling(shown.clone()))?;
            unhook_written(kind, place, &at, Out::of(&was, now, before, false), writes)
        }
        false => writes.change(&at, &was, &now, place.moved_aside(&at)),
    }
}

fn asked(id: &str) -> Result<(Client, Place, PathBuf), Stuck> {
    let (place, row) = match id.strip_prefix(WSL).and_then(|rest| rest.rsplit_once(':')) {
        Some(_) if alias_off() => return Err(Stuck::AliasOff),
        Some((named, client)) => (distro(named).ok_or(Stuck::NoSuch)?, client),
        None => (here().ok_or(Stuck::NoSuch)?, id),
    };
    let (client_id, place) = agent_place(&place, row).ok_or(Stuck::NoSuch)?;
    writable(&place)?;
    let client = catalog::all()
        .into_iter()
        .find(|it| it.id == client_id)
        .ok_or(Stuck::NoSuch)?;
    let at = client.file(&place).ok_or(Stuck::NoSuch)?;
    Ok((client, place, at))
}

#[cfg(test)]
#[path = "wiring_test.rs"]
mod tests;

#[cfg(test)]
#[path = "wiring_shapes_test.rs"]
mod shapes_tests;

#[cfg(test)]
#[path = "wiring_round_test.rs"]
mod round_tests;

#[cfg(test)]
#[path = "wiring_restore_test.rs"]
mod restore_tests;

#[cfg(test)]
#[path = "wiring_matrix_test.rs"]
mod matrix_tests;

#[cfg(test)]
#[path = "wiring_prune_test.rs"]
mod prune_tests;
