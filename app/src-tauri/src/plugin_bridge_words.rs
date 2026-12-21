use std::cell::OnceCell;
use std::path::Path;
use std::sync::{Arc, Mutex};

use tisty_core::api::documents::docs::{self, BODY_AT_MOST};
use tisty_core::api::documents::history;
use tisty_core::api::links::brainstorm;
use tisty_core::api::mcp::agent::secret_in;
use tisty_core::api::syncing::agents::{self, Ledger};
use tisty_core::model::{DocId, Kept};
use tisty_core::{Paths, State};
use tisty_markdown::front;
use tisty_plugin::record::Installed;

use super::{Refused, doc_reached, doc_writable};
use crate::answers::agents_gate::gated_on;
use crate::answers::papers::{book_of, named_anew, writable};
use crate::answers::weaving::ended_as;
use crate::wiring::agents::{Homes, Placed, targets};
use crate::{Session, held, signing};

/// The bytes a document becomes in a file outside Tisty. Tisty works them out: a plugin names the document alone.
pub struct Words<'a> {
    session: &'a Mutex<Session>,
    record: &'a Installed,
    here: OnceCell<(Arc<State>, Paths)>,
    placed: OnceCell<Vec<Placed>>,
}

impl<'a> Words<'a> {
    pub fn of(session: &'a Mutex<Session>, record: &'a Installed) -> Self {
        Self {
            session,
            record,
            here: OnceCell::new(),
            placed: OnceCell::new(),
        }
    }

    pub fn record(&self) -> &Installed {
        self.record
    }

    // Taken only when a call needs a document, so no other keeps the state's snapshot alive.
    fn here(&self) -> &(Arc<State>, Paths) {
        self.here.get_or_init(|| {
            let now = held(self.session);
            (Arc::clone(&now.state), now.paths.clone())
        })
    }

    pub fn drawer(&self) -> Option<String> {
        held(self.session).config.plugins_mermaid.clone()
    }

    pub fn paths(&self) -> &Paths {
        &self.here().1
    }

    fn kept(&self, doc: &str) -> Result<&Kept, Refused> {
        let id: DocId = doc.parse().map_err(|_| Refused::Invalid)?;
        let state = &self.here().0;
        state
            .papers()
            .find(|kept| kept.id == id)
            .filter(|kept| doc_reached(state, self.record, kept))
            .ok_or(Refused::Denied)
    }

    pub fn title(&self, doc: &str) -> Option<String> {
        self.kept(doc).ok()?.title.clone()
    }

    pub fn wanted(&self, doc: &str, at: &Path) -> Result<Vec<u8>, Refused> {
        let kept = self.kept(doc)?;
        let body = docs::read(&self.paths().docs(), &kept.file).map_err(|_| Refused::Missing)?;
        let bytes = match agents::claimed(&body) {
            true => self.agents_own(&kept.file, at)?,
            false => docs::settled(&body).into_bytes(),
        };
        if bytes.len() as u64 > BODY_AT_MOST {
            return Err(Refused::TooBig);
        }
        if String::from_utf8_lossy(&bytes).trim().is_empty() {
            return Err(Refused::Unfit);
        }
        match secret_in(&bytes) {
            Some(_) => Err(Refused::Denied),
            None => Ok(bytes),
        }
    }

    /// The document as it reads now, and as it would with what its file says: the whole text, nothing joined. Whatever
    /// is wrong with the file is told in one word, so the plugin never learns what it holds.
    pub fn taken(&self, doc: &str, file: &[u8]) -> Result<(Vec<u8>, Vec<u8>), Refused> {
        let kept = self.kept(doc)?;
        if !doc_writable(&self.here().0, self.record, kept) {
            return Err(Refused::Denied);
        }
        let was = docs::read(&self.paths().docs(), &kept.file).map_err(|_| Refused::Missing)?;
        // A locked document and one of Agents change only by the person's own hand, until they say otherwise.
        if writable(&self.here().0, &kept.file).is_err() || agents::claimed(&was) {
            return Err(Refused::Unfit);
        }
        if file.len() as u64 > BODY_AT_MOST || secret_in(file).is_some() {
            return Err(Refused::Unfit);
        }
        let text = std::str::from_utf8(file).map_err(|_| Refused::Unfit)?;
        let text = text.strip_prefix('\u{feff}').unwrap_or(text);
        let will = ended_as(&was, docs::settled(&text.replace("\r\n", "\n")));
        if will.trim().is_empty() || agents::claimed(&will) || !class_kept(&was, &will, false) {
            return Err(Refused::Unfit);
        }
        Ok((was.into_bytes(), will.into_bytes()))
    }

    /// Writes it over the words the person saw, which are always kept as a version in the document's history.
    pub fn take(&self, doc: &str, was: &[u8], body: &[u8]) -> Result<(), Refused> {
        let file = &self.kept(doc)?.file;
        let body = std::str::from_utf8(body).map_err(|_| Refused::Unfit)?;
        let mut now = held(self.session);
        let read = docs::read(&now.paths.docs(), file).map_err(|_| Refused::Missing)?;
        if read.as_bytes() != was {
            return Err(Refused::Changed);
        }
        if !class_kept(&read, body, false) {
            return Err(Refused::Unfit);
        }
        if writable(&now.state, file).is_err() {
            return Err(Refused::Changed);
        }
        let root = now.paths.docs();
        let by = history::Writer::unanswered(now.paths.data());
        let made = docs::rewrite(&root, &by, file, body, &docs::print_of_text(&read))
            .map_err(|_| Refused::Failed)?;
        let docs::Rewrite::Made { whole, .. } = made else {
            return Err(Refused::Changed);
        };
        now.corpus.forget(file);
        let title = docs::titled(&whole);
        let book = book_of(&now, file, &title);
        let hand = signing(&now.state);
        now.retell_written(file, &whole, hand);
        named_anew(&mut now, &root, book, file, &title);
        Ok(())
    }

    // A document of Agents goes only where its own card says, with the words a person approved: the gate of
    // Agents decides both, here as in its own rounds.
    fn agents_own(&self, file: &str, at: &Path) -> Result<Vec<u8>, Refused> {
        let placed = self.placed.get_or_init(|| self.places());
        let one = placed
            .iter()
            .find(|one| agents::same_file(&one.target.at, at) && one.files == [file])
            .filter(|one| !one.target.held())
            .ok_or(Refused::Unfit)?;
        let memory = |piece: &agents::Admitted| piece.card().kind == agents::Kind::Memory;
        if one.target.pieces.iter().any(memory) {
            return Err(Refused::Unfit);
        }
        agents::wanted(&one.target).map_err(|_| Refused::Unfit)
    }

    fn places(&self) -> Vec<Placed> {
        let Some(homes) = Homes::here() else {
            return Vec::new();
        };
        let me = held(self.session).store.device().clone();
        let (state, paths) = self.here();
        let here = tisty_core::machine::here().unwrap_or_default();
        let ledger = Ledger::open(paths.data(), &here);
        targets(&homes, &gated_on((state, paths, &me), &ledger), &ledger)
    }
}

// The lines that say what a document is, and so who reaches it, change only by the person's own hand: the diary's,
// the Ideas sheet's, a plugin's type and the ideas it holds. A change that would put or take away one is refused whole.
// A day of the diary and the sheet itself are where ideas come and go, so there they say nothing.
pub fn class_kept(was: &str, will: &str, holds_ideas: bool) -> bool {
    let marks = |body: &str| {
        let ideas = !holds_ideas && brainstorm::ideas(body) > 0;
        (
            front::diary(body),
            front::brainstorm(body),
            ideas,
            kinds(body),
        )
    };
    marks(was) == marks(will)
}

fn kinds(body: &str) -> Vec<String> {
    let mut kinds: Vec<String> = front::fields(body)
        .into_iter()
        .filter(|one| one.key.eq_ignore_ascii_case(tisty_plugin::documents::FIELD))
        .flat_map(|one| one.values)
        .map(|kind| kind.to_ascii_lowercase())
        .collect();
    kinds.sort();
    kinds
}

/// Whether a new document says it is nothing but plain, or of the types of the plugin that makes it.
pub fn own_kinds(body: &str, plugin: &str) -> bool {
    let plain = !front::diary(body) && !front::brainstorm(body) && brainstorm::ideas(body) == 0;
    let own = |kind: &String| kind.split_once('/').is_some_and(|(id, _)| id == plugin);
    plain && kinds(body).iter().all(own)
}
