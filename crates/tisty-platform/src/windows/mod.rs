mod clouds;
mod facts;
mod file_identity;
mod folders;
mod identity;
mod permissions;
mod placeholders;

/// This system, as every contract sees it: no data, named wherever it is needed.
#[derive(Debug, Clone, Copy, Default)]
pub struct System;
