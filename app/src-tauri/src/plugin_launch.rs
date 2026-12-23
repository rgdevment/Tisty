use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use tisty_plugin::safe::{LAUNCHES, Launches};

use crate::viewing::plugin_setup::{self, Changed};
use crate::{Answer, Refusal};

// Past what the window waits for one plugin: one still loading by then holds the window, and leaving is the way out of it.
pub const LOADS_WITHIN: Duration = Duration::from_secs(8);

struct Start {
    at: PathBuf,
    launches: Launches,
    loading_since: Option<Instant>,
}

/// This process's start, kept on disk so the next one knows whether it ever finished opening.
#[derive(Default)]
pub struct Launch(Mutex<Option<Start>>);

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Spared {
    /// Two starts in a row failed: only Tisty's own open until the person says otherwise.
    pub safe: bool,
    /// The officials whose installer copy failed too.
    pub without: Vec<String>,
}

pub fn read(home: &Path) -> Launches {
    std::fs::read(home.join(LAUNCHES))
        .map(|bytes| Launches::read(&bytes))
        .unwrap_or_default()
}

// Unwritten, the start goes on: what is lost is one count, never the plugins.
fn kept(at: &Path, launches: &Launches) -> std::io::Result<()> {
    if let Some(home) = at.parent() {
        std::fs::create_dir_all(home)?;
    }
    let incoming = at.with_extension("json.incoming");
    std::fs::write(&incoming, launches.written())?;
    std::fs::rename(incoming, at)
}

impl Launch {
    fn now(&self) -> MutexGuard<'_, Option<Start>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Once per process, before the window can ask for a plugin: a reload of the window is not another start.
    pub fn begin(&self, home: &Path, community: bool) {
        let mut now = self.now();
        if now.is_some() {
            return;
        }
        let mut launches = read(home);
        launches.begin(community);
        let at = home.join(LAUNCHES);
        let _ = kept(&at, &launches);
        *now = Some(Start {
            at,
            launches,
            loading_since: None,
        });
    }

    fn change(&self, change: impl FnOnce(&mut Start)) -> std::io::Result<()> {
        let mut now = self.now();
        let Some(start) = now.as_mut() else {
            return Ok(());
        };
        let before = start.launches.clone();
        change(start);
        if start.launches == before {
            return Ok(());
        }
        kept(&start.at, &start.launches)
    }

    pub fn loading(&self, id: &str) -> std::io::Result<()> {
        self.change(|start| {
            start.launches.loading(id);
            start.loading_since = Some(Instant::now());
        })
    }

    pub fn loaded(&self) -> std::io::Result<()> {
        self.change(|start| {
            start.launches.loaded();
            start.loading_since = None;
        })
    }

    pub fn opened(&self) -> std::io::Result<()> {
        self.change(|start| {
            start.launches.opened();
            start.loading_since = None;
        })
    }

    pub fn held(&self, suspect: Option<String>) -> std::io::Result<()> {
        self.change(|start| start.launches.held(suspect))
    }

    pub fn answers(&self) -> std::io::Result<()> {
        self.change(|start| start.launches.answers())
    }

    pub fn resume(&self) -> std::io::Result<()> {
        self.change(|start| start.launches.resume())
    }

    /// Leaving on purpose says nothing of the plugins, unless one has held the window since it began to load.
    pub fn left(&self) {
        let _ = self.change(|start| {
            if !start
                .loading_since
                .is_some_and(|since| since.elapsed() >= LOADS_WITHIN)
            {
                start.launches.left();
            }
        });
    }

    pub fn spared(&self) -> Spared {
        self.now()
            .as_ref()
            .map(|start| Spared {
                safe: start.launches.safe().is_some(),
                without: start.launches.without().to_vec(),
            })
            .unwrap_or_default()
    }

    #[cfg(test)]
    fn loading_for(&self, long: Duration) {
        if let Some(start) = self.now().as_mut() {
            start.loading_since = Instant::now().checked_sub(long);
        }
    }
}

// Each waits on the disk before it answers, so a plugin is named there before its frame exists.
#[tauri::command]
pub fn plugin_loading(id: String, launch: tauri::State<'_, Launch>) -> Answer<()> {
    if !tisty_plugin::manifest::id_well_formed(&id) {
        return Err(Refusal::of("invalid"));
    }
    launch.loading(&id).map_err(|_| Refusal::of("unwritable"))
}

#[tauri::command]
pub fn plugin_loaded(launch: tauri::State<'_, Launch>) -> Answer<()> {
    launch.loaded().map_err(|_| Refusal::of("unwritable"))
}

/// The window finished opening its plugins, or found none to open.
#[tauri::command]
pub fn plugins_opened(app: tauri::AppHandle, launch: tauri::State<'_, Launch>) -> Answer<()> {
    crate::plugin_watch::begin(&app);
    launch.opened().map_err(|_| Refusal::of("unwritable"))
}

/// The person asks for what a failed start left out: the next list brings it back.
#[tauri::command]
pub fn plugins_resume(
    app: tauri::AppHandle,
    window: tauri::WebviewWindow,
    launch: tauri::State<'_, Launch>,
) -> Answer<()> {
    plugin_setup::main_or_any_setup(&window)?;
    launch.resume().map_err(|_| Refusal::of("unwritable"))?;
    plugin_setup::tell(&app, window.label(), Changed::all());
    Ok(())
}

#[cfg(test)]
#[path = "plugin_launch_test.rs"]
mod tests;
