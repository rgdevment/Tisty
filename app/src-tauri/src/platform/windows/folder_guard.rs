use crate::platform::{Current, FolderGuard, Guard};

impl FolderGuard for Current {
    const GUARD: Option<Guard> = None;
}
