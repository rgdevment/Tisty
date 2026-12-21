use crate::platform::{Current, FolderGuard, Guard};

impl FolderGuard for Current {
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
