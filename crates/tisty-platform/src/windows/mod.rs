use std::io;
use std::path::PathBuf;

mod clouds;
mod facts;
mod file_identity;
mod folders;
mod identity;
mod interpreters;
mod permissions;
mod placeholders;
mod processes;

/// This system, as every contract sees it: no data, named wherever it is needed.
#[derive(Debug, Clone, Copy, Default)]
pub struct System;

const NO_WINDOW: u32 = 0x0800_0000;

fn system32() -> io::Result<PathBuf> {
    std::env::var_os("SystemRoot")
        .filter(|root| !root.is_empty())
        .map(PathBuf::from)
        .filter(|root| root.is_absolute())
        .map(|root| root.join("System32"))
        .ok_or_else(|| io::Error::other("the system folder could not be found"))
}
