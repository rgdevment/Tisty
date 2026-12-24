use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::Refusal;
use crate::contributes::{bad, key_well_formed, keyed};
use crate::manifest::{hidden_or_reordering, host_well_formed};

// The person's choices for one plugin: the plugin reads them and never writes them.
pub const PERMISSION: &str = "settings.own";
pub const FOLDER: &str = "addon-settings";
pub(crate) const MOST: usize = 20;
pub(crate) const MOST_OPTIONS: usize = 12;
pub const LONGEST_TEXT: usize = 200;
pub const LONGEST_SECRET: usize = 4_000;
pub(crate) const LONGEST_TITLE: usize = 60;
pub(crate) const LONGEST_HINT: usize = 200;
pub(crate) const LARGEST_NUMBER: i64 = 1_000_000_000;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Choice {
    pub id: String,
    pub title: String,
}

// Closed: Tisty draws each with its own control. A folder or a list is one of Tisty's, and a secret is only whether there is one.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum Kind {
    Toggle {
        default: bool,
    },
    Choice {
        options: Vec<Choice>,
        default: String,
    },
    Text {
        default: String,
    },
    Number {
        min: i64,
        max: i64,
        step: i64,
        default: i64,
    },
    Folder,
    List,
    Secret {
        host: String,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Setting {
    pub id: String,
    pub title: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hint: Option<String>,
    #[serde(flatten)]
    pub kind: Kind,
}

#[derive(Deserialize)]
#[cfg_attr(feature = "contract", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub(crate) struct SaidSetting {
    id: String,
    kind: String,
    title: String,
    #[serde(default)]
    hint: Option<String>,
    #[serde(default)]
    default: Option<Value>,
    #[serde(default)]
    options: Option<Vec<SaidChoice>>,
    #[serde(default)]
    min: Option<i64>,
    #[serde(default)]
    max: Option<i64>,
    #[serde(default)]
    step: Option<i64>,
    #[serde(default)]
    host: Option<String>,
}

#[derive(Deserialize)]
#[cfg_attr(feature = "contract", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
struct SaidChoice {
    id: String,
    title: String,
}

pub(crate) fn words_fit(said: &str, longest: usize) -> bool {
    !said.trim().is_empty()
        && said.trim() == said
        && said.chars().count() <= longest
        && !said
            .chars()
            .any(|c| c.is_control() || hidden_or_reordering(c))
}

pub fn text_fits(said: &str) -> bool {
    said.chars().count() <= LONGEST_TEXT
        && !said
            .chars()
            .any(|c| c.is_control() || hidden_or_reordering(c))
}

/// What Tisty keeps for the person and sends in a header: one line, so it can never end that header and begin another.
pub fn secret_fits(said: &str) -> bool {
    !said.is_empty()
        && said.trim() == said
        && said.chars().count() <= LONGEST_SECRET
        && !said.chars().any(char::is_control)
}

fn only(extra: bool) -> Result<(), &'static str> {
    if extra {
        Err("it carries a field its kind does not take")
    } else {
        Ok(())
    }
}

fn toggle(said: &SaidSetting) -> Result<Kind, &'static str> {
    match &said.default {
        Some(Value::Bool(on)) => Ok(Kind::Toggle { default: *on }),
        None => Ok(Kind::Toggle { default: false }),
        Some(_) => Err("its default is not true or false"),
    }
}

fn choice(said: &SaidSetting) -> Result<Kind, &'static str> {
    let said_options = said.options.as_deref().unwrap_or_default();
    if said_options.is_empty() || said_options.len() > MOST_OPTIONS {
        return Err("it offers no option, or more than 12");
    }
    let mut seen = BTreeSet::new();
    let mut options = Vec::with_capacity(said_options.len());
    for one in said_options {
        if !key_well_formed(&one.id) || !seen.insert(one.id.as_str()) {
            return Err("an option's id is not well formed or is offered twice");
        }
        if !words_fit(&one.title, LONGEST_TITLE) {
            return Err("an option's title is empty, too long or carries control characters");
        }
        options.push(Choice {
            id: one.id.clone(),
            title: one.title.clone(),
        });
    }
    let default = match &said.default {
        Some(Value::String(one)) if seen.contains(one.as_str()) => one.clone(),
        None => options[0].id.clone(),
        Some(_) => return Err("its default is not one of its options"),
    };
    Ok(Kind::Choice { options, default })
}

fn text(said: &SaidSetting) -> Result<Kind, &'static str> {
    match &said.default {
        Some(Value::String(one)) if text_fits(one) => Ok(Kind::Text {
            default: one.clone(),
        }),
        None => Ok(Kind::Text {
            default: String::new(),
        }),
        Some(_) => Err("its default is not one line of at most 200 characters"),
    }
}

fn number(said: &SaidSetting) -> Result<Kind, &'static str> {
    let (Some(min), Some(max)) = (said.min, said.max) else {
        return Err("it does not say its least and its most");
    };
    let step = said.step.unwrap_or(1);
    let default = match &said.default {
        Some(Value::Number(one)) => one.as_i64().ok_or("its default is not a whole number")?,
        None => min,
        Some(_) => return Err("its default is not a whole number"),
    };
    let fine = min <= max
        && min >= -LARGEST_NUMBER
        && max <= LARGEST_NUMBER
        && step >= 1
        && (min..=max).contains(&default)
        && (default - min) % step == 0;
    if !fine {
        return Err("its least, most, step or default do not fit together");
    }
    Ok(Kind::Number {
        min,
        max,
        step,
        default,
    })
}

fn secret(said: &SaidSetting) -> Result<Kind, &'static str> {
    match &said.host {
        Some(host) if host_well_formed(host) => Ok(Kind::Secret { host: host.clone() }),
        Some(_) => Err("its host is not a well formed name"),
        None => Err("it does not say the host it is for"),
    }
}

fn kind_of(said: &SaidSetting) -> Result<Kind, &'static str> {
    if said.kind != "secret" {
        only(said.host.is_some())?;
    }
    let numbers = said.min.is_some() || said.max.is_some() || said.step.is_some();
    let options = said.options.is_some();
    match said.kind.as_str() {
        "toggle" => only(options || numbers).and_then(|()| toggle(said)),
        "choice" => only(numbers).and_then(|()| choice(said)),
        "text" => only(options || numbers).and_then(|()| text(said)),
        "number" => only(options).and_then(|()| number(said)),
        "folder" => only(options || numbers || said.default.is_some()).map(|()| Kind::Folder),
        "list" => only(options || numbers || said.default.is_some()).map(|()| Kind::List),
        "secret" => only(options || numbers || said.default.is_some()).and_then(|()| secret(said)),
        _ => Err("its kind is not one Tisty draws"),
    }
}

pub(crate) fn read(said: Vec<SaidSetting>) -> Result<Vec<Setting>, Refusal> {
    keyed(said, "settings", MOST, |one| {
        if !words_fit(&one.title, LONGEST_TITLE) {
            return Err(bad(
                "settings",
                &one.id,
                "its title is empty, too long or carries control characters",
            ));
        }
        if one
            .hint
            .as_deref()
            .is_some_and(|hint| !words_fit(hint, LONGEST_HINT))
        {
            return Err(bad(
                "settings",
                &one.id,
                "its hint is empty, too long or carries control characters",
            ));
        }
        let kind = kind_of(&one).map_err(|why| bad("settings", &one.id, why))?;
        Ok((
            one.id.clone(),
            Setting {
                id: one.id,
                title: one.title,
                hint: one.hint,
                kind,
            },
        ))
    })
}

/// What is here now for a setting to name: the folders, the lists the plugin reaches, and the secrets the person saved.
pub struct Here<'a> {
    pub folders: &'a dyn Fn(&str) -> bool,
    pub lists: &'a dyn Fn(&str) -> bool,
    pub saved: &'a dyn Fn(&str, &str) -> bool,
}

impl Setting {
    pub fn default_value(&self) -> Value {
        match &self.kind {
            Kind::Toggle { default } => Value::Bool(*default),
            Kind::Choice { default, .. } | Kind::Text { default } => Value::String(default.clone()),
            Kind::Number { default, .. } => Value::from(*default),
            Kind::Folder | Kind::List => Value::Null,
            Kind::Secret { .. } => Value::Bool(false),
        }
    }

    // A secret takes nothing here: what the person writes never goes into the file of the choices.
    pub fn takes(&self, value: &Value, here: &Here<'_>) -> bool {
        match (&self.kind, value) {
            (Kind::Toggle { .. }, Value::Bool(_)) | (Kind::Folder | Kind::List, Value::Null) => {
                true
            }
            (Kind::Choice { options, .. }, Value::String(one)) => {
                options.iter().any(|option| &option.id == one)
            }
            (Kind::Text { .. }, Value::String(one)) => text_fits(one),
            (Kind::Number { min, max, step, .. }, Value::Number(one)) => one
                .as_i64()
                .is_some_and(|n| (*min..=*max).contains(&n) && (n - min) % step == 0),
            (Kind::Folder, Value::String(one)) => (here.folders)(one),
            (Kind::List, Value::String(one)) => (here.lists)(one),
            _ => false,
        }
    }
}

// What no longer fits the schema, or names a folder or a list gone since, reads as its default.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Chosen(BTreeMap<String, Value>);

impl Chosen {
    pub fn read(bytes: &[u8]) -> Self {
        serde_json::from_slice::<BTreeMap<String, Value>>(bytes)
            .map(Self)
            .unwrap_or_default()
    }

    pub fn written(&self) -> Vec<u8> {
        serde_json::to_vec(&self.0).unwrap_or_default()
    }

    pub fn held(&self, settings: &[Setting], here: &Here<'_>) -> Map<String, Value> {
        settings
            .iter()
            .map(|one| {
                let value = match &one.kind {
                    Kind::Secret { host } => Value::Bool((here.saved)(&one.id, host)),
                    _ => self
                        .0
                        .get(&one.id)
                        .filter(|value| one.takes(value, here))
                        .cloned()
                        .unwrap_or_else(|| one.default_value()),
                };
                (one.id.clone(), value)
            })
            .collect()
    }

    pub fn set(&mut self, settings: &[Setting], id: &str, value: Value, here: &Here<'_>) -> bool {
        let Some(setting) = settings.iter().find(|one| one.id == id) else {
            return false;
        };
        if !setting.takes(&value, here) {
            return false;
        }
        self.0
            .retain(|key, _| settings.iter().any(|one| &one.id == key));
        self.0.insert(id.to_owned(), value);
        true
    }
}

#[cfg(test)]
#[path = "settings_test.rs"]
mod tests;
