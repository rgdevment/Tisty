//! What an agent may write in a document of a type an installed plugin declares. A plugin's words
//! never reach the refusal: only its name and the type's, which the manifest keeps plain and short.

use serde_json::{Value, json};
use tisty_core::Paths;
use tisty_core::api::documents::docs;
use tisty_core::api::documents::policy::{self, marked};
use tisty_core::model::Kept;
use tisty_markdown::front::kinds;
use tisty_plugin::documents::{DocumentType, FIELD, Maker, Mode, Rewrite};

use crate::mcp::asked::text;
use crate::mcp::jsonrpc::with_said;
use crate::mcp::plugin_guides::{Speaking, speaking};
use crate::mcp::{Refused, doc_named, hitch};

struct Declared {
    plugin: String,
    is: DocumentType,
    guide: Option<String>,
}

impl Declared {
    fn with_its_guide(&self, why: String) -> String {
        match &self.guide {
            Some(guide) => format!("{why} {guide}"),
            None => why,
        }
    }

    fn named(&self) -> String {
        format!(
            "the type `{}` of the plugin «{}»",
            self.is.kind, self.plugin
        )
    }
}

// A plugin off, removed, stopped or changed on disk declares nothing, and its documents are plain ones.
fn declared(paths: &Paths, kind: &str) -> Option<Declared> {
    if !cfg!(tisty_flag = "plugins") {
        return None;
    }
    let (id, _) = kind.split_once('/')?;
    let Speaking { manifest, guide } = speaking(paths, id)?;
    let is = manifest
        .documents
        .into_iter()
        .find(|one| one.kind == kind)?;
    Some(Declared {
        plugin: manifest.name,
        is,
        guide,
    })
}

fn guide_of(paths: &Paths, file: &str) -> Option<(String, String)> {
    if !cfg!(tisty_flag = "plugins") {
        return None;
    }
    let kinds = kinds(&docs::read(&paths.docs(), file).ok()?);
    if kinds.is_empty() {
        return None;
    }
    let state = tisty_core::cache::summarised(&paths.store(), paths.cache()).ok()?;
    let kept = state.docs.values().find(|one| one.file == file)?;
    if policy::class_held(&paths.docs(), &state, kept) != policy::DOC {
        return None;
    }
    let mut ids: Vec<&str> = kinds
        .iter()
        .filter_map(|kind| Some(kind.split_once('/')?.0))
        .collect();
    ids.dedup();
    ids.into_iter().find_map(|id| {
        let Speaking { manifest, guide } = speaking(paths, id)?;
        manifest
            .documents
            .iter()
            .any(|one| kinds.contains(&one.kind))
            .then_some((id.to_owned(), guide?))
    })
}

pub(in crate::mcp) fn read_with_its_guide(paths: &Paths, mut said: Value) -> Value {
    let shown = &said["structuredContent"];
    if !shown["versions"].is_null() {
        return said;
    }
    if let Some((id, guide)) = shown["doc"].as_str().and_then(|file| guide_of(paths, file)) {
        let guide = json!({ "kind": "plugins", "topic": id, "said": guide });
        with_said(&mut said, "plugin_guide", guide);
    }
    said
}

// Only a document that carries a plugin's mark has that plugin looked up, so any other costs nothing.
fn declared_in(paths: &Paths, body: &str) -> Vec<Declared> {
    kinds(body)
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

/// Whether its type refuses this write anyway, so nobody is asked about a call that would not go through.
pub(super) fn refuses(paths: &Paths, kept: &Kept, name: &str, args: &Value) -> bool {
    let Some(how) = writing(name, args) else {
        return false;
    };
    docs::read(&paths.docs(), &kept.file).is_ok_and(|body| {
        declared_in(paths, &body)
            .iter()
            .any(|one| refusal(one, how, "").is_some())
    })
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
        .find_map(|one| Some(one.with_its_guide(refusal(one, how, &named)?)))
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
        let Some(declared) = declared(paths, kind) else {
            continue;
        };
        let maker = match declared.is.made_by {
            Maker::Agents => continue,
            Maker::Person => "the person".to_owned(),
            Maker::Plugin => format!("the plugin «{}»", declared.plugin),
        };
        return Err(Refused::Tool(declared.with_its_guide(format!(
            "`{FIELD}: {kind}` marks a document of {}, and only {maker} puts that line or takes \
             it away. Leave it as it was. Nothing was written.",
            declared.named()
        ))));
    }
    Ok(())
}
