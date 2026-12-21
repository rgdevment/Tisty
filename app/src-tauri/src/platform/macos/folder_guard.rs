use crate::platform::{Current, FolderGuard, Guard};

impl FolderGuard for Current {
    // EPERM is the privacy settings' no; a folder closed with `chmod` answers EACCES.
    const GUARD: Option<Guard> = Some(Guard {
        home: &[
            "Desktop",
            "Documents",
            "Downloads",
            "Library/Mobile Documents",
            "Library/CloudStorage/*",
        ],
        drives: "/Volumes",
        refuses_with: 1,
    });
}
