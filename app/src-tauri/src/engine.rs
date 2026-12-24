// WebView2 refuses a window that starts differently from those open, dev builds share the installed app's folder, and nothing shown comes from an address: so one set of arguments, with only the dev port named.
const ENGINE_ARGS: &str = "--disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection --autoplay-policy=no-user-gesture-required --webrtc-ip-handling-policy=disable_non_proxied_udp --host-resolver-rules=\"MAP localhost:1420 localhost:1420, MAP * ~NOTFOUND\"";

// WebView2 lets the named arguments win over WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS, which is how msedgedriver asks for its debugging port.
// Only a debug build, the one the end-to-end tests drive, takes them in, and every window takes the same so none is refused.
fn args() -> String {
    #[cfg(debug_assertions)]
    if let Ok(extra) = std::env::var("WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS") {
        return format!("{ENGINE_ARGS} {extra}");
    }
    ENGINE_ARGS.to_string()
}

// The engine's own keys would open its find bar over the window's buttons, reload the page or print it: Tisty answers Ctrl+F itself.
// Only Windows reads this; editing keys stay the engine's, and a dev build keeps F12 for its tools.
const BROWSER_KEYS: bool = cfg!(debug_assertions);

pub fn cut_off(config: &mut tauri::Config) {
    for window in &mut config.app.windows {
        window.additional_browser_args = Some(args());
        window.browser_accelerator_keys = BROWSER_KEYS;
        // Plugins run in the main window's page, and what is captured reaches them while it is out of sight: WebKit
        // would put a hidden page to sleep. Only macOS reads this.
        #[cfg(tisty_flag = "plugins")]
        if window.label == "main" {
            window.background_throttling =
                Some(tauri::utils::config::BackgroundThrottlingPolicy::Disabled);
        }
    }
}

/// The origin every window of the app's own pages has: the development server's, or where the engine serves `tauri`.
pub fn origin(config: &tauri::Config) -> String {
    origin_when(tauri::is_dev(), config)
}

fn origin_when(dev: bool, config: &tauri::Config) -> String {
    use crate::platform::{Current, PluginFrames};
    match &config.build.dev_url {
        Some(url) if dev => url.origin().ascii_serialization(),
        _ => Current.scheme_origin("tauri"),
    }
}

pub fn window<'a, M: tauri::Manager<tauri::Wry>>(
    manager: &'a M,
    label: impl Into<String>,
    page: tauri::WebviewUrl,
) -> tauri::WebviewWindowBuilder<'a, tauri::Wry, M> {
    tauri::WebviewWindowBuilder::new(manager, label, page)
        .additional_browser_args(&args())
        .browser_accelerator_keys(BROWSER_KEYS)
        .theme(chosen(manager))
}

// Tauri counts any registered scheme as the app itself, so a window that left the app's own pages could reach every command.
pub fn stays_home(url: &url::Url, label: &str, dev: Option<&url::Url>) -> bool {
    use crate::platform::{Current, PluginFrames};
    let home = Home {
        served: &Current.scheme_origin("tauri"),
        frames_ask: Current.frames_ask_the_window(),
    };
    at_home(url, label, dev, home)
}

#[derive(Clone, Copy)]
struct Home<'a> {
    served: &'a str,
    frames_ask: bool,
}

// Where another engine serves the app is no page of Tisty's here, but whatever program listens at that address.
fn serves(served: &str, url: &url::Url) -> bool {
    url::Url::parse(served).is_ok_and(|own| {
        url.scheme() == own.scheme()
            && url.host_str() == own.host_str()
            && url.port() == own.port()
            && url.username().is_empty()
            && url.password().is_none()
    })
}

fn at_home(url: &url::Url, label: &str, dev: Option<&url::Url>, home: Home<'_>) -> bool {
    if serves(home.served, url) {
        return true;
    }
    match url.scheme() {
        "file" => label.starts_with("paper-"),
        "about" => {
            url.as_str() == "about:blank"
                || (home.frames_ask && url.path() == "srcdoc" && url.query().is_none())
        }
        // What the page's own words made, such as the PDF it previews: the address names the page that made it.
        "blob" => {
            let made = Home {
                frames_ask: false,
                ..home
            };
            home.frames_ask
                && url::Url::parse(url.path())
                    .is_ok_and(|made_by| made_by.has_host() && at_home(&made_by, label, dev, made))
        }
        _ => cfg!(debug_assertions) && dev.is_some_and(|dev| dev.origin() == url.origin()),
    }
}

pub fn kept_home<R: tauri::Runtime>() -> tauri::plugin::TauriPlugin<R> {
    tauri::plugin::Builder::new("kept-home")
        .on_navigation(|webview, url| {
            let dev = tauri::Manager::config(webview).build.dev_url.clone();
            stays_home(url, webview.label(), dev.as_ref())
        })
        .build()
}

// Every window's engine shares one colour scheme, and a window born without a theme sets it to the computer's:
// the windows already open would turn to it until the app restarts, so a new one takes the theme they show.
fn chosen<M: tauri::Manager<tauri::Wry>>(manager: &M) -> Option<tauri::Theme> {
    let session = manager.try_state::<std::sync::Mutex<crate::Session>>()?;
    let theme = crate::held(&session).config.theme;
    crate::answers::settings::window_theme(theme)
}

#[cfg(test)]
#[path = "engine_test.rs"]
mod tests;
