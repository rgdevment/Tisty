// WebView2's probe is a test of the library, `lib_isolation.rs`: its window runs on any thread, so libtest can hold it.
pub fn probe() {
    eprintln!(
        "run `cargo test -p tisty-gui a_sandboxed_frame_never_reaches_a_command` with TISTY_ISOLATION_PROBE=1"
    );
}
