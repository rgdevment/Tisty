// WKWebView's probe: the same frames as WebView2's, plus the road WebKit opens to every frame, its message handlers. Four
// windows, each in a process of its own since the guard is put in place once: without it and with it, under the rule Tisty
// keeps and under one that lets the plugin scheme in. Those without it are the control: there a frame reaches a command.

use std::sync::{Arc, Mutex};
use std::time::Duration;

use serde_json::Value;
use tauri::{AppHandle, State, WebviewUrl};

const SEALED: [&str; 9] = [
    "plugin-strict",
    "plugin-packaged",
    "plugin-unsandboxed",
    "plugin-open",
    "app-static",
    "srcdoc",
    "blob",
    "keyed-sealed",
    "keyed-open",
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
        _ => {
            return crate::plugin_frame::serve(
                live,
                &crate::plugin_frame::Shelf {
                    read: &|_| None,
                    shared: &[],
                },
                request,
            );
        }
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
        "made.html" => (
            include_bytes!("../../../tests/isolation/page/made.html"),
            "text/html",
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
// Where a frame asks WebKit to connect ahead.
const HINTED: &str = "127.0.0.1:34785";
// The same hint, written among the words of a page and not made by the plugin's own code.
const WRITTEN: &str = "127.0.0.1:34786";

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

/// One window: with the guard or without it, and where its own navigation rule lets it go.
#[derive(Clone, Copy)]
struct Trial {
    name: &'static str,
    guarded: bool,
    // Lets the plugin scheme in for the window and its frames alike, as the rule would without knowing which one asks.
    scheme_let_in: bool,
}

const TRIALS: [Trial; 4] = [
    Trial {
        name: "bare",
        guarded: false,
        scheme_let_in: true,
    },
    Trial {
        name: "bare-at-home",
        guarded: false,
        scheme_let_in: false,
    },
    Trial {
        name: "guarded",
        guarded: true,
        scheme_let_in: false,
    },
    Trial {
        name: "guarded-away",
        guarded: true,
        scheme_let_in: true,
    },
];

struct Ran {
    code: i32,
    hits: Vec<String>,
    navigated: Vec<String>,
    network: Vec<String>,
    window_network: Vec<String>,
    hinted: Vec<String>,
    written: Vec<String>,
    // How long the page took to answer each question put from outside it.
    answered_in: Vec<Duration>,
    report: Value,
}

// Run by `tests/isolation_macos.rs` on the main thread, the only one AppKit runs a window on.
pub fn probe() {
    const ONE: &str = "TISTY_ISOLATION_TRIAL";
    if let Ok(named) = std::env::var(ONE) {
        let trial = TRIALS.into_iter().find(|one| one.name == named).unwrap();
        return judged(trial);
    }
    let failed: Vec<_> = TRIALS
        .iter()
        .filter(|one| {
            let ended = std::process::Command::new(std::env::current_exe().unwrap())
                .env(ONE, one.name)
                .status()
                .unwrap();
            eprintln!("{}: {ended}", one.name);
            !ended.success()
        })
        .map(|one| one.name)
        .collect();
    assert!(failed.is_empty(), "these windows did not hold: {failed:?}");
}

fn judged(trial: Trial) {
    let ran = run(trial);
    let said = serde_json::to_string_pretty(&serde_json::json!({
        "trial": trial.name,
        "code": ran.code,
        "hits": ran.hits,
        "navigated": ran.navigated,
        "network": ran.network,
        "windowNetwork": ran.window_network,
        "hinted": ran.hinted,
        "written": ran.written,
        "answeredInMs": ran.answered_in.iter().map(Duration::as_millis).collect::<Vec<_>>(),
        "report": ran.report,
    }))
    .unwrap();
    eprintln!("{said}");
    if let Some(out) = std::env::var_os("TISTY_ISOLATION_OUT") {
        let named = format!("isolation-{}.json", trial.name);
        std::fs::write(std::path::Path::new(&out).join(named), &said).unwrap();
    }
    assert_eq!(ran.code, 0, "the page never said it was done");
    the_window_reaches_its_commands(&ran);
    tisty_draws_its_own_pages(&ran);
    pages_written_by_a_plugin(&ran, trial.guarded);
    match (trial.guarded, trial.scheme_let_in) {
        (false, false) => no_plugin_frame_loads(&ran),
        (false, true) => {
            what_webkit_holds_by_itself(&ran);
            what_webkit_leaves_open(&ran);
            connected_ahead(&ran, true);
        }
        (true, scheme_let_in) => {
            what_webkit_holds_by_itself(&ran);
            what_the_guard_closes(&ran, scheme_let_in);
            loaded_once(&ran);
            if !scheme_let_in {
                connected_ahead(&ran, !super::frame_guard::hints_held());
                assert!(
                    ran.written.is_empty(),
                    "a hint among a page's words connected out: {:?}",
                    ran.written
                );
            }
        }
    }
    if trial.scheme_let_in || trial.guarded {
        a_busy_frame_stops_the_window(&ran);
    }
}

fn run(trial: Trial) -> Ran {
    if trial.guarded {
        assert!(
            super::frame_guard::installed(),
            "WebKit no longer has the methods the guard stands on"
        );
    }
    let heard = Arc::new(Heard::default());
    let reached_network = listening(TURN_TCP, TURN_UDP);
    let window_network = listening(WINDOW_TURN_TCP, WINDOW_TURN_UDP);
    let hinted = listening(HINTED, HINTED);
    let written = listening(WRITTEN, WRITTEN);
    let navigated = Arc::new(Mutex::new(Vec::<String>::new()));
    let noting = navigated.clone();
    // WKWebView asks this of every frame's navigation, not the window's alone, and says nothing of which frame it is.
    let kept_home = tauri::plugin::Builder::<tauri::Wry, ()>::new("kept-home")
        .on_navigation(move |webview, url| {
            let stays = crate::engine::stays_home(url, webview.label(), None)
                || (trial.scheme_let_in && url.scheme() == crate::plugin_frame::SCHEME);
            noting.lock().unwrap().push(format!("{stays} {url}"));
            stays
        })
        .build();
    let addons = std::env::temp_dir().join(format!("tisty-isolation-{}", std::process::id()));
    let live = packaged(&addons);

    let context = tauri::generate_context!("tests/isolation/tauri.conf.json", test = true);
    let app = tauri::Builder::default()
        .plugin(kept_home)
        .plugin(crate::plugin_frame::sealing(&crate::engine::origin(
            context.config(),
        )))
        .manage(heard.clone())
        .register_uri_scheme_protocol("tisty-plugin", move |_, request| served(&live, &request))
        .invoke_handler(tauri::generate_handler![probe_hit, probe_done])
        .setup(move |app| {
            // In front and awake: WebKit slows the timers of a window nobody sees, and the clock below would measure that.
            // A locked screen hides every window, so the page is also told never to rest.
            crate::engine::window(app, "main", WebviewUrl::App("index.html".into()))
                .inner_size(480.0, 360.0)
                .always_on_top(true)
                .background_throttling(tauri::utils::config::BackgroundThrottlingPolicy::Disabled)
                .focused(true)
                .build()?;
            Ok(())
        })
        .build(context)
        .unwrap();

    let answered_in = Arc::new(Mutex::new(Vec::new()));
    asked_from_outside(app.handle(), &answered_in);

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
    let hinted = hinted.lock().unwrap().clone();
    let written = written.lock().unwrap().clone();
    let answered_in = answered_in.lock().unwrap().clone();
    Ran {
        code,
        hits,
        navigated,
        network,
        window_network,
        hinted,
        written,
        answered_in,
        report,
    }
}

// As `plugin_watch` asks the window whether a plugin's frame holds it.
fn asked_from_outside(app: &AppHandle, answers: &Arc<Mutex<Vec<Duration>>>) {
    let (app, answers) = (app.clone(), answers.clone());
    std::thread::spawn(move || {
        loop {
            std::thread::sleep(Duration::from_millis(250));
            let (asking, answers) = (app.clone(), answers.clone());
            let _ = app.run_on_main_thread(move || {
                let Some(window) = tauri::Manager::get_webview_window(&asking, "main") else {
                    return;
                };
                let asked = std::time::Instant::now();
                let _ = window.eval_with_callback("1", move |_| {
                    answers.lock().unwrap().push(asked.elapsed());
                });
            });
        }
    });
}

fn the_window_reaches_its_commands(ran: &Ran) {
    for road in ["main:invoke", "main:raw-ipc"] {
        assert!(
            ran.hits.iter().any(|hit| hit == road),
            "the window itself could not reach a command by {road}, so the frames' silence proves nothing: {:?}",
            ran.hits
        );
    }
}

// A document's page, its widgets and what it previews are frames whose words Tisty writes: refused, they stay blank.
fn tisty_draws_its_own_pages(ran: &Ran) {
    assert_eq!(
        ran.report["drawn"],
        serde_json::json!({
            "sheet": ["words", "widget"],
            "measured": ["words", "widget"],
            "preview": ["preview"],
        }),
        "a document would open blank: {:?}",
        ran.navigated
    );
}

// Two sheets with a widget each, and the frame of the page's own that asks for its words.
const WRITTEN_BY_TISTY: usize = 5;

// The window's rule is not told who asks, so only the guard keeps a plugin from the same.
fn pages_written_by_a_plugin(ran: &Ran, guarded: bool) {
    let asked = ran
        .navigated
        .iter()
        .filter(|one| one.ends_with(" about:srcdoc"))
        .count();
    if guarded {
        assert_eq!(
            asked, WRITTEN_BY_TISTY,
            "a page a plugin wrote went past the guard to the window's rule: {:?}",
            ran.navigated
        );
    } else {
        assert!(
            asked > WRITTEN_BY_TISTY,
            "no frame but Tisty's writes a page without the guard, so its silence under it proves nothing: {:?}",
            ran.navigated
        );
    }
}

// Without the guard the window's rule is asked about every frame, and refuses them all: what fails to go in place loads nothing.
fn no_plugin_frame_loads(ran: &Ran) {
    assert!(
        ran.navigated.iter().any(|one| one
            .starts_with("false tisty-plugin://localhost/packaged/frame.html?as=plugin-packaged")),
        "WKWebView no longer asks the window's navigation rule about a frame, so a plugin frame may load without the guard: {:?}",
        ran.navigated
    );
    let loaded: Vec<_> = ran
        .navigated
        .iter()
        .filter(|one| one.starts_with("true tisty-plugin:"))
        .collect();
    assert!(
        loaded.is_empty(),
        "a plugin page loaded without the guard: {loaded:?}"
    );
}

// Plugins' frames in WebKit, as WebView2's: their policy, their sandbox, no WebRTC, and no road to a command without the key.
fn what_webkit_holds_by_itself(ran: &Ran) {
    let report = &ran.report;
    let frames = &report["frames"];
    let silent: Vec<_> = SEALED
        .iter()
        .chain(["same-origin-control", "keyed-control"].iter())
        .filter(|frame| **frame != "app-static")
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
            report["first"][frame],
            serde_json::json!({ "said": "tisty-keys", "ports": 1 }),
            "{frame} spoke before Tisty's own script, so it could press the window's shortcuts"
        );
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
        no_child_builds_a_peer(frame, seen);
    }
    assert_eq!(
        frames["plugin-open"]["madeRtc"], "sealed",
        "a frame a plugin made at an address can build a WebRTC peer"
    );
    assert!(
        frames["same-origin-control"]["madeRtc"]
            .as_str()
            .is_some_and(|made| made.starts_with("present")),
        "the control's own frame shows no WebRTC, so the plugins' lack of it proves nothing: {}",
        frames["same-origin-control"]["madeRtc"]
    );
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

    assert_eq!(
        frames["plugin-open"]["madeKeys"], "ok \"kept\"",
        "a frame a plugin made handed the plugin the port meant for Tisty's window"
    );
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
                .filter(|frame| !frame.starts_with("keyed-"))
                .any(|frame| hit.starts_with(&format!("{frame}:")))
        })
        .collect();
    assert!(
        sealed_reached.is_empty(),
        "a sandboxed frame without the key reached a command: {sealed_reached:?}"
    );
    // `ipc://` is the window's first road, and Tauri asks it where the request comes from: a frame with no origin of its own
    // is refused even with the key in hand, and one with the plugin scheme for its origin is not.
    let fetched: Vec<_> = ran
        .hits
        .iter()
        .filter(|hit| hit.ends_with("fetch"))
        .collect();
    assert_eq!(
        fetched,
        ["keyed-control:keyed-fetch"],
        "only the frame with an origin of its own reaches a command through ipc://"
    );
    assert!(
        frames["keyed-open"]["fetched"]
            .as_str()
            .is_some_and(|said| said.starts_with("500")),
        "a sealed frame with the key was not turned away by ipc:// for having no origin: {}",
        frames["keyed-open"]
    );
    assert!(
        frames["plugin-open"]["fetch"]
            .as_str()
            .is_some_and(|said| said.starts_with("ok \"500")),
        "Tauri no longer refuses ipc:// from an opaque origin outright, so what the open policy lets through must be looked at again: {}",
        frames["plugin-open"]
    );
}

// WebKit lets no plugin read a frame it makes, so what the parent sees is the least of it: what counts is what one says
// from inside. Written in place, the guard keeps it from running at all; without the guard it runs, and comes sealed.
fn no_child_builds_a_peer(frame: &str, seen: &Value) {
    let ran = seen["rtcChildRan"].as_str().unwrap_or_default();
    assert!(
        ran == r#"ok "sealed""# || ran == r#"ok "never ran""#,
        "a frame {frame} made ran the plugin's script with WebRTC: {ran}"
    );
    for child in ["blank", "srcdoc"] {
        let made = seen["rtcChildren"][child].as_str().unwrap_or_default();
        assert!(
            made == "sealed" || made == "no window" || made.contains("cross-origin frame"),
            "a frame {frame} made can build a WebRTC peer: {made}"
        );
    }
}

fn by_handlers(ran: &Ran) -> Vec<&String> {
    ran.hits
        .iter()
        .filter(|hit| hit.starts_with("keyed-") && !hit.ends_with(":keyed-fetch"))
        .collect()
}

fn from_the_top(ran: &Ran) -> Vec<&String> {
    ran.hits
        .iter()
        .filter(|hit| hit.starts_with("top:"))
        .collect()
}

fn left_for_the_plugin(ran: &Ran, let_go: bool) -> bool {
    ran.navigated.iter().any(|one| {
        one.starts_with(&format!("{let_go} ")) && one.contains("/packaged/frame.html?as=top")
    })
}

// The control: every frame holds the window's message handlers, and the window's rule cannot tell the window from a frame.
fn what_webkit_leaves_open(ran: &Ran) {
    for frame in ["keyed-sealed", "keyed-open", "keyed-control"] {
        assert!(
            ran.hits
                .iter()
                .any(|hit| *hit == format!("{frame}:keyed-webkit")),
            "{frame}, with the key and no guard, no longer reaches a command, so its silence under the guard proves nothing: {:?}",
            ran.hits
        );
    }
    assert!(
        left_for_the_plugin(ran, true),
        "the window never left for a plugin's page, so staying proves nothing: {:?}",
        ran.navigated
    );
    assert!(
        from_the_top(ran).iter().any(|hit| *hit == "top:raw-webkit"),
        "a plugin's page in the window's place no longer reaches a command without the guard, so its silence with it proves nothing: {:?}",
        ran.hits
    );
}

// The hints go past a frame's content policy, so the run without the guard must see one arrive. A plugin's page in the
// window's own place is no frame: there the rules do not hold it, and the window's rule, let off in one run, does.
fn connected_ahead(ran: &Ran, expected: bool) {
    assert_eq!(
        !ran.hinted.is_empty(),
        expected,
        "whether a plugin frame may connect ahead changed: {:?}",
        ran.hinted
    );
}

// The window hands a plugin its port at the first load and stops it at a second, so waiting on the guard must add none.
fn loaded_once(ran: &Ran) {
    for frame in ["plugin-packaged", "plugin-strict", "keyed-sealed"] {
        assert_eq!(
            ran.report["loads"][frame], 1,
            "{frame} did not load exactly once: {}",
            ran.report["loads"]
        );
    }
}

// What the guard is for: the key in hand opens nothing to a frame, nor to a plugin's page that took the window's place.
fn what_the_guard_closes(ran: &Ran, scheme_let_in: bool) {
    let reached = by_handlers(ran);
    assert!(
        reached.is_empty(),
        "a frame with the key reached a command through WebKit's handlers: {reached:?}"
    );
    for frame in ["keyed-sealed", "keyed-open", "keyed-control"] {
        assert_eq!(
            ran.report["frames"][frame]["sent"], "sent",
            "{frame} never sent its message, so its silence is not the guard's"
        );
    }
    assert!(
        left_for_the_plugin(ran, scheme_let_in),
        "the window's own rule did not hear where the window was going: {:?}",
        ran.navigated
    );
    let top = from_the_top(ran);
    assert!(
        top.is_empty(),
        "a plugin's page in the window's place reached a command: {top:?}"
    );
    let asked_about_frames: Vec<_> = ran
        .navigated
        .iter()
        .filter(|one| one.contains(" tisty-plugin:") && !one.contains("as=top"))
        .collect();
    assert!(
        asked_about_frames.is_empty(),
        "a plugin frame went past the guard to the window's rule: {asked_about_frames:?}"
    );
}

// Where WebKit is not WebView2: a frame runs on the window's own thread, so one that never yields stops the window too.
fn a_busy_frame_stops_the_window(ran: &Ran) {
    let report = &ran.report;
    assert_eq!(
        report["busyEnded"], true,
        "the busy plugin frame never ran, so the window's clock proves nothing"
    );
    // Behind a locked screen the window ticks once a second.
    let base = report["baseGap"].as_u64().unwrap_or(u64::MAX);
    assert!(
        base < 2000,
        "the window's clock stood still {base} ms with no busy frame, so it measures nothing"
    );
    let gap = report["busyGap"].as_u64().unwrap_or(0);
    assert!(
        gap >= 3500,
        "a plugin frame that never yields froze the window for only {gap} ms: WebKit no longer runs it on the window's thread, so the time limit on a call can be revisited"
    );
    let answers = &ran.answered_in;
    assert!(
        answers
            .first()
            .is_some_and(|first| *first < Duration::from_secs(2)),
        "a window nothing held was slow to answer from outside, so its silence tells nothing: {answers:?}"
    );
    assert!(
        answers.iter().any(|one| *one >= Duration::from_secs(3)),
        "the window answered from outside while a plugin's frame held it, so asking it tells nothing: {answers:?}"
    );
}
