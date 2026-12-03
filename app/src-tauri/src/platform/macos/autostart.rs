use std::path::{Path, PathBuf};

use crate::platform::{Autostart, Current};
use crate::waking::{HUSHED, Waking};

impl Autostart for Current {
    fn waking(&self) -> Waking {
        let Some(app) = bundle() else {
            return Waking::none();
        };
        let wakes = plist()
            .and_then(|at| std::fs::read_to_string(at).ok())
            .is_some_and(|text| names(&text, &app));
        Waking {
            offered: true,
            wakes,
            theirs: false,
        }
    }

    fn wake(&self, wanted: bool) -> std::io::Result<()> {
        let (Some(app), Some(at)) = (bundle(), plist()) else {
            return Ok(());
        };
        wake_at(&app, &at, wanted)
    }
}

const LABEL: &str = "dev.rgdevment.tisty";

fn wake_at(app: &Path, at: &Path, wanted: bool) -> std::io::Result<()> {
    if wanted {
        if let Some(folder) = at.parent() {
            std::fs::create_dir_all(folder)?;
        }
        return std::fs::write(at, written(app));
    }
    match std::fs::remove_file(at) {
        Err(why) if why.kind() == std::io::ErrorKind::NotFound => Ok(()),
        other => other,
    }
}

fn bundle() -> Option<PathBuf> {
    bundle_of(&std::env::current_exe().ok()?)
}

pub(super) fn bundle_of(exe: &Path) -> Option<PathBuf> {
    exe.ancestors()
        .find(|at| at.extension().is_some_and(|kind| kind == "app"))
        .map(Path::to_path_buf)
}

fn plist() -> Option<PathBuf> {
    std::env::var_os("HOME").map(|home| {
        PathBuf::from(home)
            .join("Library")
            .join("LaunchAgents")
            .join(format!("{LABEL}.plist"))
    })
}

fn names(text: &str, app: &Path) -> bool {
    let at = escaped(&app.display().to_string());
    text.contains(&format!("<string>{at}</string>"))
}

fn written(app: &Path) -> String {
    let at = escaped(&app.display().to_string());
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>Label</key>
    <string>{LABEL}</string>
    <key>ProgramArguments</key>
    <array>
        <string>/usr/bin/open</string>
        <string>-a</string>
        <string>{at}</string>
        <string>--args</string>
        <string>{HUSHED}</string>
    </array>
    <key>RunAtLoad</key>
    <true/>
    <key>LimitLoadToSessionType</key>
    <string>Aqua</string>
</dict>
</plist>
"#
    )
}

fn escaped(one: &str) -> String {
    one.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

#[cfg(test)]
#[path = "autostart_test.rs"]
mod tests;
