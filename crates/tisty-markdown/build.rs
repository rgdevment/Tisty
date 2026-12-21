use std::fmt::Write as _;
use std::path::PathBuf;

// The whole language of the guide is one file per language, `reference/<code>.md`: a new file is a new language.
fn references() {
    let manifest = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap_or_default());
    let folder = manifest.join("reference");
    println!("cargo::rerun-if-changed={}", folder.display());
    let mut codes: Vec<String> = std::fs::read_dir(&folder)
        .unwrap_or_else(|why| panic!("{}: {why}", folder.display()))
        .flatten()
        .filter_map(|one| {
            let path = one.path();
            (path.extension()? == "md").then(|| path.file_stem()?.to_str().map(str::to_string))?
        })
        .collect();
    assert!(
        codes.iter().any(|one| one == "en"),
        "reference/en.md is missing"
    );
    // English first: it is what a language with no guide of its own reads.
    codes.sort_by_key(|one| (one != "en", one.clone()));
    let mut out = String::from("pub static REFERENCES: &[(&str, &str)] = &[\n");
    for code in codes {
        let file = folder.join(format!("{code}.md"));
        let _ = writeln!(
            out,
            "    ({code:?}, include_str!({:?})),",
            file.display().to_string()
        );
    }
    out.push_str("];\n");
    let target = PathBuf::from(std::env::var("OUT_DIR").unwrap_or_default()).join("references.rs");
    std::fs::write(&target, out).unwrap_or_else(|why| panic!("{}: {why}", target.display()));
}

fn main() {
    references();
    tisty_flags::emit();
    tisty_locales::emit(&["markdown"]);
}
