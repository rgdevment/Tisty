use crate::model::{DocId, FolderId, Kept};
use crate::state::State;

const DOC: &str = "tisty://doc";
const LINK: &str = "tisty:doc/";
const TASK: &str = "tisty://task";
const UNTITLED: &str = "Untitled document";
const NAME_AT_MOST: usize = 48;

pub fn of_doc(state: &State, kept: &Kept) -> String {
    of_placed(
        state,
        kept.folder,
        kept.page_of,
        kept.title.as_deref(),
        &kept.file,
    )
}

pub fn of_placed(
    state: &State,
    folder: Option<FolderId>,
    page_of: Option<DocId>,
    title: Option<&str>,
    file: &str,
) -> String {
    let book = page_of.and_then(|up| state.docs.get(&up));
    let shelf = book.map_or(folder, |one| one.folder);
    let folders = shelf.map(|at| state.trail(at)).unwrap_or_default();
    let titles = [book.and_then(|one| one.title.as_deref()), title]
        .into_iter()
        .flatten();
    let mut out = String::from(DOC);
    for name in folders.into_iter().chain(titles) {
        let said = worded(name);
        if !said.is_empty() {
            out.push('/');
            out.push_str(&said);
        }
    }
    out.push_str("?id=");
    out.push_str(file);
    out
}

pub fn of_file(file: &str) -> String {
    format!("{DOC}?id={file}")
}

pub fn of_task(id: &str) -> String {
    format!("{TASK}?id={id}")
}

pub fn linked(title: &str, address: &str) -> String {
    let title = match title.trim() {
        "" => UNTITLED,
        title => title,
    };
    let mut shown = String::new();
    for one in title.chars() {
        if matches!(one, '[' | ']' | '\\') {
            shown.push('\\');
        }
        shown.push(one);
    }
    format!("[{shown}]({address})")
}

// Any page can fire an address, so only its id is read: the names before it are words for a reader.
pub fn doc_asked(said: &str) -> Option<&str> {
    let said = said.trim();
    let head = said.get(..DOC.len())?;
    if !head.eq_ignore_ascii_case(DOC) {
        return None;
    }
    let (words, id) = said[DOC.len()..].split_once("?id=")?;
    let plain = words.is_empty() || (words.starts_with('/') && !words.contains(['?', '#']));
    (plain && crate::docs::well_formed(id)).then_some(id)
}

pub fn doc_linked(said: &str) -> Option<&str> {
    let said = said.trim();
    let head = said.get(..LINK.len())?;
    if !head.eq_ignore_ascii_case(LINK) {
        return None;
    }
    let id = said[LINK.len()..].split('#').next()?;
    crate::docs::well_formed(id).then_some(id)
}

fn worded(name: &str) -> String {
    let mut out = String::new();
    for one in crate::text::folded(name).chars() {
        if out.len() >= NAME_AT_MOST {
            break;
        }
        if one.is_ascii_alphanumeric() {
            out.push(one);
        } else if !out.is_empty() && !out.ends_with('-') {
            out.push('-');
        }
    }
    out.truncate(out.trim_end_matches('-').len());
    out
}

#[cfg(test)]
#[path = "address_test.rs"]
mod tests;
