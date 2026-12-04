fn main() {
    tisty_flags::emit();
    println!("cargo::rerun-if-changed=build.rs");
    static_vcruntime::metabuild();
}
