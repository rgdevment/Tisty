use std::cell::Cell;
use std::fs::File;

thread_local! {
    static OPENED: Cell<u64> = const { Cell::new(0) };
    static LOOKED: Cell<u64> = const { Cell::new(0) };
    static FLUSHED: Cell<u64> = const { Cell::new(0) };
}

pub fn opened() {
    OPENED.with(|one| one.set(one.get() + 1));
}

pub fn opens() -> u64 {
    OPENED.with(Cell::get)
}

pub fn from_now() -> u64 {
    OPENED.with(|one| one.replace(0))
}

pub fn looked() {
    LOOKED.with(|one| one.set(one.get() + 1));
}

pub fn looks_from_now() -> u64 {
    LOOKED.with(|one| one.replace(0))
}

/// Every wait for the disk goes through here, so what a tick or a round costs in them is counted
/// where its time depends on the disk underneath.
pub fn flushed(file: &File) -> std::io::Result<()> {
    FLUSHED.with(|one| one.set(one.get() + 1));
    file.sync_all()
}

pub fn flushes_from_now() -> u64 {
    FLUSHED.with(|one| one.replace(0))
}

#[cfg(test)]
#[path = "counting_test.rs"]
mod tests;
