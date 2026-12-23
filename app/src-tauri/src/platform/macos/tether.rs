use std::collections::BTreeSet;
use std::process::Child;
use std::sync::{Mutex, MutexGuard, PoisonError};

use tisty_core::processes::{Tie, Tied};
use tisty_platform::Processes;

use crate::platform::{Current, Tether};

static HELD: Mutex<BTreeSet<u32>> = Mutex::new(BTreeSet::new());

// The group the child leads, since it started alone.
struct Group(u32);

impl Drop for Group {
    fn drop(&mut self) {
        // Whoever takes it out ends it, so it is never ended twice.
        if held().remove(&self.0) {
            Current.left_behind(self.0);
        }
    }
}

impl Tie for Group {
    fn loosed(self: Box<Self>) {
        held().remove(&self.0);
    }
}

impl Tether for Current {
    fn tethered(&self, child: &Child) -> std::io::Result<Tied> {
        held().insert(child.id());
        Ok(Box::new(Group(child.id())))
    }

    fn let_go_of_all(&self) {
        for led_by in std::mem::take(&mut *held()) {
            Current.left_behind(led_by);
        }
    }
}

fn held() -> MutexGuard<'static, BTreeSet<u32>> {
    HELD.lock().unwrap_or_else(PoisonError::into_inner)
}
