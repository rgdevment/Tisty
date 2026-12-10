use std::collections::BTreeMap;
use std::sync::Mutex;

use serde_json::{Value, json};
use tisty_core::Paths;

use super::asked::text;

// What this connection read whole or wrote last of each document, and nobody wrote since, is what it means.
static HELD: Mutex<BTreeMap<String, String>> = Mutex::new(BTreeMap::new());

const SLICED: [&str; 6] = ["section", "from", "to", "chars", "cursor", "version"];

pub(super) fn filled(paths: &Paths, name: &str, mut args: Value) -> Value {
    if !needs_print(name, &args) || args.get("print").is_some() {
        return args;
    }
    let Some(doc) = text(&args, "doc") else {
        return args;
    };
    let Some(held) = HELD.lock().ok().and_then(|all| all.get(&doc).cloned()) else {
        return args;
    };
    if now_of(paths, &doc).as_deref() == Some(held.as_str()) {
        args["print"] = json!(held);
        super::read_as::note(
            "no `print` as the one of your last whole read or write, untouched since".into(),
        );
    }
    args
}

pub(super) fn seen(name: &str, args: &Value, answer: &Value) {
    let shown = &answer["structuredContent"];
    let Some(print) = shown["print"].as_str().filter(|one| one.len() == 64) else {
        return;
    };
    let doc = match name {
        "doc_create" => shown["doc"].as_str().map(str::to_string),
        "doc_edit" | "doc_edit_table" => text(args, "doc"),
        "workspace_read" if read_whole(args, shown) => text(args, "doc"),
        _ => None,
    };
    if let (Some(doc), Ok(mut all)) = (doc, HELD.lock()) {
        all.insert(doc, print.to_string());
    }
}

fn read_whole(args: &Value, shown: &Value) -> bool {
    let view = text(args, "view");
    matches!(view.as_deref(), None | Some("content") | Some("markdown"))
        && SLICED.iter().all(|key| args.get(*key).is_none())
        && shown.get("outline").is_none()
        && shown.get("next").is_none()
}

fn needs_print(name: &str, args: &Value) -> bool {
    match (name, text(args, "mode").as_deref()) {
        ("doc_edit", Some("rewrite" | "compact")) => true,
        ("doc_edit", Some("patch")) => args.get("section").is_some() || args.get("from").is_some(),
        _ => false,
    }
}

fn now_of(paths: &Paths, doc: &str) -> Option<String> {
    let (state, _) = super::opened(paths).ok()?;
    let kept = super::mistaken::named_document(&state, doc)?;
    let body = tisty_core::docs::read(&paths.docs(), &kept.file).ok()?;
    Some(tisty_core::attach::printed(body.as_bytes()))
}
