use std::collections::{HashMap, VecDeque};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use tisty_plugin::bridge::Method;
use tisty_plugin::calls::{Fault, MOST_RUNNING_EACH, Refused};
use tisty_plugin::record::Installed;

// Calls running at once, for one plugin and for all: past them a read is refused as busy, and a write waits.
// Provisional until measured on a VM with the five officials loaded.
pub const MOST_RUNNING: usize = 16;
const LONGEST_CALL: usize = 64;
pub const MOST_EARLY: usize = 64;

// Over what any save of Tisty's takes. With the while of the tasks added, still under the 30 seconds closing Tisty waits.
const PATIENCE: Duration = Duration::from_secs(10);
const AGAIN: Duration = Duration::from_millis(100);
const AGAIN_AT_MOST: Duration = Duration::from_secs(1);

type Key = (String, String);

#[derive(Default)]
struct Places {
    running: HashMap<Key, Arc<AtomicBool>>,
    // The writes that found no place, first come first served: the next place is theirs, and no read takes it.
    lined: VecDeque<Key>,
}

impl Places {
    fn of(&self, plugin: &str) -> usize {
        self.running.keys().filter(|(one, _)| one == plugin).count()
    }

    fn free_for(&self, key: &Key) -> bool {
        let ahead: Vec<&str> = self
            .lined
            .iter()
            .take_while(|one| *one != key)
            .map(|(plugin, _)| plugin.as_str())
            .collect();
        let its = ahead.iter().filter(|one| **one == key.0).count();
        let others = ahead
            .iter()
            .filter(|one| self.of(one) < MOST_RUNNING_EACH)
            .count();
        self.of(&key.0) + its < MOST_RUNNING_EACH && self.running.len() + others < MOST_RUNNING
    }
}

fn open(places: &Mutex<Places>) -> MutexGuard<'_, Places> {
    places.lock().unwrap_or_else(PoisonError::into_inner)
}

// Each call running, by plugin and by the call's own token, so the window can stop one it stopped waiting for.
#[derive(Default)]
pub struct Calls {
    places: Arc<Mutex<Places>>,
    // Stopped before they got here, or between two tries: the window's two words may arrive in either order.
    early: Mutex<VecDeque<Key>>,
}

impl Calls {
    pub fn begin(&self, plugin: &str, call: &str) -> Result<Ticket, Refused> {
        if call.is_empty() || call.len() > LONGEST_CALL {
            return Err(Refused::Invalid);
        }
        let mut places = open(&self.places);
        let key = (plugin.to_owned(), call.to_owned());
        if places.running.contains_key(&key) {
            return Err(Refused::Invalid);
        }
        if self.early().contains(&key) {
            return Err(Refused::Cancelled);
        }
        if !places.free_for(&key) {
            return Err(Refused::Busy);
        }
        let stop = Arc::new(AtomicBool::new(false));
        places.running.insert(key.clone(), Arc::clone(&stop));
        Ok(Ticket {
            places: Arc::clone(&self.places),
            key,
            stop,
        })
    }

    fn line_up(&self, plugin: &str, call: &str) -> InLine {
        let key = (plugin.to_owned(), call.to_owned());
        open(&self.places).lined.push_back(key.clone());
        InLine {
            places: Arc::clone(&self.places),
            key,
        }
    }

    pub fn cancel(&self, plugin: &str, call: &str) {
        let places = open(&self.places);
        if let Some(stop) = places.running.get(&(plugin.to_owned(), call.to_owned())) {
            stop.store(true, Ordering::Relaxed);
            return;
        }
        if call.len() > LONGEST_CALL {
            return;
        }
        let mut early = self.early();
        if early.len() >= MOST_EARLY {
            early.pop_front();
        }
        early.push_back((plugin.to_owned(), call.to_owned()));
    }

    fn early(&self) -> MutexGuard<'_, VecDeque<Key>> {
        self.early.lock().unwrap_or_else(PoisonError::into_inner)
    }

    #[cfg(test)]
    pub fn running(&self) -> usize {
        open(&self.places).running.len()
    }
}

// Holds a call's place until the work really ends, whichever way it ends.
pub struct Ticket {
    places: Arc<Mutex<Places>>,
    key: Key,
    stop: Arc<AtomicBool>,
}

impl Ticket {
    pub fn stopped(&self) -> bool {
        self.stop.load(Ordering::Relaxed)
    }
}

impl Drop for Ticket {
    fn drop(&mut self) {
        open(&self.places).running.remove(&self.key);
    }
}

struct InLine {
    places: Arc<Mutex<Places>>,
    key: Key,
}

impl Drop for InLine {
    fn drop(&mut self) {
        open(&self.places).lined.retain(|one| *one != self.key);
    }
}

/// What a person may lose by leaving the page that asked for it.
pub fn waits(method: Method) -> bool {
    crate::plugin_docs::answers(method)
        || crate::plugin_tasks::answers(method)
        || matches!(method, Method::StoreSet | Method::StoreDelete)
}

// One past the pace of the tasks waits that while out too: given up sooner, those sent after it would land without it.
pub fn patience(record: &Installed, method: Method) -> Option<Instant> {
    let paced = crate::plugin_tasks::answers(method) || method == Method::DocsMoveEntry;
    let pace = (paced && !record.came_with_tisty()).then_some(crate::plugin_tasks::A_WHILE);
    waits(method).then(|| Instant::now() + PATIENCE + pace.unwrap_or_default())
}

/// Makes it again while Tisty is busy, since a write told so wrote nothing. Between two tries it holds no place.
pub async fn until_free<T, Work>(
    calls: &Calls,
    (plugin, call): (&str, &str),
    until: Option<Instant>,
    make: impl Fn(Ticket) -> Work,
) -> Result<T, Fault>
where
    Work: Future<Output = Result<T, Fault>>,
{
    let mut line = None;
    let mut rest = AGAIN;
    loop {
        let (busy, pause) = match calls.begin(plugin, call) {
            Ok(ticket) => {
                line = None;
                match make(ticket).await {
                    Err(fault) if fault.why == Refused::Busy => {
                        rest = (rest * 2).min(AGAIN_AT_MOST);
                        (fault, rest)
                    }
                    ended => return ended,
                }
            }
            Err(Refused::Busy) => {
                if until.is_some() && line.is_none() {
                    line = Some(calls.line_up(plugin, call));
                }
                (Refused::Busy.into(), AGAIN)
            }
            Err(why) => return Err(why.into()),
        };
        if until.is_none_or(|until| Instant::now() + pause > until) {
            return Err(busy);
        }
        tokio::time::sleep(pause).await;
    }
}

#[cfg(test)]
#[path = "plugin_bridge_calls_test.rs"]
mod tests;
