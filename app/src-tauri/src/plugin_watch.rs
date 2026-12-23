use std::sync::{Arc, Mutex, MutexGuard, Once, PoisonError};
use std::time::{Duration, Instant};

use tauri::Manager;

use crate::platform::{Current, PluginFrames};
use crate::plugin_bridge::Approved;
use crate::plugin_launch::{LOADS_WITHIN, Launch};

const LOOKS_EVERY: Duration = Duration::from_secs(1);
const ASKS_EVERY: Duration = Duration::from_secs(3);
// The same wait that tells a plugin holds the window while it loads.
const HELD_AFTER: Duration = LOADS_WITHIN;
// A look this late means the computer slept or stalled, and the page with it.
const LATE: Duration = Duration::from_secs(4);

/// What the page owes an answer to, and since when.
struct Watch {
    looked: Instant,
    tried: Option<Instant>,
    owes_since: Option<Instant>,
}

impl Watch {
    fn new(now: Instant) -> Self {
        Self {
            looked: now,
            tried: None,
            owes_since: None,
        }
    }

    fn look(&mut self, now: Instant) {
        if now.duration_since(self.looked) >= LATE {
            self.owes_since = self.owes_since.map(|_| now);
        }
        self.looked = now;
    }

    fn holds(&self, now: Instant) -> bool {
        self.owes_since
            .is_some_and(|since| now.duration_since(since) >= HELD_AFTER)
    }

    // Asked again though it owes an answer: a page loaded anew never answers what the one before was asked.
    fn asks(&mut self, now: Instant) -> bool {
        let due = self
            .tried
            .is_none_or(|tried| now.duration_since(tried) >= ASKS_EVERY);
        if due {
            self.tried = Some(now);
        }
        due
    }

    fn asked(&mut self, now: Instant) {
        self.owes_since.get_or_insert(now);
    }

    fn answered(&mut self) {
        self.owes_since = None;
    }
}

// The plugin it is laid on, when only one could be: the frames share a thread, and nothing tells which one keeps it.
fn suspect(mut loose: Vec<String>) -> Option<String> {
    (loose.len() == 1).then(|| loose.remove(0))
}

/// Where a plugin's frame runs on the window's thread, one that never yields freezes the window after it opened, and
/// nothing in the page is left to say so. Tisty asks from outside, and leaves word on disk for the next start.
pub fn begin(app: &tauri::AppHandle) {
    static ONCE: Once = Once::new();
    if !Current.frames_hold_the_window() {
        return;
    }
    let app = app.clone();
    ONCE.call_once(|| {
        std::thread::spawn(move || watching(&app));
    });
}

// Each look is taken on the main thread, where the page's answers arrive, and waited for: while the system keeps that
// thread, as with a dialog of its own, no look is taken, and a page that could not be heard is not one that holds.
fn watching(app: &tauri::AppHandle) {
    let watch = Arc::new(Mutex::new(Watch::new(Instant::now())));
    loop {
        std::thread::sleep(LOOKS_EVERY);
        let (looking, watch) = (app.clone(), watch.clone());
        let (done, waiting) = std::sync::mpsc::channel::<()>();
        let sent = app.run_on_main_thread(move || {
            looked(&looking, &watch);
            drop(done);
        });
        if sent.is_err() {
            return;
        }
        let _ = waiting.recv();
    }
}

fn now(watch: &Mutex<Watch>) -> MutexGuard<'_, Watch> {
    watch.lock().unwrap_or_else(PoisonError::into_inner)
}

fn looked(app: &tauri::AppHandle, watch: &Arc<Mutex<Watch>>) {
    let launch = app.state::<Launch>();
    let loose = app.state::<Approved>().community();
    let window = app.get_webview_window("main").filter(|_| !loose.is_empty());
    let at = Instant::now();
    let Some(window) = window else {
        let mut watch = now(watch);
        watch.look(at);
        watch.answered();
        let _ = launch.answers();
        return;
    };
    let (holds, asks) = {
        let mut watch = now(watch);
        watch.look(at);
        (watch.holds(at), watch.asks(at))
    };
    if holds {
        let _ = launch.held(suspect(loose));
    }
    if asks {
        now(watch).asked(at);
        let (hearing, app) = (watch.clone(), app.clone());
        let sent = window.eval_with_callback("1", move |_| {
            now(&hearing).answered();
            let _ = app.state::<Launch>().answers();
        });
        if sent.is_err() {
            now(watch).answered();
        }
    }
}

#[cfg(test)]
#[path = "plugin_watch_test.rs"]
mod tests;
