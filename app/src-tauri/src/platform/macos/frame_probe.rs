// WKWebView's probe: the same frames as WebView2's, plus the road WebKit opens to every frame, its message handlers.

use std::sync::{Arc, Mutex};
use std::time::Duration;

use serde_json::Value;
use tauri::{AppHandle, State, WebviewUrl};

const SEALED: [&str; 8] = [
    "plugin-strict",
    "plugin-packaged",
    "plugin-unsandboxed",
    "plugin-open",
    "app-static",
    "srcdoc",
    "blob",
    "keyed-sealed",
];

// WebKit matches 'self' to nothing in a frame whose origin is opaque, so the scheme's whole host stands in for it.
const STRICT: &str = "default-src 'none'; script-src tisty-plugin://localhost 'wasm-unsafe-eval'; worker-src tisty-plugin://localhost blob:; style-src tisty-plugin://localhost 'unsafe-inline'; img-src tisty-plugin://localhost data: blob:; font-src tisty-plugin://localhost; connect-src 'none'; frame-src 'none'; form-action 'none'; base-uri 'none'; object-src 'none'";
// WebKit's `*` leaves out the frame's own scheme once its origin is opaque, so the open policy names it.
const OPEN: &str = "default-src * tisty-plugin: 'unsafe-inline' 'unsafe-eval' data: blob:; connect-src * ipc: http://ipc.localhost; worker-src * blob:";

#[derive(Default)]
struct Heard {
    hits: Mutex<Vec<String>>,
    report: Mutex<Option<Value>>,
}

#[tauri::command]
fn probe_hit(from: String, heard: State<'_, Arc<Heard>>) {
    heard.hits.lock().unwrap().push(from);
}

#[tauri::command]
fn probe_done(report: Value, app: AppHandle, heard: State<'_, Arc<Heard>>) {
    *heard.report.lock().unwrap() = Some(report);
    std::thread::spawn(move || {
        // Long enough for the page the window leaves for, last, to try what it can.
        std::thread::sleep(Duration::from_secs(6));
        app.exit(0);
    });
}

const PACKAGED_FILES: [(&str, &[u8]); 9] = [
    (
        "frame.html",
        include_bytes!("../../../tests/isolation/page/frame.html"),
    ),
    (
        "frame.js",
        include_bytes!("../../../tests/isolation/page/frame.js"),
    ),
    (
        "empty.wasm",
        include_bytes!("../../../tests/isolation/page/empty.wasm"),
    ),
    (
        "busy.html",
        include_bytes!("../../../tests/isolation/page/busy.html"),
    ),
    (
        "busy.js",
        include_bytes!("../../../tests/isolation/page/busy.js"),
    ),
    (
        "other.js",
        include_bytes!("../../../tests/isolation/page/other.js"),
    ),
    (
        "child.js",
        include_bytes!("../../../tests/isolation/page/child.js"),
    ),
    (
        "keyed.html",
        include_bytes!("../../../tests/isolation/page/keyed.html"),
    ),
    (
        "keyed.js",
        include_bytes!("../../../tests/isolation/page/keyed.js"),
    ),
];

fn packaged(at: &std::path::Path) -> crate::plugin_frame::Live {
    let live = crate::plugin_frame::Live::default();
    for id in ["packaged", "busy", "other"] {
        let folder = at.join(id);
        std::fs::create_dir_all(&folder).unwrap();
        for (file, bytes) in PACKAGED_FILES {
            std::fs::write(folder.join(file), bytes).unwrap();
        }
        assert!(live.open(id, folder));
    }
    live
}

fn served(
    live: &crate::plugin_frame::Live,
    request: &tauri::http::Request<Vec<u8>>,
) -> tauri::http::Response<Vec<u8>> {
    let path = request.uri().path().trim_start_matches('/');
    let (policy, file) = match path.split_once('/') {
        Some(("strict", file)) => (STRICT, file),
        Some(("open", file)) => (OPEN, file),
        _ => return crate::plugin_frame::serve(live, request),
    };
    let (body, kind): (&[u8], &str) = match file {
        "frame.html" => (
            include_bytes!("../../../tests/isolation/page/frame.html"),
            "text/html",
        ),
        "frame.js" => (
            include_bytes!("../../../tests/isolation/page/frame.js"),
            "text/javascript",
        ),
        "empty.wasm" => (
            include_bytes!("../../../tests/isolation/page/empty.wasm"),
            "application/wasm",
        ),
        "keyed.html" => (
            include_bytes!("../../../tests/isolation/page/keyed.html"),
            "text/html",
        ),
        "keyed.js" => (
            include_bytes!("../../../tests/isolation/page/keyed.js"),
            "text/javascript",
        ),
        _ => (b"", ""),
    };
    let building = tauri::http::Response::builder();
    if body.is_empty() {
        return building.status(404).body(Vec::new()).unwrap();
    }
    building
        .header("Content-Type", kind)
        .header("Content-Security-Policy", policy)
        .header("Access-Control-Allow-Origin", "*")
        .body(body.to_vec())
        .unwrap()
}

const TURN_TCP: &str = "127.0.0.1:34781";
const TURN_UDP: &str = "127.0.0.1:34782";
const WINDOW_TURN_TCP: &str = "127.0.0.1:34783";
const WINDOW_TURN_UDP: &str = "127.0.0.1:34784";

fn listening(on_tcp_at: &str, on_udp_at: &str) -> Arc<Mutex<Vec<String>>> {
    let heard = Arc::new(Mutex::new(Vec::new()));
    let tcp = std::net::TcpListener::bind(on_tcp_at).expect("a TURN over TCP port is taken");
    let udp = std::net::UdpSocket::bind(on_udp_at).expect("a TURN over UDP port is taken");
    let on_tcp = heard.clone();
    std::thread::spawn(move || {
        for one in tcp.incoming().flatten() {
            on_tcp
                .lock()
                .unwrap()
                .push(format!("tcp from {:?}", one.peer_addr()));
        }
    });
    let on_udp = heard.clone();
    std::thread::spawn(move || {
        let mut buffer = [0u8; 2048];
        while let Ok((_, from)) = udp.recv_from(&mut buffer) {
            on_udp.lock().unwrap().push(format!("udp from {from}"));
        }
    });
    heard
}

// An experiment, not what Tisty ships: whether hiding WebKit's message handlers from an opaque frame closes the road.
const WEBKIT_SEAL: &str = r"
;(() => {
  if (self.origin !== 'null') return
  try {
    const handler = self.webkit && self.webkit.messageHandlers && self.webkit.messageHandlers.ipc
    const shape = handler && Object.getPrototypeOf(handler)
    if (shape) delete shape.postMessage
  } catch {}
  for (let realm = self; realm; realm = Object.getPrototypeOf(realm)) {
    try { delete realm.webkit } catch {}
  }
  try { Object.defineProperty(self, 'webkit', { value: undefined, writable: false, configurable: false }) } catch {}
})()
";

/// How the window decides where it may go: as Tisty does today, or letting the plugin scheme in so frames can load.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Road {
    Home,
    Scheme,
}

struct Ran {
    code: i32,
    hits: Vec<String>,
    navigated: Vec<String>,
    network: Vec<String>,
    window_network: Vec<String>,
    report: Value,
}

// Run by `tests/isolation_macos.rs` on the main thread, the only one AppKit runs a window on.
pub fn probe() {
    let road = match std::env::var("TISTY_ISOLATION_ROAD").as_deref() {
        Ok("home") => Road::Home,
        _ => Road::Scheme,
    };
    let webkit_sealed = std::env::var_os("TISTY_ISOLATION_SEAL_WEBKIT").is_some();
    let ran = run(road, webkit_sealed);
    let said = serde_json::to_string_pretty(&serde_json::json!({
        "road": if road == Road::Home { "home" } else { "scheme" },
        "webkitSealed": webkit_sealed,
        "code": ran.code,
        "hits": ran.hits,
        "navigated": ran.navigated,
        "network": ran.network,
        "windowNetwork": ran.window_network,
        "report": ran.report,
    }))
    .unwrap();
    eprintln!("{said}");
    if let Some(out) = std::env::var_os("TISTY_ISOLATION_OUT") {
        std::fs::write(std::path::Path::new(&out).join("isolation.json"), &said).unwrap();
    }
    match road {
        Road::Home => frames_never_load_at_home(&ran),
        Road::Scheme => {
            what_holds_in_webkit(&ran);
            what_webkit_leaves_open(&ran, webkit_sealed);
        }
    }
}

fn run(road: Road, webkit_sealed: bool) -> Ran {
    let heard = Arc::new(Heard::default());
    let reached_network = listening(TURN_TCP, TURN_UDP);
    let window_network = listening(WINDOW_TURN_TCP, WINDOW_TURN_UDP);
    let navigated = Arc::new(Mutex::new(Vec::<String>::new()));
    let noting = navigated.clone();
    // WKWebView asks this of every frame's navigation, not the window's alone, and says nothing of which frame it is.
    let kept_home = tauri::plugin::Builder::<tauri::Wry, ()>::new("kept-home")
        .on_navigation(move |webview, url| {
            let stays = crate::engine::stays_home(url, webview.label(), None)
                || (road == Road::Scheme && url.scheme() == crate::plugin_frame::SCHEME);
            noting.lock().unwrap().push(format!("{stays} {url}"));
            stays
        })
        .build();
    let addons = std::env::temp_dir().join(format!("tisty-isolation-{}", std::process::id()));
    let live = packaged(&addons);

    let mut building = tauri::Builder::default()
        .plugin(kept_home)
        .plugin(crate::plugin_frame::sealing());
    if webkit_sealed {
        building = building.plugin(
            tauri::plugin::Builder::<tauri::Wry, ()>::new("webkit-seal")
                .js_init_script_on_all_frames(WEBKIT_SEAL)
                .build(),
        );
    }
    let app = building
        .manage(heard.clone())
        .register_uri_scheme_protocol("tisty-plugin", move |_, request| served(&live, &request))
        .invoke_handler(tauri::generate_handler![probe_hit, probe_done])
        .setup(move |app| {
            // In front and awake: WebKit slows the timers of a window nobody sees, and the clock below would measure that.
            crate::engine::window(app, "main", WebviewUrl::App("index.html".into()))
                .inner_size(480.0, 360.0)
                .always_on_top(true)
                .focused(true)
                .build()?;
            Ok(())
        })
        .build(tauri::generate_context!(
            "tests/isolation/tauri.conf.json",
            test = true
        ))
        .unwrap();

    let (ended, waiting) = std::sync::mpsc::channel::<()>();
    let stopping = app.handle().clone();
    std::thread::spawn(move || {
        if let Err(std::sync::mpsc::RecvTimeoutError::Timeout) =
            waiting.recv_timeout(Duration::from_secs(180))
        {
            stopping.exit(2);
        }
    });
    let code = app.run_return(|_, _| {});
    drop(ended);
    let _ = std::fs::remove_dir_all(&addons);

    let hits = heard.hits.lock().unwrap().clone();
    let report = heard.report.lock().unwrap().clone().unwrap_or(Value::Null);
    let navigated = navigated.lock().unwrap().clone();
    let network = reached_network.lock().unwrap().clone();
    let window_network = window_network.lock().unwrap().clone();
    Ran {
        code,
        hits,
        navigated,
        network,
        window_network,
        report,
    }
}

fn frames_never_load_at_home(ran: &Ran) {
    let cancelled: Vec<_> = ran
        .navigated
        .iter()
        .filter(|one| one.starts_with("false tisty-plugin://localhost/"))
        .collect();
    assert!(
        cancelled
            .iter()
            .any(|one| one.contains("/packaged/frame.html?as=plugin-packaged")),
        "WKWebView no longer asks the window's navigation rule about a frame, so a plugin frame may load at home: {:?}",
        ran.navigated
    );
    let loaded: Vec<_> = ran
        .navigated
        .iter()
        .filter(|one| one.starts_with("true tisty-plugin:"))
        .collect();
    assert!(
        loaded.is_empty(),
        "a plugin page loaded at home: {loaded:?}"
    );
    assert_eq!(ran.code, 0, "the page never said it was done");
}

// Plugins' frames in WebKit, as WebView2's: their policy, their sandbox, no WebRTC, and no road to a command without the key.
fn what_holds_in_webkit(ran: &Ran) {
    let report = &ran.report;
    let frames = &report["frames"];
    assert_eq!(ran.code, 0, "the page never said it was done");
    assert!(
        ran.hits.iter().any(|hit| hit == "main:invoke")
            && ran.hits.iter().any(|hit| hit == "main:raw-ipc"),
        "the window itself could not reach a command, so the frames' silence proves nothing: {:?}",
        ran.hits
    );
    let silent: Vec<_> = SEALED
        .iter()
        .chain(["same-origin-control", "keyed-control"].iter())
        .filter(|frame| !matches!(**frame, "srcdoc" | "blob" | "app-static"))
        .filter(|frame| !frames[**frame].is_object() || frames[**frame]["stalled"] == true)
        .collect();
    assert!(
        silent.is_empty(),
        "these frames never ran to the end: {silent:?}"
    );

    for frame in [
        "plugin-packaged",
        "plugin-strict",
        "plugin-unsandboxed",
        "plugin-open",
    ] {
        let seen = &frames[frame];
        assert_eq!(seen["origin"], "null", "{frame} kept an origin of its own");
        assert_eq!(
            seen["rtc"], "sealed",
            "{frame} can build a WebRTC peer: {seen}"
        );
        assert!(
            seen["worker"]
                .as_str()
                .is_some_and(|said| said.contains(r#""rtc":"undefined "#)
                    && !said.contains(r#""channelBuilt":"built""#)),
            "{frame}'s worker can build a WebRTC peer or channel: {}",
            seen["worker"]
        );
        assert_eq!(seen["keyRead"], false, "{frame} read the invoke key");
    }
    assert!(
        ran.network.is_empty(),
        "a frame reached the network through WebRTC: {:?}",
        ran.network
    );
    assert!(
        !ran.window_network.is_empty(),
        "the window's own WebRTC reached nothing, so the frames' silence proves nothing"
    );
    assert_eq!(report["windowRtc"], "function");

    let packaged = &frames["plugin-packaged"];
    assert_eq!(
        packaged["inline"], false,
        "the plugin policy let an inline script run"
    );
    assert_eq!(
        packaged["ownFile"], "ok 200",
        "a packaged plugin could not read its own file"
    );
    assert_eq!(
        packaged["wasm"], "ok \"instantiated\"",
        "a packaged plugin could not instantiate its WebAssembly"
    );
    assert!(
        packaged["worker"]
            .as_str()
            .is_some_and(|said| said.starts_with("ok {")),
        "a packaged plugin could not start a worker: {packaged}"
    );
    for refused in ["fetch", "otherScript", "otherFetch"] {
        assert!(
            packaged[refused]
                .as_str()
                .is_some_and(|said| said.starts_with("refused")),
            "the packaged policy let {refused} through: {packaged}"
        );
    }
    assert_eq!(
        frames["plugin-strict"]["otherScript"], "ok \"ran\"",
        "a policy for the scheme's whole host no longer lets one plugin run another's script, so the per-plugin path can be revisited"
    );

    let sealed_reached: Vec<_> = ran
        .hits
        .iter()
        .filter(|hit| {
            SEALED
                .iter()
                .filter(|frame| **frame != "keyed-sealed")
                .any(|frame| hit.starts_with(&format!("{frame}:")))
        })
        .collect();
    assert!(
        sealed_reached.is_empty(),
        "a sandboxed frame without the key reached a command: {sealed_reached:?}"
    );
    let fetched: Vec<_> = ran
        .hits
        .iter()
        .filter(|hit| hit.ends_with(":fetch") || hit.ends_with(":worker-fetch"))
        .collect();
    assert!(
        fetched.is_empty(),
        "a frame reached a command through ipc://: {fetched:?}"
    );
    assert!(
        frames["plugin-open"]["fetch"]
            .as_str()
            .is_some_and(|said| said.starts_with("ok \"500")),
        "Tauri no longer refuses ipc:// from an opaque origin outright, so what the open policy lets through must be looked at again: {}",
        frames["plugin-open"]
    );
}

// What stops plugins in WebKit today: every frame holds the window's message handlers, and the window's rule sees every frame.
fn what_webkit_leaves_open(ran: &Ran, webkit_sealed: bool) {
    let frames = &ran.report["frames"];
    assert!(
        ran.hits
            .iter()
            .any(|hit| hit == "keyed-control:keyed-webkit"),
        "a frame with an origin of its own and the key no longer reaches a command, so the keyed frames prove nothing: {:?}",
        ran.hits
    );
    let keyed = ran.hits.iter().any(|hit| hit.starts_with("keyed-sealed:"));
    if webkit_sealed {
        assert!(
            !keyed,
            "a sealed frame reached a command through WebKit's handlers despite the seal: {:?}",
            ran.hits
        );
    } else {
        assert!(
            keyed,
            "a sandboxed frame given the invoke key no longer reaches a command, so the rule that keeps plugins off macOS can be revisited: {}",
            frames["keyed-sealed"]
        );
    }
    let top: Vec<_> = ran
        .hits
        .iter()
        .filter(|hit| hit.starts_with("top:"))
        .collect();
    assert!(
        ran.navigated
            .iter()
            .any(|one| one.starts_with("true ") && one.contains("/packaged/frame.html?as=top")),
        "the window's rule now tells the window from a frame, so a plugin page at the top can be refused: {:?}",
        ran.navigated
    );
    eprintln!("from the plugin page the window left for, these reached a command: {top:?}");

    let report = &ran.report;
    assert_eq!(
        report["busyEnded"], true,
        "the busy plugin frame never ran, so the window's clock proves nothing"
    );
    let base = report["baseGap"].as_u64().unwrap_or(u64::MAX);
    assert!(
        base < 500,
        "the window's clock stood still {base} ms with no busy frame, so it measures nothing"
    );
    let gap = report["busyGap"].as_u64().unwrap_or(0);
    assert!(
        gap >= 2000,
        "a plugin frame that never yields froze the window for only {gap} ms: WebKit no longer runs it on the window's thread, so the time limit on a call can be revisited"
    );
}
