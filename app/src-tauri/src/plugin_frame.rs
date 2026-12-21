use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::RwLock;

use tauri::http::{Method, Request, Response, StatusCode};
use tisty_plugin::libraries::{self, Library, SHARED};
pub use tisty_plugin::manifest::id_well_formed;

pub const SCHEME: &str = "tisty-plugin";
const SEAL: &str = include_str!("plugin_seal.js");
const LONGEST_PATH: usize = 512;
// Among the installer's resources, a folder for each library Tisty brings.
const LIBRARIES: &str = "resources/libraries";

#[derive(Default)]
pub struct Live {
    open: RwLock<HashMap<String, Served>>,
}

/// What an open plugin's frames load: its own folder, and the shared libraries its manifest declares.
#[derive(Clone, Default)]
pub struct Served {
    pub folder: PathBuf,
    pub uses: Vec<String>,
}

/// Tisty's one copy of each shared library: where it lies and the table each file is held to.
#[derive(Default)]
pub struct Shelf {
    pub root: PathBuf,
    pub shared: &'static [Library],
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

    #[cfg_attr(not(tisty_flag = "plugins"), allow(dead_code))]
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

    #[cfg_attr(not(tisty_flag = "plugins"), allow(dead_code))]
    pub fn close(&self, id: &str) {
        self.open
            .write()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .remove(id);
    }

    pub(crate) fn folder(&self, id: &str) -> Option<PathBuf> {
        self.served(id).map(|one| one.folder)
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

pub fn policy(id: &str) -> String {
    let own = format!("{}/{id}/", origin());
    format!(
        "default-src 'none'; script-src {own} 'wasm-unsafe-eval'; worker-src blob:; style-src {own} 'unsafe-inline'; img-src {own} data: blob:; font-src {own}; media-src {own} blob:; connect-src {own}; frame-src 'none'; form-action 'none'; base-uri 'none'; object-src 'none'; webrtc 'block'; sandbox allow-scripts"
    )
}

fn segment_well_formed(segment: &str) -> bool {
    !segment.is_empty()
        && !segment.starts_with('.')
        && segment
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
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
    if !segments.iter().all(|one| segment_well_formed(one)) {
        return None;
    }
    Some((id.to_string(), segments))
}

fn kind(file: &Path) -> &'static str {
    match file
        .extension()
        .and_then(|one| one.to_str())
        .map(str::to_ascii_lowercase)
        .as_deref()
    {
        Some("html") => "text/html; charset=utf-8",
        Some("js" | "mjs") => "text/javascript; charset=utf-8",
        Some("css") => "text/css; charset=utf-8",
        Some("json") => "application/json",
        Some("wasm") => "application/wasm",
        Some("svg") => "image/svg+xml",
        Some("png") => "image/png",
        Some("jpg" | "jpeg") => "image/jpeg",
        Some("gif") => "image/gif",
        Some("webp") => "image/webp",
        Some("woff") => "font/woff",
        Some("woff2") => "font/woff2",
        Some("ttf") => "font/ttf",
        Some("txt" | "md") => "text/plain; charset=utf-8",
        _ => "application/octet-stream",
    }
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
fn shared(live: &Live, shelf: &Shelf, path: &str) -> Option<(String, PathBuf, Vec<u8>)> {
    let (id, rest) = path.strip_prefix('/')?.split_once('/')?;
    let (named, file) = rest
        .strip_prefix(libraries::SEGMENT)?
        .strip_prefix('/')?
        .split_once('/')?;
    if !live.served(id)?.uses.iter().any(|one| one == named) {
        return None;
    }
    let bytes = libraries::copy(&shelf.root, shelf.shared, named, file)?;
    Some((id.to_owned(), PathBuf::from(file), bytes))
}

pub fn serve(live: &Live, shelf: &Shelf, request: &Request<Vec<u8>>) -> Response<Vec<u8>> {
    if request.method() != Method::GET {
        return refused(StatusCode::METHOD_NOT_ALLOWED);
    }
    if let Some((id, file, body)) = shared(live, shelf, request.uri().path()) {
        return answered(&id, &file, body);
    }
    let Some((id, segments)) = inner(request.uri().path()) else {
        return refused(StatusCode::NOT_FOUND);
    };
    let Some(folder) = live.folder(&id) else {
        return refused(StatusCode::NOT_FOUND);
    };
    let Some((file, body)) = read_without_leaving(&folder, &segments) else {
        return refused(StatusCode::NOT_FOUND);
    };
    answered(&id, &file, body)
}

fn answered(id: &str, file: &Path, body: Vec<u8>) -> Response<Vec<u8>> {
    Response::builder()
        .header("Content-Type", kind(file))
        .header("Content-Security-Policy", policy(id))
        .header("Access-Control-Allow-Origin", "*")
        .header("X-Content-Type-Options", "nosniff")
        .header("Referrer-Policy", "no-referrer")
        .header("Cache-Control", "no-store")
        .body(body)
        .unwrap_or_else(|_| refused(StatusCode::INTERNAL_SERVER_ERROR))
}

// connect-src does not govern WebRTC, so a plugin's frames, and any frame they make, never get its constructors.
pub fn sealing<R: tauri::Runtime>() -> tauri::plugin::TauriPlugin<R> {
    tauri::plugin::Builder::new("plugin-seal")
        .js_init_script_on_all_frames(SEAL)
        .build()
}

pub fn served<R: tauri::Runtime>(building: tauri::Builder<R>) -> tauri::Builder<R> {
    use crate::platform::{Current, PluginFrames};
    use tauri::Manager;
    if !cfg!(tisty_flag = "plugins") || !Current.frames_held_apart() {
        return building;
    }
    building
        .plugin(sealing())
        .manage(Live::default())
        .register_asynchronous_uri_scheme_protocol(SCHEME, |context, request, responder| {
            let app = context.app_handle().clone();
            tauri::async_runtime::spawn_blocking(move || {
                let live = app.state::<Live>();
                let shelf = Shelf {
                    root: app
                        .path()
                        .resource_dir()
                        .unwrap_or_default()
                        .join(LIBRARIES),
                    shared: SHARED,
                };
                responder.respond(serve(&live, &shelf, &request));
            });
        })
}

// What the plugins keep while Tisty runs: what they hear, what was approved, the calls running and their health.
#[cfg(tisty_flag = "plugins")]
pub fn hearing(building: tauri::Builder<tauri::Wry>) -> tauri::Builder<tauri::Wry> {
    building
        .manage(crate::plugin_events::Hearing::default())
        .manage(crate::plugin_bridge::Approved::default())
        .manage(crate::plugin_bridge::Calls::default())
        .manage(crate::plugin_capture::Captures::default())
        .manage(crate::plugin_health::Warding::default())
        .manage(crate::plugin_launch::Launch::default())
        .manage(crate::answers::plugins::Looking::default())
        .manage(crate::answers::directory::Browsing::default())
}

#[cfg(not(tisty_flag = "plugins"))]
pub fn hearing(building: tauri::Builder<tauri::Wry>) -> tauri::Builder<tauri::Wry> {
    building
}

#[cfg(test)]
#[path = "plugin_frame_test.rs"]
mod tests;
