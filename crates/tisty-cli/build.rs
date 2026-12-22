use std::path::Path;

use tisty_plugin::bundled::prints_under;

const OFFICIALS: &str = "../../core-plugins";

fn main() {
    let flags = tisty_flags::emit();
    officials_told(flags.iter().any(|one| one.name == "plugins" && one.on));
    println!("cargo::rerun-if-changed=build.rs");
    static_vcruntime::metabuild();
}

fn officials_told(on: bool) {
    let prints = match on {
        true => prints_under(Path::new(OFFICIALS))
            .unwrap_or_else(|why| panic!("\nthe officials could not be read: {why}\n")),
        false => Vec::new(),
    };
    let said = format!("const PRINTS: Prints<'static> = &{prints:?};\n");
    let out = std::env::var_os("OUT_DIR").expect("cargo says where to write");
    std::fs::write(Path::new(&out).join("officials.rs"), said)
        .unwrap_or_else(|why| panic!("\nthe prints of the officials could not be kept: {why}\n"));
    println!("cargo::rerun-if-changed={OFFICIALS}");
}
