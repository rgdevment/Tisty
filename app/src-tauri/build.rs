fn main() {
    tisty_flags::emit();
    tisty_locales::emit(&["native"]);
    tauri_build::build()
}
