use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use serde::Serialize;
use tisty_plugin::record::Installed;

/// A script running now, as the person is told of it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Going {
    /// Named here and good for this run alone: all the window can say is which of these to stop.
    pub run: String,
    pub plugin: String,
    pub name: String,
    pub script: String,
}

struct One {
    told: Going,
    stop: Arc<AtomicBool>,
}

/// Every script running now, whichever plugin or window asked for it.
#[derive(Default)]
pub struct Runs(Mutex<Vec<One>>);

pub type Tell<'a> = &'a dyn Fn(Vec<Going>);

impl Runs {
    pub fn begin<'a>(&'a self, record: &Installed, script: &str, tell: Tell<'a>) -> Place<'a> {
        let run = ulid::Ulid::generate().to_string();
        let stop = Arc::new(AtomicBool::new(false));
        let one = One {
            told: Going {
                run: run.clone(),
                plugin: record.id.clone(),
                name: record.name.clone(),
                script: script.to_owned(),
            },
            stop: Arc::clone(&stop),
        };
        self.change(tell, |all| all.push(one));
        Place {
            runs: self,
            run,
            stop,
            tell,
        }
    }

    pub fn now(&self) -> Vec<Going> {
        told(&self.all())
    }

    pub fn stop(&self, run: &str) {
        if let Some(one) = self.all().iter().find(|one| one.told.run == run) {
            one.stop.store(true, Ordering::Relaxed);
        }
    }

    // Told with the lock held: told after it, an older list could be the last one the window hears.
    fn change(&self, tell: Tell<'_>, with: impl FnOnce(&mut Vec<One>)) {
        let mut all = self.all();
        with(&mut all);
        tell(told(&all));
    }

    fn all(&self) -> MutexGuard<'_, Vec<One>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

fn told(all: &[One]) -> Vec<Going> {
    all.iter().map(|one| one.told.clone()).collect()
}

/// Holds a run's place among those told until it ends, whichever way it does.
pub struct Place<'a> {
    runs: &'a Runs,
    run: String,
    stop: Arc<AtomicBool>,
    tell: Tell<'a>,
}

impl Place<'_> {
    pub fn stopped(&self) -> bool {
        self.stop.load(Ordering::Relaxed)
    }
}

impl Drop for Place<'_> {
    fn drop(&mut self) {
        self.runs
            .change(self.tell, |all| all.retain(|one| one.told.run != self.run));
    }
}

#[cfg(test)]
#[path = "plugin_bridge_going_test.rs"]
mod tests;
