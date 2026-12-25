#[path = "build/officials.rs"]
mod officials;

use std::path::Path;

use tisty_plugin::bundled::lacking;
use tisty_plugin::package::Package;
use tisty_plugin::published::{self, BROUGHT, PINS};

fn main() {
    let flags = tisty_flags::emit();
    officials_staged(flags.iter().any(|one| one.name == "plugins" && one.on));
    tisty_locales::emit(&["native"]);
    println!("cargo:rustc-env=TISTY_BUILD={}", build_id());
    println!("cargo:rerun-if-env-changed=GITHUB_SHA");
    feed_pq_keys();
    for watched in git_heads() {
        println!("cargo:rerun-if-changed={watched}");
    }
    tauri_build::build()
}

// Before `tauri_build`, which copies what `tauri.conf.json` names, as the bundler does after it.
fn officials_staged(on: bool) {
    let (plugins, into) = (Path::new("../../core-plugins"), Path::new("officials"));
    let brought = match on {
        true => published::brought(Path::new(""))
            .unwrap_or_else(|why| panic!("\nan official could not be taken in: {why}\n")),
        false => Default::default(),
    };
    let ids = officials::staged(plugins, &brought, into, on)
        .unwrap_or_else(|why| panic!("\nthe officials could not be laid down: {why}\n"));
    let lacking = lacking(ids.iter().map(String::as_str));
    assert!(
        !on || lacking.is_empty(),
        "\nthis build would go out without {}\n",
        lacking.join(", ")
    );
    println!("cargo:rerun-if-changed=build/officials.rs");
    println!("cargo:rerun-if-changed={PINS}");
    if !brought.is_empty() {
        println!("cargo:rerun-if-changed={BROUGHT}");
    }
    let prints: Vec<(&str, String)> = ids
        .iter()
        .map(|id| (&**id, print_of(&into.join(id))))
        .collect();
    let said = format!("const PRINTS: Prints<'static> = &{prints:?};\n");
    let out = std::env::var_os("OUT_DIR").expect("cargo says where to write");
    std::fs::write(Path::new(&out).join("officials.rs"), said)
        .unwrap_or_else(|why| panic!("\nthe prints of the officials could not be kept: {why}\n"));
    for id in ids.iter().filter(|id| !brought.contains_key(*id)) {
        println!("cargo:rerun-if-changed=../../core-plugins/{id}/package");
    }
}

fn print_of(laid: &Path) -> String {
    let package = officials::contents(laid)
        .map_err(|why| why.to_string())
        .and_then(|all| Package::from_contents(all).map_err(|why| why.to_string()))
        .unwrap_or_else(|why| panic!("\n{} is no plugin: {why}\n", laid.display()));
    package.print()
}

fn feed_pq_keys() {
    let read = |name: &str| {
        println!("cargo:rerun-if-env-changed={name}");
        std::env::var(name).ok().filter(|one| !one.is_empty())
    };
    let (key, spare) = (read("TISTY_FEED_PQ_KEY"), read("TISTY_FEED_PQ_KEY_SPARE"));
    for one in [&key, &spare].into_iter().flatten() {
        assert!(
            one.starts_with("U0") && one.len() == 56,
            "a feed PQ key has to be a minisign SLH-DSA public key: U0 and 56 characters"
        );
    }
    assert!(
        key.is_none() || key != spare,
        "TISTY_FEED_PQ_KEY and TISTY_FEED_PQ_KEY_SPARE have to differ"
    );
    assert!(
        read("TISTY_FEED_KEY").is_some() == key.is_some(),
        "TISTY_FEED_KEY and TISTY_FEED_PQ_KEY go together, or neither"
    );
}

/// The commit a build came from, so a report points at the very code that wrote it.
fn build_id() -> String {
    if let Ok(sha) = std::env::var("GITHUB_SHA")
        && sha.len() >= 10
    {
        return sha[..10].to_owned();
    }
    git(&["rev-parse", "--short=10", "HEAD"]).unwrap_or_else(|| "unknown".to_owned())
}

fn git(args: &[&str]) -> Option<String> {
    std::process::Command::new("git")
        .args(args)
        .output()
        .ok()
        .filter(|out| out.status.success())
        .map(|out| String::from_utf8_lossy(&out.stdout).trim().to_owned())
        .filter(|said| !said.is_empty())
}

fn git_heads() -> Vec<String> {
    let mut heads: Vec<String> = git(&["rev-parse", "--git-path", "HEAD"])
        .into_iter()
        .collect();
    if let Some(branch) = git(&["symbolic-ref", "-q", "HEAD"])
        && let Some(at) = git(&["rev-parse", "--git-path", &branch])
    {
        heads.push(at);
    }
    heads
}
