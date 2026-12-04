fn main() {
    tisty_flags::emit();
    tisty_locales::emit(&["core", "cli", "guide", "markdown", "spoken"]);
}
