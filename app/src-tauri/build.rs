fn main() {
    tisty_locales::emit(&["native"]);
    tauri_build::build()
}
