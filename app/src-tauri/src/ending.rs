use std::sync::atomic::{AtomicBool, Ordering};

/// Told when dropped, so by a panic too: what runs beside a round waits for its end, and would wait forever.
pub(crate) struct Ending<'a>(pub(crate) &'a AtomicBool);

impl Drop for Ending<'_> {
    fn drop(&mut self) {
        self.0.store(true, Ordering::SeqCst);
    }
}
