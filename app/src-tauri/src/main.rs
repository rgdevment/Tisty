#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    // First, before the updater or any cloud builds a client: each reads the provider set here.
    let secured = tisty_carrier::tls::secure_connections();
    debug_assert!(secured, "connections must offer the hybrid exchange first");
    if tisty_gui_lib::asked_to_unreach() {
        let _ = tisty_gui_lib::unreach();
        return;
    }
    tisty_gui_lib::run()
}
