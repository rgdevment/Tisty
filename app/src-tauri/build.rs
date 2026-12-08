fn main() {
    tisty_flags::emit();
    tisty_locales::emit(&["native"]);
    println!("cargo:rustc-env=TISTY_BUILD={}", build_id());
    println!("cargo:rerun-if-env-changed=GITHUB_SHA");
    for watched in git_heads() {
        println!("cargo:rerun-if-changed={watched}");
    }
    tauri_build::build()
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
