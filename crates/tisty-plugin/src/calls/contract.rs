use std::collections::BTreeSet;

use schemars::generate::SchemaSettings;
use schemars::{JsonSchema, SchemaGenerator};
use serde_json::{Map, Value, json};

use super::agents::{
    AgentsAddLead, AgentsCheck, AgentsCopyRule, AgentsCreateHook, AgentsCreateRule,
    AgentsCreateSkill, AgentsGet, AgentsGetCopy, AgentsGetDiff, AgentsGetHook, AgentsGetMeters,
    AgentsGetReaders, AgentsGetWaiting, AgentsKeep, AgentsList, AgentsListHooks,
    AgentsListSessions, AgentsMoveSkill, AgentsOpenImport, AgentsPlanSkill, AgentsRunHook,
    AgentsSetHere, AgentsSetHook, AgentsSetHookEntry,
};
use super::asks::{NoticesShow, ProcessesRun};
use super::block::{
    BlockChanged, BlockDecided, BlockDraw, BlockGet, BlockHold, BlockOpen, BlockPropose,
    BlockResize, BlockSetDrawing, BlockUpdate,
};
use super::blocks::DocsListBlocks;
use super::cards::{CardChanged, CardCopyPath, CardOpenMenu, CardResize};
use super::computer::{NetworkFetch, PlatformListWsl, SyncCheck};
use super::docs::{
    DocsAddEntry, DocsAppend, DocsCreate, DocsGet, DocsList, DocsListFolders, DocsMoveEntry,
    DocsUnflag, DocsUpdate,
};
use super::events::EventsChanged;
use super::fault::{CauseData, ChangedData, InvalidData, SaidData, UnfitData};
use super::heard::{CaptureKeep, CommandRun, LookChanged, Ping, SettingsChanged};
use super::items::UiSetItems;
use super::linked::{
    LinkedAsk, LinkedCheck, LinkedGet, LinkedListArgs, LinkedPropose, LinkedResolve,
};
use super::links::{LinksGetCard, LinksGetFile, LinksGetNetwork, LinksGetPreview};
use super::own::{SettingsGet, StoreDelete, StoreGet, StoreList, StoreSet};
use super::permissions::{PermissionsAsk, PermissionsChanged, PermissionsCheck};
use super::round::SyncRun;
use super::search::{DocsSearch, TasksSearch};
use super::share::{
    AbsentData, FullData, LaterData, ShareCheck, ShareCreate, ShareDelete, ShareRenew,
};
use super::sheets::{SheetChanged, SheetHold, SheetResize};
use super::tasks::{
    TasksAddNote, TasksCreate, TasksGet, TasksList, TasksListLists, TasksListNotes,
    TasksListRecords,
};
use super::trees::TreeShow;
use super::ui::{UiCopy, UiLeave, UiOpen, UiSave};
use super::{
    Call, LONGEST_MESSAGE, LONGEST_WAIT_MS, LacksData, MOST_AT_ONCE, MOST_PER_SECOND,
    MOST_RUNNING_EACH, Refused, read,
};
use crate::api::SERVED;
use crate::bridge::{FREE, Method, PLUGIN_METHODS, WINDOW_METHODS};
use crate::going::{CALLS, Going};
use crate::permission::{Rule, rule_of};
use crate::shape;

const OPENRPC: &str = "1.3.2";
const SCHEMAS: &str = "/components/schemas";
const REFUSAL: &str = "Refusal";
const WHERE_IT_LIVES: &str = "This API lives in Tisty: Rust and the window answer every call. The tisty-api package holds only its types and this contract, with nothing to run. An answer, or what Tisty tells a plugin, may bring more in a later version of the same major number: another field, or another value in a list of words. Read what you know and leave the rest. A call may also be refused with a word its errors do not name: take it as failed. A limit on how often holds the whole plugin, not each of its pages, and Tisty may let its own plugins past it; messagesASecond and callsAtOnce of the whole API hold each page. A message longer than messageCharacters is refused as too-big; one eight times as long, or more than messagesASecond in one second, and Tisty lets the page go.";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Who {
    Tisty,
    Window,
    Plugin,
}

#[derive(Debug, Clone, Copy)]
pub struct Text {
    pub summary: &'static str,
    pub description: &'static str,
    pub who: Who,
    pub since: &'static str,
    pub result: &'static str,
    pub refusals: &'static [(Refused, &'static str)],
    pub limits: &'static [(&'static str, u64)],
}

#[derive(Debug)]
pub struct Example<V> {
    pub name: &'static str,
    pub args: Value,
    pub value: V,
}

pub trait Described: Call + JsonSchema
where
    Self::Value: JsonSchema,
{
    const TEXT: Text;
    const OR: &'static [&'static str] = &[];
    /// Only of a call the window answers: `Method::also` says it of the rest.
    const ALSO: &'static [&'static str] = &[];
    /// What only part of the call needs, as one of the places it writes to.
    const MAY: &'static [&'static str] = &[];
    const ASKS_THE_PERSON: bool = false;

    fn examples() -> Vec<Example<Self::Value>>;
}

const ANY_CALL: &[Refused] = &[
    Refused::Unknown,
    Refused::Invalid,
    Refused::Denied,
    Refused::Busy,
    Refused::Cancelled,
    Refused::Stopped,
    Refused::Failed,
];

type Schema = fn(&mut SchemaGenerator) -> schemars::Schema;
const FROM_A_PLUGIN: &[Refused] = &[
    Refused::Absent,
    Refused::Busy,
    Refused::Full,
    Refused::Unfit,
];

const DATA: &[(Refused, Schema)] = &[
    (
        Refused::Invalid,
        SchemaGenerator::subschema_for::<InvalidData>,
    ),
    (Refused::Denied, SchemaGenerator::subschema_for::<LacksData>),
    (
        Refused::Changed,
        SchemaGenerator::subschema_for::<ChangedData>,
    ),
    (Refused::Unfit, SchemaGenerator::subschema_for::<UnfitData>),
    (Refused::Barred, SchemaGenerator::subschema_for::<LacksData>),
    (
        Refused::Absent,
        SchemaGenerator::subschema_for::<AbsentData>,
    ),
    (Refused::Busy, SchemaGenerator::subschema_for::<LaterData>),
    (Refused::Full, SchemaGenerator::subschema_for::<FullData>),
];

fn permission(name: &str) -> Result<Option<&'static Rule>, String> {
    let id = match Method::named(name) {
        Some(method) => Some(method.permission()),
        None => WINDOW_METHODS
            .iter()
            .map(|(one, permission)| (*one, Some(*permission)))
            .chain(PLUGIN_METHODS.iter().copied())
            .chain(FREE.iter().map(|one| (*one, None)))
            .find(|(one, _)| *one == name)
            .map(|(_, permission)| permission)
            .ok_or_else(|| format!("{name} is not a method of Tisty"))?,
    };
    id.map(|id| {
        rule_of(id).ok_or_else(|| format!("{name} asks for {id}, which is not a permission"))
    })
    .transpose()
}

fn asked_for(rule: &Rule) -> Value {
    let mut said = json!({ "id": rule.id, "risk": rule.class.name() });
    if let Some(reach) = rule.narrowing.field() {
        said["reach"] = json!(reach);
    }
    said
}

/// Written however long it takes, so no wait is told: a page that gave up on one would ask for it twice.
fn writes(name: &str) -> bool {
    matches!(
        name,
        "docs.update"
            | "docs.append"
            | "docs.addEntry"
            | "docs.create"
            | "docs.unflag"
            | "docs.moveEntry"
            | "tasks.create"
            | "tasks.addNote"
            | "store.set"
            | "store.delete"
    )
}

fn limits(asks: bool, name: &str, text: &Text) -> Map<String, Value> {
    let mut all = Map::new();
    if !asks && !writes(name) {
        all.insert("timeoutMs".to_owned(), json!(LONGEST_WAIT_MS));
    }
    if text.who == Who::Tisty {
        all.insert("runningAtOnce".to_owned(), json!(MOST_RUNNING_EACH));
    }
    let own = text.limits.iter();
    all.extend(own.map(|(name, most)| ((*name).to_owned(), json!(most))));
    all
}

fn told(at: &str, said: &str) -> Result<(), String> {
    match said.trim().is_empty() {
        true => Err(format!("{at} has no text")),
        false => Ok(()),
    }
}

fn shapes(schema: &mut Value) -> Vec<&mut Map<String, Value>> {
    let Some(schema) = schema.as_object_mut() else {
        return Vec::new();
    };
    if let Some(union) = ["anyOf", "oneOf"]
        .into_iter()
        .find(|it| schema.contains_key(*it))
    {
        return schema
            .get_mut(union)
            .and_then(Value::as_array_mut)
            .map(|all| all.iter_mut().filter_map(Value::as_object_mut).collect())
            .unwrap_or_default();
    }
    vec![schema]
}

// What Tisty tells a plugin may bring one more field in a later version, so no schema of it is closed.
fn opened(schema: &mut Value) {
    match schema {
        Value::Object(all) => {
            if all.get("additionalProperties") == Some(&Value::Bool(false)) {
                all.remove("additionalProperties");
            }
            all.values_mut().for_each(opened);
        }
        Value::Array(all) => all.iter_mut().for_each(opened),
        _ => {}
    }
}

fn named_in(schema: &Value, names: &mut BTreeSet<String>) {
    match schema {
        Value::Object(all) => {
            if let Some(name) = all.get("$ref").and_then(Value::as_str) {
                names.extend(name.rsplit('/').next().map(str::to_owned));
            }
            all.values().for_each(|one| named_in(one, names));
        }
        Value::Array(all) => all.iter().for_each(|one| named_in(one, names)),
        _ => {}
    }
}

fn reached_from<'a>(
    roots: impl Iterator<Item = &'a Value>,
    all: &Map<String, Value>,
) -> BTreeSet<String> {
    let mut names = BTreeSet::new();
    roots.for_each(|one| named_in(one, &mut names));
    loop {
        let mut more = names.clone();
        let known = names.iter().filter_map(|name| all.get(name));
        known.for_each(|one| named_in(one, &mut more));
        if more.len() == names.len() {
            return names;
        }
        names = more;
    }
}

fn without_default(schema: &mut Value) {
    for shape in shapes(schema) {
        let fields = shape.get_mut("properties").and_then(Value::as_object_mut);
        for field in fields.into_iter().flat_map(Map::values_mut) {
            if let Some(field) = field.as_object_mut() {
                field.remove("default");
            }
        }
    }
}

fn params(name: &str, schema: &mut Value) -> Result<Vec<Value>, String> {
    let shapes = shapes(schema);
    let only = shapes.len() == 1;
    let mut params: Vec<Value> = Vec::new();
    for shape in shapes {
        let required = shape.get("required").cloned().unwrap_or_default();
        let fields = shape.get("properties").and_then(Value::as_object);
        for (field, schema) in fields.into_iter().flatten() {
            let mut schema = schema.clone();
            let text = schema
                .as_object_mut()
                .and_then(|it| it.remove("description"))
                .and_then(|it| it.as_str().map(str::to_owned))
                .unwrap_or_default();
            told(&format!("{name}.{field}"), &text)?;
            let needed = only
                && required
                    .as_array()
                    .is_some_and(|all| all.iter().any(|one| one == field));
            params.push(json!({
                "name": field,
                "required": needed,
                "description": text,
                "schema": schema,
            }));
        }
    }
    params.sort_by_key(|one| one["required"] != true);
    Ok(params)
}

fn fields_told(name: &str, schema: &Value) -> Result<(), String> {
    let fields = schema.get("properties").and_then(Value::as_object);
    for (field, one) in fields.into_iter().flatten() {
        let said = one.get("description").and_then(Value::as_str);
        told(&format!("{name}.{field}"), said.unwrap_or_default())?;
    }
    Ok(())
}

const PAGES: &[(&str, &str)] = &[
    (
        "main",
        "The one that runs out of sight and hears the commands.",
    ),
    ("view", "A view of the sidebar."),
    ("block", "A block inside a document."),
    ("block-window", "The window of its own of a block."),
    ("block-picture", "A block drawn as an image, out of sight."),
    ("sheet", "A document of a type the plugin shows whole."),
    (
        "card",
        "A card over a document of the AGENTS folder, and over no other.",
    ),
];

fn page_kind() -> Value {
    let words = PAGES
        .iter()
        .map(|(word, said)| json!({ "const": word, "description": said }))
        .collect::<Vec<_>>();
    json!({ "description": "Which page of the plugin this is.", "oneOf": words })
}

fn hello() -> Value {
    let of = |name: &str, said: &str| json!({ "description": said, "allOf": [{ "$ref": format!("#{SCHEMAS}/{name}") }] });
    json!({
        "description": "What Tisty says once to a page as it loads, by postMessage, with the only port it ever gives. Every call goes through that port, as a text in JSON-RPC 2.0.",
        "type": "object",
        "properties": {
            "kind": { "description": "It is always hello.", "type": "string", "const": "hello" },
            "api": { "description": "The version of the API Tisty serves, as major.minor.", "type": "string" },
            "page": of("PageKind", "Which page of the plugin this is."),
            "permissions": {
                "description": "The permissions the person gave the plugin.",
                "type": "array",
                "items": { "type": "string" },
            },
            "look": of("LookChangedArgs", "How Tisty looks now. look.changed tells the next one."),
            "near": {
                "description": "The task, the document or the tag to start beside, as links.getCard takes it. Only the official view of the brain gets it: no other view is opened from a document.",
                "type": "string",
            },
            "sheet": of("SheetChangedArgs", "The document a sheet shows. Only in a sheet."),
            "card": of("CardChangedArgs", "The document a card is over. Only in a card."),
        },
        "required": ["kind", "api", "page", "permissions", "look"],
    })
}

fn refusal() -> Value {
    let words = Refused::ALL
        .iter()
        .map(|one| json!({ "const": one.word(), "description": one.when() }))
        .collect::<Vec<_>>();
    json!({
        "description": "Why a call was refused. None of them counts against the plugin.",
        "oneOf": words,
    })
}

struct Made {
    going: &'static [Going],
    asked: SchemaGenerator,
    given: SchemaGenerator,
    args: Map<String, Value>,
    told: BTreeSet<String>,
    methods: Vec<Value>,
    data: Map<String, Value>,
}

impl Made {
    fn new(going: &'static [Going]) -> Self {
        let settings = || SchemaSettings::draft07().with(|it| it.definitions_path = SCHEMAS.into());
        Self {
            going,
            asked: settings().for_deserialize().into_generator(),
            given: settings().for_serialize().into_generator(),
            args: Map::new(),
            told: BTreeSet::new(),
            methods: Vec::new(),
            data: Map::new(),
        }
    }

    fn data(&mut self, why: Refused, schema: Schema) {
        let said = schema(&mut self.given).to_value();
        self.data.insert(why.word().to_owned(), said);
    }

    fn worded(&mut self) {
        let said = self.given.subschema_for::<SaidData>().to_value();
        let cause = self.given.subschema_for::<CauseData>().to_value();
        for why in Refused::ALL {
            let data = match self.data.remove(why.word()) {
                Some(own) if *why == Refused::Unfit => {
                    json!({ "anyOf": [{ "allOf": [cause, said] }, own] })
                }
                // A plugin sends this data too, and never with Tisty's words.
                Some(own) if FROM_A_PLUGIN.contains(why) => json!({ "anyOf": [own, said] }),
                Some(own) if *why == Refused::Denied => json!({ "allOf": [own, said] }),
                Some(own) => json!({ "anyOf": [{ "allOf": [own, said] }, said] }),
                None => said.clone(),
            };
            self.data.insert(why.word().to_owned(), data);
        }
    }

    fn method<C: Described>(&mut self) -> Result<(), String>
    where
        C::Value: JsonSchema,
    {
        let (name, text) = (C::NAME, C::TEXT);
        let rules = |ids: &[&str]| {
            let each = ids.iter().map(|id| {
                rule_of(id)
                    .ok_or_else(|| format!("{name} asks for {id}, which is not a permission"))
            });
            each.collect::<Result<Vec<_>, String>>()
        };
        let mut others = rules(C::OR)?;
        others.extend(
            Method::named(name)
                .and_then(Method::beside)
                .and_then(rule_of),
        );
        let mut also = rules(C::ALSO)?;
        also.extend(Method::named(name).and_then(Method::also).and_then(rule_of));
        let mut of = Vec::from_iter(permission(name)?);
        let needs = if others.is_empty() { "all" } else { "any" };
        match others.is_empty() {
            true => of.append(&mut also),
            false => of.append(&mut others),
        }
        let said = |rules: Vec<&'static Rule>| rules.into_iter().map(asked_for).collect::<Value>();
        let mut permissions = json!({ "needs": needs, "of": said(of) });
        if !also.is_empty() {
            permissions["also"] = said(also);
        }
        let may = rules(C::MAY)?;
        if !may.is_empty() {
            permissions["may"] = said(may);
        }
        told(name, text.summary)?;
        let type_name = C::schema_name();
        self.asked.subschema_for::<C>();
        let mut schema = self
            .asked
            .definitions_mut()
            .remove(type_name.as_ref())
            .ok_or_else(|| format!("{name} has no arguments of its own"))?;
        without_default(&mut schema);
        let args = format!("{type_name}Args");
        if text.who == Who::Plugin {
            opened(&mut schema);
            self.told.insert(args.clone());
        }
        let params = params(name, &mut schema)?;
        self.args.insert(args.clone(), schema);

        let mut errors = Vec::new();
        let mut whens = Map::new();
        for (why, when) in text.refusals {
            told(&format!("{name}, {}", why.word()), when)?;
            errors.push(json!({ "$ref": format!("#/components/errors/{}", why.word()) }));
            whens.insert(why.word().to_owned(), json!(when));
        }

        let mut examples = Vec::new();
        for one in C::examples() {
            read::<C>(&one.args)
                .map_err(|_| format!("{name} refuses its example {:?}", one.name))?;
            let given = one.args.as_object().into_iter().flatten();
            let value = serde_json::to_value(&one.value).map_err(|why| why.to_string())?;
            examples.push(json!({
                "name": one.name,
                "params": given
                    .map(|(name, value)| json!({ "name": name, "value": value }))
                    .collect::<Vec<_>>(),
                "result": { "name": text.result, "value": value },
            }));
        }
        if examples.is_empty() {
            return Err(format!("{name} has no example"));
        }

        let mut method = json!({
            "name": name,
            "summary": text.summary,
            "description": text.description,
            "tags": [{ "name": name.split('.').next().unwrap_or(name) }],
            "paramStructure": "by-name",
            "params": params,
            "result": { "name": text.result, "schema": self.given.subschema_for::<C::Value>() },
            "errors": errors,
            "examples": examples,
            "x-implemented-by": [match text.who {
                Who::Tisty => "tisty",
                Who::Window => "window",
                Who::Plugin => "plugin",
            }],
            "x-tisty-args": { "$ref": format!("#{SCHEMAS}/{args}") },
            "x-tisty-permissions": permissions,
            "x-tisty-limits": limits(C::ASKS_THE_PERSON, name, &text),
            "x-tisty-since": text.since,
            "x-tisty-errors": whens,
        });
        if C::ASKS_THE_PERSON {
            method["x-tisty-asks-the-person"] = json!(true);
        }
        if let Some(going) = self.going.iter().find(|one| one.name == name) {
            method["deprecated"] = json!(true);
            method["x-tisty-deprecated"] = json!(going);
        }
        self.methods.push(method);
        Ok(())
    }

    fn whole(mut self) -> Result<Value, String> {
        let mut schemas = self.given.take_definitions(true);
        for (name, schema) in &schemas {
            let said = schema.get("description").and_then(Value::as_str);
            told(name, said.unwrap_or_default())?;
            fields_told(name, schema)?;
        }
        let mut asked = self.asked.take_definitions(true);
        let of = |told: bool| {
            let args = self.args.iter();
            let some = args.filter(|(name, _)| self.told.contains(*name) == told);
            reached_from(some.map(|(_, one)| one), &asked)
        };
        for name in of(true).difference(&of(false)) {
            asked.get_mut(name).into_iter().for_each(opened);
        }
        for (name, schema) in asked.into_iter().chain(self.args) {
            if schemas.get(&name).is_some_and(|other| *other != schema) {
                return Err(format!("{name} is two different types"));
            }
            schemas.insert(name, schema);
        }
        let mut errors = Map::new();
        for one in Refused::ALL {
            told(one.word(), one.when())?;
            let said = json!({ "code": one.number(), "message": one.word() });
            errors.insert(one.word().to_owned(), said);
        }
        let any_call = ANY_CALL
            .iter()
            .map(|one| (one.word().to_owned(), json!(one.when())))
            .collect::<Map<_, _>>();
        schemas.insert(REFUSAL.to_owned(), refusal());
        schemas.insert("PageKind".to_owned(), page_kind());
        schemas.insert("Hello".to_owned(), hello());
        let (major, minor) = SERVED[SERVED.len() - 1];
        Ok(json!({
            "openrpc": OPENRPC,
            "info": {
                "title": "Tisty plugin API",
                "description": WHERE_IT_LIVES,
                "version": format!("{major}.{minor}.0"),
                "license": { "name": "MIT" },
            },
            "methods": self.methods,
            "components": { "schemas": schemas, "errors": errors },
            "x-tisty-hello": { "$ref": format!("#{SCHEMAS}/Hello") },
            "x-tisty-limits": {
                "messageCharacters": LONGEST_MESSAGE,
                "messagesASecond": MOST_PER_SECOND,
                "callsAtOnce": MOST_AT_ONCE,
            },
            "x-tisty-errors": any_call,
            "x-tisty-error-data": self.data,
            "x-tisty-manifest": shape::told(),
        }))
    }
}

// One that goes away and does not say what to use instead leaves whoever uses it with no way out.
fn way_out(at: &str, said: &Value) -> Result<(), String> {
    match said {
        Value::Array(all) => all.iter().try_for_each(|one| way_out(at, one)),
        Value::Object(all) => {
            let going = &said["x-tisty-deprecated"];
            let named = ["since", "instead"]
                .iter()
                .all(|key| going[key].is_string());
            if said["deprecated"] == true && !named {
                return Err(format!(
                    "{at} goes away and does not say what to use instead"
                ));
            }
            all.iter().try_for_each(|(key, one)| way_out(key, one))
        }
        _ => Ok(()),
    }
}

pub fn openrpc() -> Result<Value, String> {
    let said = made(CALLS)?;
    way_out("the contract", &said)?;
    Ok(said)
}

fn made(going: &'static [Going]) -> Result<Value, String> {
    let mut made = Made::new(going);
    for (why, schema) in DATA {
        made.data(*why, *schema);
    }
    made.worded();
    made.method::<AgentsAddLead>()?;
    made.method::<AgentsCheck>()?;
    made.method::<AgentsCopyRule>()?;
    made.method::<AgentsCreateHook>()?;
    made.method::<AgentsCreateRule>()?;
    made.method::<AgentsCreateSkill>()?;
    made.method::<AgentsGet>()?;
    made.method::<AgentsGetCopy>()?;
    made.method::<AgentsGetDiff>()?;
    made.method::<AgentsGetHook>()?;
    made.method::<AgentsGetMeters>()?;
    made.method::<AgentsKeep>()?;
    made.method::<AgentsList>()?;
    made.method::<AgentsListHooks>()?;
    made.method::<AgentsGetReaders>()?;
    made.method::<AgentsListSessions>()?;
    made.method::<AgentsGetWaiting>()?;
    made.method::<AgentsMoveSkill>()?;
    made.method::<AgentsOpenImport>()?;
    made.method::<AgentsPlanSkill>()?;
    made.method::<AgentsRunHook>()?;
    made.method::<AgentsSetHere>()?;
    made.method::<AgentsSetHook>()?;
    made.method::<AgentsSetHookEntry>()?;
    made.method::<BlockChanged>()?;
    made.method::<BlockDecided>()?;
    made.method::<BlockDraw>()?;
    made.method::<BlockGet>()?;
    made.method::<BlockHold>()?;
    made.method::<BlockOpen>()?;
    made.method::<BlockPropose>()?;
    made.method::<BlockResize>()?;
    made.method::<BlockSetDrawing>()?;
    made.method::<BlockUpdate>()?;
    made.method::<DocsList>()?;
    made.method::<DocsGet>()?;
    made.method::<DocsListFolders>()?;
    made.method::<DocsUpdate>()?;
    made.method::<DocsAppend>()?;
    made.method::<DocsAddEntry>()?;
    made.method::<DocsCreate>()?;
    made.method::<DocsUnflag>()?;
    made.method::<DocsMoveEntry>()?;
    made.method::<DocsSearch>()?;
    made.method::<DocsListBlocks>()?;
    made.method::<EventsChanged>()?;
    made.method::<LinkedAsk>()?;
    made.method::<LinkedCheck>()?;
    made.method::<LinkedGet>()?;
    made.method::<LinkedListArgs>()?;
    made.method::<LinkedPropose>()?;
    made.method::<LinkedResolve>()?;
    made.method::<LinksGetNetwork>()?;
    made.method::<LinksGetCard>()?;
    made.method::<LinksGetFile>()?;
    made.method::<LinksGetPreview>()?;
    made.method::<CaptureKeep>()?;
    made.method::<CardChanged>()?;
    made.method::<CardCopyPath>()?;
    made.method::<CardOpenMenu>()?;
    made.method::<CardResize>()?;
    made.method::<CommandRun>()?;
    made.method::<LookChanged>()?;
    made.method::<NetworkFetch>()?;
    made.method::<NoticesShow>()?;
    made.method::<PermissionsAsk>()?;
    made.method::<PermissionsChanged>()?;
    made.method::<PermissionsCheck>()?;
    made.method::<Ping>()?;
    made.method::<PlatformListWsl>()?;
    made.method::<ProcessesRun>()?;
    made.method::<SettingsChanged>()?;
    made.method::<SettingsGet>()?;
    made.method::<ShareCheck>()?;
    made.method::<ShareCreate>()?;
    made.method::<ShareDelete>()?;
    made.method::<ShareRenew>()?;
    made.method::<SheetChanged>()?;
    made.method::<SheetHold>()?;
    made.method::<SheetResize>()?;
    made.method::<StoreGet>()?;
    made.method::<StoreSet>()?;
    made.method::<StoreDelete>()?;
    made.method::<StoreList>()?;
    made.method::<SyncCheck>()?;
    made.method::<SyncRun>()?;
    made.method::<TasksList>()?;
    made.method::<TasksGet>()?;
    made.method::<TasksListLists>()?;
    made.method::<TasksCreate>()?;
    made.method::<TasksAddNote>()?;
    made.method::<TasksListNotes>()?;
    made.method::<TasksListRecords>()?;
    made.method::<TasksSearch>()?;
    made.method::<TreeShow>()?;
    made.method::<UiCopy>()?;
    made.method::<UiLeave>()?;
    made.method::<UiOpen>()?;
    made.method::<UiSave>()?;
    made.method::<UiSetItems>()?;
    made.whole()
}

#[cfg(test)]
#[path = "contract_test.rs"]
mod tests;
