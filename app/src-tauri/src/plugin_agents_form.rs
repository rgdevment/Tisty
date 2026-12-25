use std::sync::Mutex;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use tisty_plugin::bridge::Method;
use tisty_plugin::calls::Fault;
use tisty_plugin::record::Installed;

use super::tickets::Tickets;
use super::{hooks, write};
use crate::answers::user_hooks::{self, NewHook};
use crate::answers::{agent_skills, hooks_found};
use crate::plugin_bridge::proposed::plain_to_see;
use crate::plugin_bridge::{Refused, admitted, doc_reached, json as said};
use crate::{Answer, Refusal, Session, held, wiring};

/// What a plugin asked to make without telling all of it. `told` is what it did tell, the rest only stands in for what is missing.
pub enum Blank {
    Skill {
        told: Value,
        name: String,
        about: String,
        to: String,
        everyone: bool,
    },
    Hook {
        told: Value,
        filled: NewHook,
    },
}

/// What the person saved in the form.
#[derive(Debug, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum Saved {
    Skill {
        name: String,
        about: String,
        level: String,
        here: bool,
    },
    Hook {
        asked: NewHook,
    },
    Found {
        key: String,
    },
}

/// The document made, for the window; the plugin hears of it only when it may read it.
#[derive(Debug, Serialize)]
pub struct Made {
    pub id: String,
    pub title: String,
    pub told: bool,
}

#[derive(Debug, Serialize)]
#[serde(tag = "kind", rename = "form")]
struct Form<'a> {
    ticket: String,
    makes: &'static str,
    told: &'a Value,
}

static WAITING: Tickets<Method> = Tickets::new();

pub fn asked(session: &Session, record: &Installed, blank: Blank) -> Result<Value, Fault> {
    if crate::answers::agents_sync::root_of(&session.state).is_none() {
        return Err(Refused::Missing.into());
    }
    let (makes, method, told) = match &blank {
        Blank::Skill {
            told,
            name,
            about,
            to,
            everyone,
        } => {
            // The field shows nothing of what hides or reorders itself, so no plugin fills it in with that.
            if plain_to_see(about.as_bytes()) != about.as_bytes() {
                return Err(Refused::Unfit.into());
            }
            write::seeded(session, name, about, to, *everyone)?;
            ("skill", Method::AgentsCreateSkill, told)
        }
        Blank::Hook { told, filled } => {
            hooks::worded(session, filled)?;
            ("hook", Method::AgentsCreateHook, told)
        }
    };
    Ok(said(&Form {
        ticket: WAITING.put(&record.id, method),
        makes,
        told,
    })?)
}

/// Saving the form is the yes. A form that could not be saved stays open, with its ticket.
pub fn made(
    session: &Mutex<Session>,
    record: &Installed,
    ticket: &str,
    saved: &Saved,
) -> Answer<Made> {
    let gone = || Refusal::of("gone");
    let method = WAITING.of(&record.id, ticket).map_err(|_| gone())?;
    let fits = match saved {
        Saved::Skill { .. } => Method::AgentsCreateSkill,
        Saved::Hook { .. } | Saved::Found { .. } => Method::AgentsCreateHook,
    };
    if fits != method || admitted(record, method).is_err() {
        disown(&record.id);
        return Err(gone());
    }
    let mut session = held(session);
    session.reload()?;
    let doc = match saved {
        Saved::Skill {
            name,
            about,
            level,
            here,
        } => agent_skills::skill_started(&mut session, name, about, level, *here)?,
        Saved::Hook { asked } => user_hooks::made(&mut session, asked)?,
        Saved::Found { key } => {
            let place = wiring::hooks_place(None).map_err(crate::answers::wired::stuck)?;
            hooks_found::brought(&mut session, &place, key)?
        }
    };
    disown(&record.id);
    let mut all = session.state.docs.values();
    let kept = all.find(|kept| kept.file == doc.id);
    let told = kept.is_some_and(|kept| doc_reached(&session.state, record, kept));
    Ok(Made {
        id: doc.id,
        title: doc.title,
        told,
    })
}

pub fn disown(plugin: &str) {
    WAITING.drop(plugin);
}

#[cfg(test)]
#[path = "plugin_agents_form_test.rs"]
mod tests;
