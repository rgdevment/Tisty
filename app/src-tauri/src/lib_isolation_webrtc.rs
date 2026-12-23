use std::sync::{Arc, Mutex};
use std::time::Duration;

use serde_json::Value;
use tauri::{AppHandle, State, WebviewUrl};

use super::{OPEN, asked, listening};
use crate::plugin_frame::{self, Live, SCHEME};

// The engine as Tisty starts it, less its two locks on WebRTC. Nothing but this computer is ever named.
const LET_OUT: &str = "--disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection --autoplay-policy=no-user-gesture-required --allow-loopback-in-peer-connection --host-resolver-rules=\"MAP * ~NOTFOUND, EXCLUDE 127.0.0.1\"";

const HTML: &[u8] = include_bytes!("../tests/isolation/page/peer.html");
const JS: &[u8] = include_bytes!("../tests/isolation/page/peer.js");

// Each window has its own listeners: for the control frame, then for the plugin's.
#[derive(Clone, Copy)]
struct Ports {
    control: (u16, u16),
    plugin: (u16, u16),
}

const OUT: Ports = Ports {
    control: (34791, 34792),
    plugin: (34793, 34794),
};
const SHIPPED: Ports = Ports {
    control: (34795, 34796),
    plugin: (34797, 34798),
};

type Reached = Arc<Mutex<Vec<String>>>;

impl Ports {
    fn page(self) -> WebviewUrl {
        let ((tcp, udp), (plugin_tcp, plugin_udp)) = (self.control, self.plugin);
        WebviewUrl::App(
            format!("peers.html?tcp={tcp}&udp={udp}&pluginTcp={plugin_tcp}&pluginUdp={plugin_udp}")
                .into(),
        )
    }

    fn heard(self) -> (Reached, Reached) {
        let on = |(tcp, udp): (u16, u16)| {
            listening(&format!("127.0.0.1:{tcp}"), &format!("127.0.0.1:{udp}"))
        };
        (on(self.control), on(self.plugin))
    }
}

type Reports = Arc<Mutex<std::collections::BTreeMap<String, Value>>>;

#[tauri::command]
fn peers_done(
    report: Value,
    window: tauri::WebviewWindow,
    app: AppHandle,
    reports: State<'_, Reports>,
) {
    let mut reports = reports.lock().unwrap();
    reports.insert(window.label().to_owned(), report);
    if reports.len() == 2 {
        app.exit(0);
    }
}

fn said(heard: &Reached, how: &str) -> bool {
    heard.lock().unwrap().iter().any(|one| one.starts_with(how))
}

// The same page in two frames, in an engine let out and in the one Tisty starts. Only the first control may
// get through; it has to, or the silence of the others would prove nothing.
#[test]
fn a_plugins_frame_reaches_no_turn_nor_stun_even_where_another_frame_does() {
    if !asked() {
        eprintln!("a real WebView2 window: set TISTY_ISOLATION_PROBE=1 to run it outside CI");
        return;
    }
    let (out_control, out_plugin) = OUT.heard();
    let (shipped_control, shipped_plugin) = SHIPPED.heard();
    let addons = tempfile::tempdir().unwrap();
    let folder = addons.path().join("packaged");
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join("peer.html"), HTML).unwrap();
    std::fs::write(folder.join("peer.js"), JS).unwrap();
    let live = Live::default();
    assert!(live.open("packaged", folder));

    let (out_home, shipped_home) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let homes = (
        out_home.path().to_path_buf(),
        shipped_home.path().to_path_buf(),
    );
    let reports = Reports::default();
    let context = tauri::generate_context!("tests/isolation/tauri.conf.json");
    let app = tauri::Builder::default()
        .any_thread()
        .plugin(plugin_frame::sealing(&crate::engine::origin(
            context.config(),
        )))
        .manage(reports.clone())
        .register_uri_scheme_protocol(SCHEME, move |_, request| {
            let (body, kind) = match request.uri().path() {
                "/free/peer.html" => (HTML, "text/html"),
                "/free/peer.js" => (JS, "text/javascript"),
                _ => return plugin_frame::serve(&live, &plugin_frame::Shelf::EMPTY, &request),
            };
            tauri::http::Response::builder()
                .header("Content-Type", kind)
                .header("Content-Security-Policy", OPEN)
                .body(body.to_vec())
                .unwrap()
        })
        .invoke_handler(tauri::generate_handler![peers_done])
        .setup(move |app| {
            // An engine's arguments hold for its whole folder, so each window has one of its own.
            crate::engine::window(app, "out", OUT.page())
                .additional_browser_args(LET_OUT)
                .visible(false)
                .data_directory(homes.0)
                .build()?;
            crate::engine::window(app, "shipped", SHIPPED.page())
                .visible(false)
                .data_directory(homes.1)
                .build()?;
            Ok(())
        })
        .build(context)
        .unwrap();

    let (ended, waiting) = std::sync::mpsc::channel::<()>();
    let stopping = app.handle().clone();
    std::thread::spawn(move || {
        if let Err(std::sync::mpsc::RecvTimeoutError::Timeout) =
            waiting.recv_timeout(Duration::from_secs(120))
        {
            stopping.exit(2);
        }
    });
    let code = app.run_return(|_, _| {});
    drop(ended);

    let reports = reports.lock().unwrap().clone();
    let summary = serde_json::to_string_pretty(&serde_json::json!({
        "reports": reports,
        "out": { "control": *out_control.lock().unwrap(), "plugin": *out_plugin.lock().unwrap() },
        "shipped": {
            "control": *shipped_control.lock().unwrap(),
            "plugin": *shipped_plugin.lock().unwrap(),
        },
    }))
    .unwrap();
    eprintln!("{summary}");
    if let Some(out) = std::env::var_os("TISTY_ISOLATION_OUT") {
        std::fs::write(std::path::Path::new(&out).join("webrtc.json"), &summary).unwrap();
    }
    assert_eq!(code, 0, "a window never said it was done: {summary}");

    for window in ["out", "shipped"] {
        let (control, plugin) = (&reports[window]["control"], &reports[window]["plugin"]);
        assert_eq!(control["did"], "tried", "{window}'s control never tried");
        assert_eq!(
            plugin["did"], "absent",
            "{window}'s plugin frame can build a WebRTC peer"
        );
        assert_eq!(plugin["origin"], "null");
    }
    assert!(
        said(&out_control, "tcp") && said(&out_control, "udp"),
        "the control reached no TURN or STUN, so the silence below proves nothing: {summary}"
    );
    for (silent, whose) in [
        (&out_plugin, "a plugin's frame, in an engine let out,"),
        (&shipped_plugin, "a plugin's frame"),
        (
            &shipped_control,
            "a frame with WebRTC, in the engine Tisty starts,",
        ),
    ] {
        assert!(
            silent.lock().unwrap().is_empty(),
            "{whose} reached the network through WebRTC: {summary}"
        );
    }
}
