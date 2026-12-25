use std::collections::BTreeMap;

use tisty_core::api::documents::docs;
use tisty_core::api::syncing::agents::{self, Gate, Ledger};
use tisty_core::event::{DocAdd, Event, Said};
use tisty_core::model::FolderId;
use tisty_core::{Op, State};

use super::agents_gate::gated_saying;
use crate::Session;

/// A document nobody made yet goes by this name, which no real one takes.
pub const UNMADE: &str = "unmade";

/// Changes told to a copy of the state, through the same events that would write them: nothing here reaches the disk.
pub struct Drafts<'a> {
    session: &'a Session,
    state: State,
    words: BTreeMap<String, String>,
    rewritten: Vec<String>,
}

impl<'a> Drafts<'a> {
    pub fn over(session: &'a Session) -> Self {
        Self {
            session,
            state: (*session.state).clone(),
            words: BTreeMap::new(),
            rewritten: Vec::new(),
        }
    }

    pub fn told(mut self, ops: impl IntoIterator<Item = Op>) -> Self {
        for op in ops {
            self.tell(op);
        }
        self
    }

    pub fn rewritten(mut self, file: &str, body: &str) -> Self {
        let body = docs::settled(body);
        let said = Said::of(&body).agreed();
        let mut ops = self.state.settling(file, &body);
        let mut all = self.state.docs.values();
        if let Some(kept) = all.find(|one| one.file == file)
            && said.news_for(kept)
        {
            ops.push(Op::DocSaid {
                id: kept.id,
                d: said,
            });
        }
        self.words.insert(file.to_string(), body);
        self.rewritten.push(file.to_string());
        self.told(ops)
    }

    pub fn made(mut self, body: &str, folder: FolderId) -> Self {
        let body = docs::settled(body);
        self.tell(Op::DocAdd {
            id: ulid::Ulid::generate(),
            d: DocAdd {
                step_of: None,
                wrote: None,
                guest: false,
                sown: false,
                made: None,
                by: None,
                file: UNMADE.to_string(),
                order: String::new(),
                said: Some(Said::of(&body).agreed()),
                folder: Some(folder),
                page_of: None,
                task_of: None,
                edited: None,
            },
        });
        self.words.insert(UNMADE.to_string(), body);
        self
    }

    pub(super) fn gate(&self, ledger: &Ledger) -> Gate {
        let here = (
            &self.state,
            &self.session.paths,
            self.session.store.device(),
        );
        gated_saying(here, ledger, &self.words)
    }

    /// What `waits_marked` leaves on the disk before a document is rewritten.
    pub(super) fn marked(&self, ledger: &mut Ledger) {
        let before = &self.session.state;
        for kept in before.docs.values() {
            if self.rewritten.contains(&kept.file)
                && agents::holds(before, kept)
                && agents::unclaimed(kept, ledger, self.session.store.device())
            {
                ledger.wait_all([kept.file.as_str()]);
            }
        }
    }

    fn tell(&mut self, op: Op) {
        let event = Event::new(
            self.session.store.device().clone(),
            jiff::Timestamp::now(),
            op,
        );
        self.state.apply(&event);
    }
}
