//! What an agent may write in a document of a type an installed plugin declares. A plugin's words
//! never reach the refusal: only its id and the type's, which the manifest keeps plain and short.

use serde_json::{Value, json};
use tisty_core::Paths;
use tisty_core::State;
use tisty_core::api::documents::docs;
use tisty_core::api::documents::policy::{self, marked};
use tisty_core::model::Kept;
use tisty_markdown::front::kinds;
use tisty_plugin::documents::{DocumentType, FIELD, Maker, Mode, Rewrite};

use crate::mcp::asked::text;
use crate::mcp::plugin_guides::{Speaking, asked_at, pointed, speaking};
use crate::mcp::{Refused, doc_named, hitch};

struct Declared {
    plugin: String,
    is: DocumentType,
    guided: bool,
}

enum Ruled {
    Declared(Declared),
    Shut(String),
}

impl Declared {
    fn with_its_guide(&self, why: String) -> String {
        match self.guided {
            true => format!("{why} Its guide: {}.", asked_at(&self.plugin)),
            false => why,
        }
    }

    fn named(&self) -> String {
        format!(
            "the type `{}` of the plugin `{}`",
            self.is.kind, self.plugin
        )
    }
}

fn shut(named: &str, id: &str) -> String {
    format!(
        "{named} is of a type of the plugin `{id}`, and {UNVOUCHED}, so agents write nothing in it \
         and leave its `{FIELD}:` line as it is. {SETTLED_BY_THE_PERSON}"
    )
}

fn mark_shut(kind: &str, id: &str) -> String {
    format!(
        "`{FIELD}: {kind}` marks a document of the plugin `{id}`, and {UNVOUCHED}, so agents \
         neither put that line nor take it away. {SETTLED_BY_THE_PERSON}"
    )
}

const UNVOUCHED: &str = "Tisty cannot vouch for the copy of that plugin on this computer";
const SETTLED_BY_THE_PERSON: &str = "Tell the person: they reinstall that plugin or remove it, in \
                                     Settings › Plugins. Nothing was written.";

fn ruled(paths: &Paths, kind: &str) -> Option<Ruled> {
    if !cfg!(tisty_flag = "plugins") {
        return None;
    }
    let (id, _) = kind.split_once('/')?;
    let (manifest, guided) = match speaking(paths, id) {
        Speaking::Absent => return None,
        Speaking::Shut => return Some(Ruled::Shut(id.to_owned())),
        Speaking::Backed { manifest, guided } => (*manifest, guided),
    };
    let is = manifest
        .documents
        .into_iter()
        .find(|one| one.kind == kind)?;
    Some(Ruled::Declared(Declared {
        plugin: manifest.id,
        is,
        guided,
    }))
}

pub(in crate::mcp) fn guide_of(
    paths: &Paths,
    state: &State,
    kept: &Kept,
    body: &str,
) -> Option<Value> {
    if !cfg!(tisty_flag = "plugins") {
        return None;
    }
    let kinds = kinds(body);
    if kinds.is_empty() || policy::class_held(&paths.docs(), state, kept) != policy::DOC {
        return None;
    }
    kinds.iter().find_map(|kind| match ruled(paths, kind)? {
        Ruled::Declared(Declared {
            plugin,
            guided: true,
            ..
        }) => Some(json!({ "kind": "plugins", "topic": plugin, "said": pointed(&plugin) })),
        _ => None,
    })
}

// Only a document that carries a plugin's mark has that plugin looked up, so any other costs nothing.
fn ruled_in(paths: &Paths, body: &str) -> Vec<Ruled> {
    kinds(body)
        .iter()
        .filter_map(|kind| ruled(paths, kind))
        .collect()
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Writing {
    Adds,
    Attaches,
    Rewrites,
}

fn writing(name: &str, args: &Value) -> Option<Writing> {
    match name {
        "doc_edit" if text(args, "mode").as_deref() == Some("append") => Some(Writing::Adds),
        "doc_edit" | "doc_edit_table" => Some(Writing::Rewrites),
        "file_transfer" if text(args, "action").as_deref() == Some("attach") => {
            Some(Writing::Attaches)
        }
        _ => None,
    }
}

fn refused(ruled: &Ruled, how: Writing, named: &str) -> Option<String> {
    match ruled {
        Ruled::Shut(id) => Some(shut(named, id)),
        Ruled::Declared(declared) => Some(declared.with_its_guide(refusal(declared, how, named)?)),
    }
}

fn refusal(declared: &Declared, how: Writing, named: &str) -> Option<String> {
    let write = declared.is.write;
    let of = declared.named();
    if write.mode == Mode::None {
        return Some(format!(
            "{named} is of {of}, and agents write nothing in it. Nothing was written."
        ));
    }
    match how {
        Writing::Rewrites if write.rewrite == Rewrite::No => Some(format!(
            "{named} is of {of}: agents only add to it and change nothing it already says. Add \
             with `doc_edit` (`mode: \"append\"`). Nothing was written."
        )),
        Writing::Attaches if !write.attach => Some(format!(
            "{named} is of {of}, which takes no files from agents. Nothing was written."
        )),
        _ => None,
    }
}

/// Whether its type refuses this write anyway, so nobody is asked about a call that would not go through.
pub(super) fn refuses(paths: &Paths, kept: &Kept, name: &str, args: &Value) -> bool {
    let Some(how) = writing(name, args) else {
        return false;
    };
    docs::read(&paths.docs(), &kept.file).is_ok_and(|body| {
        ruled_in(paths, &body)
            .iter()
            .any(|one| refused(one, how, "").is_some())
    })
}

pub(in crate::mcp) fn shut_by(paths: &Paths, file: &str) -> Option<String> {
    if !cfg!(tisty_flag = "plugins") {
        return None;
    }
    let body = docs::read(&paths.docs(), file).ok()?;
    ruled_in(paths, &body)
        .into_iter()
        .find_map(|one| match one {
            Ruled::Shut(id) => Some(id),
            Ruled::Declared(_) => None,
        })
}

pub(in crate::mcp) fn not_shut(paths: &Paths, state: &State, file: &str) -> Result<(), Refused> {
    match shut_by(paths, file) {
        Some(id) => Err(Refused::Tool(shut(&doc_named(state, file), &id))),
        None => Ok(()),
    }
}

/// Keeps a document to what its type lets agents write. Tisty's own types are ruled before, and win.
pub(super) fn kept_to_its_type(
    paths: &Paths,
    name: &str,
    args: &Value,
) -> Result<Option<Value>, Refused> {
    if !cfg!(tisty_flag = "plugins") {
        return Ok(None);
    }
    let (Some(how), Some(which)) = (writing(name, args), text(args, "doc")) else {
        return Ok(None);
    };
    let state = tisty_core::cache::summarised(&paths.store(), paths.cache()).map_err(hitch)?;
    let Some(kept) = crate::mcp::mistaken::named_document(&state, &which) else {
        return Ok(None);
    };
    let class = policy::class_held(&paths.docs(), &state, kept);
    // One out of an agent's sight is not found by the tool, so nothing here may tell it exists.
    if class != policy::DOC || !super::asking::seen_here(paths, &state, kept, class) {
        return Ok(None);
    }
    let Ok(body) = docs::read(&paths.docs(), &kept.file) else {
        return Ok(None);
    };
    let named = doc_named(&state, &kept.file);
    match ruled_in(paths, &body)
        .iter()
        .find_map(|one| refused(one, how, &named))
    {
        Some(why) => Err(Refused::Tool(why)),
        None => Ok(None),
    }
}

// Told by the log alone, so it holds with the plugin that declares the type gone.
fn choice_kept(paths: &Paths, was: &[String], is: &[String]) -> Result<(), Refused> {
    let state = tisty_core::cache::summarised(&paths.store(), paths.cache()).map_err(hitch)?;
    let taken = was
        .iter()
        .find(|mark| !is.contains(mark) && marked::chosen(&state).any(|one| one == mark.as_str()));
    let opened = marked::of_marks(&state, is).looser_than(marked::of_marks(&state, was));
    let kind = match (taken, opened) {
        (Some(mark), _) => mark,
        (None, true) => match is.iter().find(|mark| !was.contains(mark)) {
            Some(mark) => mark,
            None => return Ok(()),
        },
        (None, false) => return Ok(()),
    };
    Err(Refused::Tool(format!(
        "`{FIELD}: {kind}` marks a type of document the person decided about, and only they may \
         put that line here or take it away. Leave it as it was. Nothing was written."
    )))
}

/// Refuses a body that puts or takes away the mark of a type agents do not make, or one the person's choice rests on.
pub(in crate::mcp) fn marker_kept(paths: &Paths, before: &str, after: &str) -> Result<(), Refused> {
    let (was, is) = (kinds(before), kinds(after));
    if was == is {
        return Ok(());
    }
    choice_kept(paths, &was, &is)?;
    let changed = was
        .iter()
        .filter(|one| !is.contains(one))
        .chain(is.iter().filter(|one| !was.contains(one)));
    for kind in changed {
        let declared = match ruled(paths, kind) {
            None => continue,
            Some(Ruled::Shut(id)) => return Err(Refused::Tool(mark_shut(kind, &id))),
            Some(Ruled::Declared(declared)) => declared,
        };
        let maker = match declared.is.made_by {
            Maker::Agents => continue,
            Maker::Person => "the person".to_owned(),
            Maker::Plugin => format!("the plugin `{}`", declared.plugin),
        };
        return Err(Refused::Tool(declared.with_its_guide(format!(
            "`{FIELD}: {kind}` marks a document of {}, and only {maker} puts that line or takes \
             it away. Leave it as it was. Nothing was written.",
            declared.named()
        ))));
    }
    Ok(())
}
