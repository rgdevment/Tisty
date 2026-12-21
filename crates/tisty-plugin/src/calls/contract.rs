use std::collections::BTreeSet;

use schemars::generate::SchemaSettings;
use schemars::{JsonSchema, SchemaGenerator};
use serde_json::{Map, Value, json};

use super::docs::DocsRead;
use super::tasks::TasksCreate;
use super::ui::UiOpen;
use super::{Call, LONGEST_WAIT_MS, MOST_RUNNING_EACH, Refused, read};
use crate::api::SERVED;
use crate::bridge::{Method, WINDOW_METHODS};
use crate::permission::{Narrowing, Rule, rule_of};

const OPENRPC: &str = "1.3.2";
const SCHEMAS: &str = "/components/schemas";
const REFUSAL: &str = "Refusal";
const WHERE_IT_LIVES: &str = "This API lives in Tisty: Rust and the window answer every call. The tisty-api package holds only its types and this contract, with nothing to run.";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Who {
    Tisty,
    Window,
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

    fn examples() -> Vec<Example<Self::Value>>;
}

#[derive(Debug, Clone, Copy)]
pub struct Told {
    pub word: &'static str,
    pub number: i32,
    pub when: &'static str,
}

const STOPPED: Told = Told {
    word: "stopped",
    number: 4,
    when: "The page that called was let go before the answer came.",
};
const ANY_CALL: &[&str] = &["unknown", "invalid", "denied", "busy", "timeout", "failed"];

type Schema = fn(&mut SchemaGenerator) -> schemars::Schema;
const DATA: &[(Refused, Schema)] = &[];

impl Refused {
    fn told(self) -> Told {
        match self {
            Self::Cancelled => Told {
                word: "timeout",
                number: self.number(),
                when: "The call took longer than its limit.",
            },
            _ => Told {
                word: self.word(),
                number: self.number(),
                when: self.when(),
            },
        }
    }
}

pub fn every_error() -> Vec<Told> {
    let mut all: Vec<Told> = Refused::ALL.iter().map(|one| one.told()).collect();
    all.push(STOPPED);
    all
}

fn permission(name: &str) -> Result<&'static Rule, String> {
    let id = match Method::named(name) {
        Some(method) => method.permission(),
        None => WINDOW_METHODS
            .iter()
            .find(|(one, _)| *one == name)
            .map(|(_, permission)| *permission)
            .ok_or_else(|| format!("{name} is not a method of Tisty"))?,
    };
    rule_of(id).ok_or_else(|| format!("{name} asks for {id}, which is not a permission"))
}

fn reach(rule: &Rule) -> Option<&'static str> {
    match rule.narrowing {
        Narrowing::Nothing => None,
        Narrowing::OptionalList => Some("list"),
        Narrowing::OptionalFolder => Some("folder"),
        Narrowing::RequiredHosts => Some("hosts"),
        Narrowing::RequiredEvent => Some("event"),
    }
}

fn asked_for(rule: &Rule) -> Value {
    let mut said = json!({ "id": rule.id, "risk": rule.class.name() });
    if let Some(reach) = reach(rule) {
        said["reach"] = json!(reach);
    }
    said
}

fn limits(text: &Text) -> Map<String, Value> {
    let mut all = Map::from_iter([("timeoutMs".to_owned(), json!(LONGEST_WAIT_MS))]);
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

fn without_null(schema: &mut Map<String, Value>) {
    schema.remove("default");
    if let Some(Value::Array(kinds)) = schema.get_mut("type") {
        kinds.retain(|one| one != "null");
        if let [only] = kinds.as_slice() {
            let only = only.clone();
            schema.insert("type".to_owned(), only);
        }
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

fn argument_schema(schema: &mut Value) {
    for shape in shapes(schema) {
        let required: BTreeSet<String> = shape
            .get("required")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(|one| one.as_str().map(str::to_owned))
            .collect();
        let Some(fields) = shape.get_mut("properties").and_then(Value::as_object_mut) else {
            continue;
        };
        for (name, field) in fields {
            if let (false, Some(field)) = (required.contains(name), field.as_object_mut()) {
                without_null(field);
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

fn refusal(every: &[Told]) -> Value {
    let words = every
        .iter()
        .map(|one| json!({ "const": one.word, "description": one.when }))
        .collect::<Vec<_>>();
    json!({
        "description": "Why a call was refused. None of them counts against the plugin.",
        "oneOf": words,
    })
}

struct Made {
    asked: SchemaGenerator,
    given: SchemaGenerator,
    args: Map<String, Value>,
    methods: Vec<Value>,
    data: Map<String, Value>,
}

impl Made {
    fn new() -> Self {
        let settings = || SchemaSettings::draft07().with(|it| it.definitions_path = SCHEMAS.into());
        Self {
            asked: settings().for_deserialize().into_generator(),
            given: settings().for_serialize().into_generator(),
            args: Map::new(),
            methods: Vec::new(),
            data: Map::new(),
        }
    }

    fn data(&mut self, why: Refused, schema: Schema) {
        let said = schema(&mut self.given).to_value();
        self.data.insert(why.told().word.to_owned(), said);
    }

    fn method<C: Described>(&mut self) -> Result<(), String>
    where
        C::Value: JsonSchema,
    {
        let (name, text) = (C::NAME, C::TEXT);
        let rule = permission(name)?;
        told(name, text.summary)?;
        let type_name = C::schema_name();
        self.asked.subschema_for::<C>();
        let mut schema = self
            .asked
            .definitions_mut()
            .remove(type_name.as_ref())
            .ok_or_else(|| format!("{name} has no arguments of its own"))?;
        argument_schema(&mut schema);
        let params = params(name, &mut schema)?;
        let args = format!("{type_name}Args");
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

        self.methods.push(json!({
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
            }],
            "x-tisty-args": { "$ref": format!("#{SCHEMAS}/{args}") },
            "x-tisty-permissions": { "needs": "all", "of": [asked_for(rule)] },
            "x-tisty-limits": limits(&text),
            "x-tisty-since": text.since,
            "x-tisty-errors": whens,
        }));
        Ok(())
    }

    fn whole(mut self) -> Result<Value, String> {
        let mut schemas = self.given.take_definitions(true);
        for (name, schema) in &schemas {
            let said = schema.get("description").and_then(Value::as_str);
            told(name, said.unwrap_or_default())?;
            fields_told(name, schema)?;
        }
        for (name, schema) in self
            .asked
            .take_definitions(true)
            .into_iter()
            .chain(self.args)
        {
            if schemas.get(&name).is_some_and(|other| *other != schema) {
                return Err(format!("{name} is two different types"));
            }
            schemas.insert(name, schema);
        }
        let every = every_error();
        let mut errors = Map::new();
        for one in &every {
            told(one.word, one.when)?;
            let said = json!({ "code": one.number, "message": one.word });
            errors.insert(one.word.to_owned(), said);
        }
        let any_call = ANY_CALL
            .iter()
            .map(|word| {
                let one = every.iter().find(|one| one.word == *word);
                one.map(|one| ((*word).to_owned(), json!(one.when)))
                    .ok_or_else(|| format!("{word} has no number"))
            })
            .collect::<Result<Map<_, _>, _>>()?;
        schemas.insert(REFUSAL.to_owned(), refusal(&every));
        let (major, minor) = SERVED[SERVED.len() - 1];
        Ok(json!({
            "openrpc": OPENRPC,
            "info": {
                "title": "Tisty plugin API",
                "description": WHERE_IT_LIVES,
                "version": format!("{major}.{minor}.0"),
                "license": { "name": "AGPL-3.0-only" },
            },
            "methods": self.methods,
            "components": { "schemas": schemas, "errors": errors },
            "x-tisty-errors": any_call,
            "x-tisty-error-data": self.data,
        }))
    }
}

pub fn openrpc() -> Result<Value, String> {
    let mut made = Made::new();
    for (why, schema) in DATA {
        made.data(*why, *schema);
    }
    made.method::<DocsRead>()?;
    made.method::<TasksCreate>()?;
    made.method::<UiOpen>()?;
    made.whole()
}

#[cfg(test)]
#[path = "contract_test.rs"]
mod tests;
