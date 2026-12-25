use std::path::Path;

use tisty_plugin::bundled::{ALL_OF_THEM, lacking};
use tisty_plugin::published::{BROUGHT, PINS, pins, prints};

const PUBLISHED: &str = "../../app/src-tauri";

fn main() {
    tisty_flags::emit();
    officials_told();
    println!("cargo::rerun-if-changed=build.rs");
    static_vcruntime::metabuild();
}

fn officials_told() {
    let prints = prints(Path::new(PUBLISHED))
        .unwrap_or_else(|why| panic!("\nthe officials could not be read: {why}\n"));
    let asked = std::env::var(ALL_OF_THEM).ok();
    let lacking = lacking(prints.iter().map(|(id, _)| id.as_str()), asked.as_deref());
    assert!(
        lacking.is_empty(),
        "\nthis build would go out without {}: {PINS} does not fix them\n",
        lacking.join(", ")
    );
    let said = format!("const PRINTS: Prints<'static> = &{prints:?};\n");
    let out = std::env::var_os("OUT_DIR").expect("cargo says where to write");
    std::fs::write(Path::new(&out).join("officials.rs"), said)
        .unwrap_or_else(|why| panic!("\nthe prints of the officials could not be kept: {why}\n"));
    println!("cargo::rerun-if-env-changed={ALL_OF_THEM}");
    println!("cargo::rerun-if-changed={PUBLISHED}/{PINS}");
    if pins(Path::new(PUBLISHED)).is_ok_and(|all| !all.is_empty()) {
        println!("cargo::rerun-if-changed={PUBLISHED}/{BROUGHT}");
    }
}
