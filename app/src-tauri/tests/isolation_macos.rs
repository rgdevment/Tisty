// WKWebView's isolation probe: AppKit runs a window on the main thread only, which libtest never lends a test.
fn main() {
    if std::env::var_os("TISTY_ISOLATION_PROBE").is_none() {
        eprintln!("a real WKWebView window: set TISTY_ISOLATION_PROBE=1 to run it");
        return;
    }
    tisty_gui_lib::frame_probe::probe();
}
