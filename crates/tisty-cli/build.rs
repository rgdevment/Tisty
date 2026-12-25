use std::path::Path;

use tisty_plugin::bundled::lacking;
use tisty_plugin::published::{BROUGHT, PINS, pins, prints};

const OFFICIALS: &str = "../../core-plugins";
const PUBLISHED: &str = "../../app/src-tauri";

fn main() {
    let flags = tisty_flags::emit();
    officials_told(flags.iter().any(|one| one.name == "plugins" && one.on));
    println!("cargo::rerun-if-changed=build.rs");
    static_vcruntime::metabuild();
}

fn officials_told(on: bool) {
    let prints = match on {
        true => prints(Path::new(OFFICIALS), Path::new(PUBLISHED))
            .unwrap_or_else(|why| panic!("\nthe officials could not be read: {why}\n")),
        false => Vec::new(),
    };
    let lacking = lacking(prints.iter().map(|(id, _)| id.as_str()));
    assert!(
        !on || lacking.is_empty(),
        "\n`tisty mcp` would not know {}\n",
        lacking.join(", ")
    );
    let said = format!("const PRINTS: Prints<'static> = &{prints:?};\n");
    let out = std::env::var_os("OUT_DIR").expect("cargo says where to write");
    std::fs::write(Path::new(&out).join("officials.rs"), said)
        .unwrap_or_else(|why| panic!("\nthe prints of the officials could not be kept: {why}\n"));
    println!("cargo::rerun-if-changed={OFFICIALS}");
    println!("cargo::rerun-if-changed={PUBLISHED}/{PINS}");
    if on && pins(Path::new(PUBLISHED)).is_ok_and(|all| !all.is_empty()) {
        println!("cargo::rerun-if-changed={PUBLISHED}/{BROUGHT}");
    }
}
