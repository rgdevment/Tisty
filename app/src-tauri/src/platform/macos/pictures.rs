use std::path::{Path, PathBuf};

use crate::platform::{Current, Pictures};

impl Pictures for Current {
    fn reads_heic(&self) -> bool {
        true
    }

    fn as_seen(&self, found: PathBuf, _cache: &Path) -> Option<PathBuf> {
        Some(found)
    }

    // The one that comes with every Mac, which reads whatever Preview reads and keeps the photo upright.
    fn written(&self, from: &Path, into: &Path, quality: f32, longest: Option<u32>) -> bool {
        let mut asked = std::process::Command::new("/usr/bin/sips");
        asked
            .args(["-s", "format", "jpeg", "-s", "formatOptions"])
            .arg(format!("{}", (quality * 100.0).round() as u32));
        if let Some(longest) = longest {
            asked.arg("-Z").arg(longest.to_string());
        }
        // `sips` answers 0 for a source it cannot open, so only a picture that is really there counts.
        let there_before = into.exists();
        let said = from.is_file()
            && asked
                .arg(from)
                .arg("--out")
                .arg(into)
                .output()
                .is_ok_and(|done| done.status.success());
        let written = said && into.metadata().is_ok_and(|it| it.len() > 0);
        if !written && !there_before {
            let _ = std::fs::remove_file(into);
        }
        written
    }
}
