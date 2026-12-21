// It also runs in a clean Windows VM, which has no Visual C++ runtime.
fn main() {
    println!("cargo::rerun-if-changed=build.rs");
    static_vcruntime::metabuild();
}
