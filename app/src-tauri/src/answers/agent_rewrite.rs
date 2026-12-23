use tisty_core::api::documents::{docs, history};
use tisty_core::event::Said;

use super::agents_homes::cannot;
use crate::{Answer, Refusal, Session};

// The document's former words stay in its history, which is Tisty's side of the backup.
pub(crate) fn rewritten(session: &mut Session, file: &str, body: &str) -> Answer<()> {
    rewritten_by(session, file, body, None)
}

/// Whether these very words stand approved; a document the store does not know has nothing to approve.
pub(crate) fn approved(session: &Session, file: &str, body: &str) -> bool {
    let print = Said::of(body).print;
    let mut all = session.state.docs.values();
    all.find(|one| one.file == file)
        .is_none_or(|one| print.is_none() || one.agreed == print)
}

/// Written as `via`, so the document's history keeps what it said before whoever wrote it last.
pub(crate) fn rewritten_by(
    session: &mut Session,
    file: &str,
    body: &str,
    via: Option<String>,
) -> Answer<()> {
    laid(session, file, body, via.clone())?;
    session.retell_written(file, body, via);
    match approved(session, file, body) {
        true => Ok(()),
        false => Err(Refusal::about("cannotWrite", file.to_string())),
    }
}

/// A document's words put back as they were before a change that failed, approved only if they were.
pub(crate) fn put_back(
    session: &mut Session,
    file: &str,
    body: &str,
    was_approved: bool,
) -> Answer<()> {
    if was_approved {
        return rewritten(session, file, body);
    }
    laid(session, file, body, None)?;
    session.retell(file, body, None);
    Ok(())
}

fn laid(session: &Session, file: &str, body: &str, via: Option<String>) -> Answer<()> {
    let folder = session.paths.docs();
    let at = docs::resolve(&folder, file).map_err(cannot)?;
    let print = docs::print_of(&at)
        .map_err(|e| Refusal::about("cannotWrite", e.to_string()))?
        .unwrap_or_default();
    let writer = history::Writer::now(session.paths.data(), via);
    match docs::rewrite(&folder, &writer, file, body, &print).map_err(cannot)? {
        docs::Rewrite::Made { .. } => Ok(()),
        docs::Rewrite::Moved => Err(Refusal::about("documentMoved", file.to_string())),
    }
}
