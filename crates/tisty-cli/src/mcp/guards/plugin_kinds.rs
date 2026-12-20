//! What an agent may write in a document of a type an installed plugin declares. A plugin's words
//! never reach the refusal: only its name and the type's, which the manifest keeps plain and short.

use serde_json::Value;
use tisty_core::Paths;
use tisty_core::api::documents::{docs, policy};
use tisty_plugin::api::SERVED;
use tisty_plugin::approved;
use tisty_plugin::documents::{DocumentType, FIELD, Maker, Mode, Rewrite};
use tisty_plugin::health::{HEALTH, Marks};

use crate::mcp::asked::text;
use crate::mcp::{Refused, doc_named, hitch};

struct Declared {
    plugin: String,
    is: DocumentType,
}

impl Declared {
    fn named(&self) -> String {
        format!(
            "the type `{}` of the plugin «{}»",
            self.is.kind, self.plugin
        )
    }
}

// Only a document that carries a plugin's mark has that plugin looked up, so any other costs nothing.
fn marks(body: &str) -> Vec<String> {
    if !cfg!(tisty_flag = "plugins") {
        return Vec::new();
    }
    let mut kinds: Vec<String> = tisty_markdown::front::fields(body)
        .into_iter()
        .filter(|one| one.key.eq_ignore_ascii_case(FIELD))
        .filter_map(|one| one.values.into_iter().next())
        .map(|kind| kind.to_ascii_lowercase())
        .collect();
    kinds.sort();
    kinds.dedup();
    kinds
}

// A plugin off, removed, stopped or changed on disk declares nothing, and its documents are plain ones.
fn declared(paths: &Paths, kind: &str) -> Option<Declared> {
    let (id, _) = kind.split_once('/')?;
    let cache = paths.cache();
    let record = approved::record(cache, id)?;
    let stopped = std::fs::read(cache.join(HEALTH))
        .is_ok_and(|bytes| Marks::read(&bytes).stopped(id).is_some());
    if stopped || !record.is_let_in(SERVED, crate::mcp::plugin_guides::community_on(paths)) {
        return None;
    }
    let (manifest, _) = approved::package(cache, &record)?;
    let is = manifest
        .documents
        .into_iter()
        .find(|one| one.kind == kind)?;
    Some(Declared {
        plugin: record.name,
        is,
    })
}

fn declared_in(paths: &Paths, body: &str) -> Vec<Declared> {
    marks(body)
        .iter()
        .filter_map(|kind| declared(paths, kind))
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
    match declared_in(paths, &body)
        .iter()
        .find_map(|one| refusal(one, how, &named))
    {
        Some(why) => Err(Refused::Tool(why)),
        None => Ok(None),
    }
}

/// Refuses a body that puts or takes away the mark of a type agents do not make.
pub(in crate::mcp) fn marker_kept(paths: &Paths, before: &str, after: &str) -> Result<(), Refused> {
    let (was, is) = (marks(before), marks(after));
    let changed = was
        .iter()
        .filter(|one| !is.contains(one))
        .chain(is.iter().filter(|one| !was.contains(one)));
    for kind in changed {
        let Some(declared) = declared(paths, kind) else {
            continue;
        };
        let maker = match declared.is.made_by {
            Maker::Agents => continue,
            Maker::Person => "the person".to_owned(),
            Maker::Plugin => format!("the plugin «{}»", declared.plugin),
        };
        return Err(Refused::Tool(format!(
            "`{FIELD}: {kind}` marks a document of {}, and only {maker} puts that line or takes \
             it away. Leave it as it was. Nothing was written.",
            declared.named()
        )));
    }
    Ok(())
}
