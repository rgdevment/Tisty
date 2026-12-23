use std::collections::BTreeMap;
use std::sync::{Mutex, MutexGuard, PoisonError};

use crate::plugin_bridge::Refused;

/// What each plugin asked and the person has not answered: one of each at most, and a newer one takes its place.
pub struct Tickets<T>(Mutex<BTreeMap<String, (String, T)>>);

impl<T: Clone> Tickets<T> {
    pub const fn new() -> Self {
        Self(Mutex::new(BTreeMap::new()))
    }

    pub fn put(&self, plugin: &str, asked: T) -> String {
        let ticket = ulid::Ulid::generate().to_string();
        self.all()
            .insert(plugin.to_owned(), (ticket.clone(), asked));
        ticket
    }

    pub fn of(&self, plugin: &str, ticket: &str) -> Result<T, Refused> {
        self.all()
            .get(plugin)
            .filter(|(one, _)| one == ticket)
            .map(|(_, asked)| asked.clone())
            .ok_or(Refused::Missing)
    }

    pub fn drop(&self, plugin: &str) {
        self.all().remove(plugin);
    }

    fn all(&self) -> MutexGuard<'_, BTreeMap<String, (String, T)>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
