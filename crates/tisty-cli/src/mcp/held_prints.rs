use std::collections::BTreeMap;
use std::sync::Mutex;

use serde_json::{Value, json};
use tisty_core::Paths;

use super::asked::text;

// One server can carry several conversations, so a print is lent only while the read is fresh.
static HELD: Mutex<BTreeMap<String, Held>> = Mutex::new(BTreeMap::new());

static OUTLINE_BEFORE: Mutex<Option<(String, Vec<String>)>> = Mutex::new(None);

const FRESH_FOR_SECONDS: i64 = 15 * 60;

const SLICED: [&str; 6] = ["section", "from", "to", "chars", "cursor", "version"];

#[derive(Clone)]
struct Held {
    print: String,
    at: jiff::Timestamp,
    moved: bool,
}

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
    if jiff::Timestamp::now().as_second() - held.at.as_second() > FRESH_FOR_SECONDS {
        return args;
    }
    if now_of(paths, &doc).as_deref() == Some(held.print.as_str()) {
        args["print"] = json!(held.print);
        super::read_as::note(
            "no `print` as the one of your last whole read or write, untouched since".into(),
        );
    }
    args
}

pub(super) fn before(paths: &Paths, name: &str, args: &Value) {
    let outline = match (name, text(args, "doc")) {
        ("doc_edit", Some(doc)) => outline_of(paths, &doc).map(|titles| (doc, titles)),
        _ => None,
    };
    if let Ok(mut held) = OUTLINE_BEFORE.lock() {
        *held = outline;
    }
}

pub(super) fn seen(paths: &Paths, name: &str, args: &Value, answer: &Value) {
    let shown = &answer["structuredContent"];
    if name == "workspace_read"
        && (text(args, "view").as_deref() == Some("card") || shown.get("outline").is_some())
        && let Some(doc) = text(args, "doc")
    {
        outline_read(&doc);
    }
    let Some(print) = shown["print"].as_str().filter(|one| one.len() == 64) else {
        return;
    };
    let doc = match name {
        "doc_create" => shown["doc"].as_str().map(str::to_string),
        "doc_edit" | "doc_edit_table" => text(args, "doc"),
        "workspace_read" if read_whole(args, shown) => text(args, "doc"),
        _ => None,
    };
    let Some(doc) = doc else {
        return;
    };
    let written = matches!(name, "doc_edit" | "doc_edit_table");
    let moved = written && (outline_moved(paths, &doc) || moved_before(&doc));
    if let Ok(mut all) = HELD.lock() {
        let at = jiff::Timestamp::now();
        let print = print.to_string();
        all.insert(doc, Held { print, at, moved });
    }
}

pub(super) fn outline_read(doc: &str) {
    if let Ok(mut all) = HELD.lock()
        && let Some(held) = all.get_mut(doc)
    {
        held.moved = false;
    }
}

fn moved_before(doc: &str) -> bool {
    HELD.lock()
        .ok()
        .is_some_and(|all| all.get(doc).is_some_and(|held| held.moved))
}

pub(super) fn moved_under(doc: &str, print: &str) -> bool {
    HELD.lock().ok().is_some_and(|all| {
        all.get(doc)
            .is_some_and(|held| held.moved && super::papers::same_print(print, &held.print))
    })
}

// A heading renamed in place keeps every number where it was; one added, gone or moved does not.
fn outline_moved(paths: &Paths, doc: &str) -> bool {
    let Some((was_of, was)) = OUTLINE_BEFORE.lock().ok().and_then(|mut held| held.take()) else {
        return false;
    };
    let Some(now) = outline_of(paths, doc).filter(|_| was_of == doc) else {
        return false;
    };
    let differ = was.iter().zip(&now).filter(|(a, b)| a != b).count();
    was.len() != now.len() || differ > 1
}

fn outline_of(paths: &Paths, doc: &str) -> Option<Vec<String>> {
    let body = tisty_core::docs::read(&paths.docs(), doc)
        .ok()
        .or_else(|| body_of(paths, doc))?;
    let titles = tisty_core::docs::headings(&body).into_iter();
    Some(
        titles
            .map(|(_, level, title)| format!("{level} {title}"))
            .collect(),
    )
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
    body_of(paths, doc).map(|body| tisty_core::attach::printed(body.as_bytes()))
}

fn body_of(paths: &Paths, doc: &str) -> Option<String> {
    let (state, _) = super::opened(paths).ok()?;
    let kept = super::mistaken::named_document(&state, doc)?;
    tisty_core::docs::read(&paths.docs(), &kept.file).ok()
}
