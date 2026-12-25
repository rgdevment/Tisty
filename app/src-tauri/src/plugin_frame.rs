use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::RwLock;

use tauri::http::{Method, Request, Response, StatusCode};
use tisty_plugin::frame;
use tisty_plugin::libraries::{self, Library, SHARED};
pub use tisty_plugin::manifest::id_well_formed;
use tisty_plugin::package::sha256;

pub const SCHEME: &str = "tisty-plugin";
const SEAL: &str = concat!(
    include_str!("plugin_seal.js"),
    include_str!("plugin_keys.js")
);
// Where a hint to connect ahead asks no rule, no words a frame writes into its page may carry one.
const HINTLESS: &str = include_str!("plugin_hints.js");
// Where the script names the origin of Tisty's window, the only page its port may go to.
const WINDOW: &str = "{{window}}";
const LONGEST_PATH: usize = 512;
// Among what the window is served from, a folder for each library Tisty brings: the very files the window loads.
const LIBRARIES: &str = "libraries";

#[derive(Default)]
pub struct Live {
    open: RwLock<HashMap<String, Served>>,
    guarded: RwLock<HashSet<String>>,
}

/// What an open plugin's frames load: its own folder, and the shared libraries its manifest declares.
#[derive(Clone, Default)]
pub struct Served {
    pub folder: PathBuf,
    pub uses: Vec<String>,
    pub files: Option<BTreeMap<String, String>>,
    /// Tisty's own, which share an address, and with it a process, until one of them hangs.
    pub together: bool,
}

// The engine asks at `<scheme>.<host>`, and Wry hands it over as `<host>`.
fn past_scheme(host: &str) -> &str {
    host.strip_prefix(SCHEME)
        .and_then(|rest| rest.strip_prefix('.'))
        .unwrap_or(host)
}

impl Served {
    // Where it was asked for, when that is an address of its own: no other plugin's files are ever served there.
    fn home(&self, id: &str, asked: &Request<Vec<u8>>) -> Option<String> {
        let host = past_scheme(asked.uri().host()?);
        // One Tisty stopped for its silence comes back at a new address, away from the process it left hung.
        let place = match host.split_once('.') {
            Some((turn, _)) if turn.parse::<u32>().is_ok() => format!("{turn}.{id}"),
            _ => id.to_owned(),
        };
        std::iter::once(origin_at(&place))
            .chain(self.together.then(origin))
            .find(|home| {
                home.split_once("://")
                    .is_some_and(|(_, served)| past_scheme(served) == host)
            })
    }

    fn is_as_judged(&self, file: &Path, bytes: &[u8]) -> bool {
        let Some(files) = &self.files else {
            return true;
        };
        std::fs::canonicalize(&self.folder)
            .ok()
            .and_then(|root| {
                let inside = file.strip_prefix(root).ok()?;
                let named: Option<Vec<&str>> = inside
                    .components()
                    .map(|part| part.as_os_str().to_str())
                    .collect();
                files.get(&named?.join("/")).cloned()
            })
            .is_some_and(|hash| hash == sha256(bytes))
    }
}

/// Tisty's one copy of each shared library: how one of its files is read and the tables they are held to.
pub struct Shelf<'a> {
    pub read: &'a dyn Fn(&str) -> Option<Vec<u8>>,
    pub shared: &'static [Library],
}

#[cfg(test)]
impl Shelf<'_> {
    pub const EMPTY: Self = Self {
        read: &|_| None,
        shared: &[],
    };
}

impl Live {
    #[allow(dead_code)]
    pub fn open(&self, id: &str, folder: PathBuf) -> bool {
        if !id_well_formed(id) {
            return false;
        }
        self.open
            .write()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .insert(
                id.to_string(),
                Served {
                    folder,
                    ..Served::default()
                },
            );
        true
    }

    pub fn keep(&self, open: impl IntoIterator<Item = (String, Served)>) {
        let fresh = open
            .into_iter()
            .filter(|(id, _)| id_well_formed(id))
            .collect();
        *self
            .open
            .write()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = fresh;
    }

    pub fn close(&self, id: &str) {
        self.open
            .write()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .remove(id);
    }

    #[cfg(test)]
    pub(crate) fn folder(&self, id: &str) -> Option<PathBuf> {
        self.served(id).map(|one| one.folder)
    }

    fn guards(&self, window: &str, holds: bool) {
        let mut guarded = self
            .guarded
            .write()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        match holds {
            true => guarded.insert(window.to_owned()),
            false => guarded.remove(window),
        };
    }

    fn is_guarded(&self, window: &str) -> bool {
        self.guarded
            .read()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .contains(window)
    }

    fn served(&self, id: &str) -> Option<Served> {
        self.open
            .read()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .get(id)
            .cloned()
    }
}

pub fn origin() -> String {
    use crate::platform::{Current, PluginFrames};
    Current.scheme_origin(SCHEME)
}

pub fn origin_at(place: &str) -> String {
    use crate::platform::{Current, PluginFrames};
    Current.scheme_origin_at(SCHEME, place)
}

pub fn policy(home: &str, id: &str) -> String {
    frame::policy(&format!("{home}/{id}/"))
}

fn inner(path: &str) -> Option<(String, Vec<String>)> {
    if path.len() > LONGEST_PATH {
        return None;
    }
    let rest = path.strip_prefix('/')?;
    let (id, file) = rest.split_once('/')?;
    if !id_well_formed(id) {
        return None;
    }
    let file = if file.is_empty() { "index.html" } else { file };
    let segments: Vec<String> = file.split('/').map(str::to_string).collect();
    if !segments.iter().all(|one| frame::segment_well_formed(one)) {
        return None;
    }
    Some((id.to_string(), segments))
}

fn refused(status: StatusCode) -> Response<Vec<u8>> {
    Response::builder()
        .status(status)
        .header("Cache-Control", "no-store")
        .body(Vec::new())
        .unwrap_or_default()
}

fn read_without_leaving(folder: &Path, segments: &[String]) -> Option<(PathBuf, Vec<u8>)> {
    let root = std::fs::canonicalize(folder).ok()?;
    let mut asked = root.clone();
    for one in segments {
        asked.push(one);
    }
    let real = std::fs::canonicalize(&asked).ok()?;
    if !real.starts_with(&root) || !real.is_file() {
        return None;
    }
    let bytes = std::fs::read(&real).ok()?;
    Some((real, bytes))
}

// `/<id>/@uses/<library>/<file>`: under the plugin's own address, so its policy covers it and only one that declared it gets it.
fn shared(open: &Served, shelf: &Shelf, rest: &str) -> Option<(PathBuf, Vec<u8>)> {
    let (named, file) = rest
        .strip_prefix(libraries::SEGMENT)?
        .strip_prefix('/')?
        .split_once('/')?;
    if !open.uses.iter().any(|one| one == named) {
        return None;
    }
    let bytes = libraries::copy(shelf.read, shelf.shared, named, file)?;
    Some((PathBuf::from(file), bytes))
}

// A window whose frames could leave their page is served none, and where a frame could reach the network only Tisty's own.
fn serve_in(
    window: &str,
    live: &Live,
    shelf: &Shelf,
    request: &Request<Vec<u8>>,
    hints_held: bool,
) -> Response<Vec<u8>> {
    let asked = request.uri().path().trim_start_matches('/');
    let id = asked.split('/').next().unwrap_or_default();
    let lets_in = hints_held || live.served(id).is_some_and(|open| open.together);
    if live.is_guarded(window) && lets_in {
        serve(live, shelf, request)
    } else {
        refused(StatusCode::NOT_FOUND)
    }
}

pub fn serve(live: &Live, shelf: &Shelf, request: &Request<Vec<u8>>) -> Response<Vec<u8>> {
    if request.method() != Method::GET {
        return refused(StatusCode::METHOD_NOT_ALLOWED);
    }
    let path = request.uri().path();
    let asked = path.strip_prefix('/').and_then(|rest| rest.split_once('/'));
    let Some((id, rest)) = asked else {
        return refused(StatusCode::NOT_FOUND);
    };
    let Some(open) = live.served(id) else {
        return refused(StatusCode::NOT_FOUND);
    };
    let Some(home) = open.home(id, request) else {
        return refused(StatusCode::NOT_FOUND);
    };
    let found = shared(&open, shelf, rest).or_else(|| {
        let (_, segments) = inner(path)?;
        read_without_leaving(&open.folder, &segments)
            .filter(|(file, body)| open.is_as_judged(file, body))
    });
    match found {
        Some((file, body)) => answered(&policy(&home, id), &file, body),
        None => refused(StatusCode::NOT_FOUND),
    }
}

fn answered(policy: &str, file: &Path, body: Vec<u8>) -> Response<Vec<u8>> {
    frame::headers(policy, file)
        .into_iter()
        .fold(Response::builder(), |reply, (name, value)| {
            reply.header(name, value)
        })
        .body(body)
        .unwrap_or_else(|_| refused(StatusCode::INTERNAL_SERVER_ERROR))
}

fn seal(window: &str, hints_held: bool) -> String {
    let sealed = SEAL.replace(WINDOW, window);
    if hints_held {
        sealed
    } else {
        HINTLESS.to_owned() + &sealed
    }
}

// connect-src does not govern WebRTC, so a plugin's frames, and any frame they make, never get its constructors.
pub fn sealing<R: tauri::Runtime>(window: &str) -> tauri::plugin::TauriPlugin<R> {
    use crate::platform::{Current, PluginFrames};
    tauri::plugin::Builder::new("plugin-seal")
        .js_init_script_on_all_frames(seal(window, Current.frames_kept_off_the_network()))
        .on_webview_ready(|webview| guarding(&webview))
        .build()
}

// A page may write its own path, so only the host is fit for a log.
fn place_of(address: &str) -> &str {
    address.split('/').nth(2).unwrap_or_default()
}

fn guarding<R: tauri::Runtime>(webview: &tauri::Webview<R>) {
    use crate::platform::{Current, PluginFrames};
    use crate::to_window::ToWindow;
    use tauri::Manager;
    use tisty_core::witness::{self, Fact, channel};
    let (hears, shown) = (webview.app_handle().clone(), webview.label().to_owned());
    let (app, window) = (webview.app_handle().clone(), webview.label().to_owned());
    let says = move |holds: bool| {
        if let Some(live) = app.try_state::<Live>() {
            live.guards(&window, holds);
        }
    };
    // A window may take the name of one that closed.
    says(false);
    let asked = webview.with_webview(move |platform| {
        let lost = says.clone();
        let held = Current.frames_stay(&platform, SCHEME, Box::new(move || lost(false)));
        says(held.is_ok());
        if let Err(why) = held {
            log::warn!("no plugin is served in a window whose frames may leave their page: {why}");
        }
        let fell = Box::new(move |addresses: Vec<String>| {
            let places: Vec<_> = addresses.iter().map(|one| place_of(one)).collect();
            if !places.is_empty() {
                witness::warn(
                    channel::WINDOW,
                    "the process of a page ended",
                    &[
                        ("in", Fact::Plain(shown.clone())),
                        ("at", Fact::Plain(places.join(","))),
                    ],
                );
            }
            let _ = ToWindow::PluginFell(addresses).to(&hears, &shown);
        });
        if let Err(why) = Current.frames_fall(&platform, SCHEME, fell) {
            witness::warn(
                channel::WINDOW,
                "a page whose process ends will be noticed late",
                &[("why", Fact::Why(why))],
            );
        }
    });
    if let Err(why) = asked {
        log::warn!("no plugin is served in a window that could not be reached: {why}");
    }
}

pub fn served<R: tauri::Runtime>(building: tauri::Builder<R>, window: &str) -> tauri::Builder<R> {
    use tauri::Manager;
    if !crate::plugin_went::plugins_run_here() {
        return building;
    }
    building
        .plugin(sealing(window))
        .manage(Live::default())
        .register_asynchronous_uri_scheme_protocol(SCHEME, |context, request, responder| {
            let app = context.app_handle().clone();
            let window = context.webview_label().to_owned();
            tauri::async_runtime::spawn_blocking(move || {
                let live = app.state::<Live>();
                let assets = app.asset_resolver();
                let shelf = Shelf {
                    read: &|at| Some(assets.get(format!("{LIBRARIES}/{at}"))?.bytes),
                    shared: SHARED,
                };
                use crate::platform::{Current, PluginFrames};
                let hints_held = Current.frames_kept_off_the_network();
                responder.respond(serve_in(&window, &live, &shelf, &request, hints_held));
            });
        })
}

// What the plugins keep while Tisty runs: what they hear, what was approved, the calls running and their health.
pub fn hearing(building: tauri::Builder<tauri::Wry>) -> tauri::Builder<tauri::Wry> {
    building
        .manage(crate::plugin_events::Hearing::default())
        .manage(crate::plugin_bridge::Approved::default())
        .manage(crate::plugin_bridge::Calls::default())
        .manage(crate::plugin_bridge::process::going::Runs::default())
        .manage(crate::plugin_capture::Captures::default())
        .manage(crate::plugin_sheets::Sheets::default())
        .manage(crate::plugin_cards::Cards::default())
        .manage(crate::plugin_health::Warding::default())
        .manage(crate::plugin_items::Items::default())
        .manage(crate::plugin_trees::Trees::default())
        .manage(crate::plugin_rounds::Rounds::default())
        .manage(crate::plugin_launch::Launch::default())
        .manage(crate::answers::plugins::Looking::default())
        .manage(crate::answers::directory::Browsing::default())
}

#[cfg(test)]
#[path = "plugin_frame_test.rs"]
mod tests;
