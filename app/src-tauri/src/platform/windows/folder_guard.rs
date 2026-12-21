use crate::platform::{Current, FolderGuard, Guard};

// A desktop program reaches every folder its person does: a refusal here is the folder's own permissions, and nothing asks.
impl FolderGuard for Current {
    const GUARD: Option<Guard> = None;
}
