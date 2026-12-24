use std::collections::BTreeSet;
use std::path::{Component, Path, PathBuf};

use crate::Refusal;
use crate::manifest::hidden_or_reordering;

pub const MOST: usize = 128;
const LONGEST: usize = 240;

// Tisty's table of variables that move an app's own folder, and the literal names a pattern needs past each.
pub const APP_HOMES: &[(&str, usize)] = &[
    ("CLAUDE_CONFIG_DIR", 1),
    ("CODEX_HOME", 1),
    ("COPILOT_HOME", 1),
    ("DSH_HOME", 1),
    ("DSH_AGENTS_HOME", 1),
    ("GEMINI_CLI_HOME", 2),
];

// What says what runs, and what holds a credential: no pattern reaches it, however wide.
pub const DENIED: &[&str] = &[
    "settings.json",
    "settings.local.json",
    "hooks.json",
    "mcp.json",
    ".mcp.json",
    "mcp_config.json",
    "mcp-config.json",
    "claude_desktop_config.json",
    "opencode.json",
    "opencode.jsonc",
    "config.toml",
    "config.json",
    "config.yaml",
    "config.yml",
    ".claude.json",
    "installed_plugins.json",
    "auth.json",
    ".credentials.json",
    "credentials.json",
    "credentials",
    "oauth_creds.json",
    "token.json",
    ".env",
    ".bashrc",
    ".bash_profile",
    ".bash_login",
    ".bash_logout",
    ".profile",
    ".zshrc",
    ".zprofile",
    ".zshenv",
    ".zlogin",
    ".zlogout",
    ".gitconfig",
    "config.fish",
    "profile.ps1",
    "microsoft.powershell_profile.ps1",
    "microsoft.vscode_profile.ps1",
    "config",
    ".gitmodules",
    ".gitattributes",
    ".hgrc",
    ".cshrc",
    ".tcshrc",
    ".kshrc",
    ".mkshrc",
    ".login",
    ".logout",
    ".inputrc",
    ".vimrc",
    ".gvimrc",
    ".ideavimrc",
    ".nvimrc",
    ".exrc",
    ".emacs",
    ".screenrc",
    ".tmux.conf",
    ".xinitrc",
    ".xsession",
    ".xprofile",
    ".xsessionrc",
    ".pythonrc",
    ".pythonstartup",
    ".irbrc",
    ".pryrc",
    ".rprofile",
    ".gdbinit",
    ".lldbinit",
    ".envrc",
    ".wgetrc",
    ".curlrc",
    ".yarnrc",
    ".yarnrc.yml",
    ".pnpmrc",
    ".pre-commit-config.yaml",
    "package.json",
    "tasks.json",
    "launch.json",
    "devcontainer.json",
    "makefile",
    "gnumakefile",
    "justfile",
    ".justfile",
    "rakefile",
    "gemfile",
    "dockerfile",
    "vagrantfile",
    "procfile",
    "crontab",
    "authorized_keys",
    ".netrc",
    ".git-credentials",
    ".npmrc",
    ".pypirc",
    "id_rsa",
    "id_dsa",
    "id_ecdsa",
    "id_ed25519",
    "desktop.ini",
];

pub const DENIED_FOLDERS: &[&str] = &[
    ".ssh",
    ".gnupg",
    ".aws",
    ".azure",
    ".kube",
    ".docker",
    ".password-store",
    "gcloud",
    "hooks",
    ".git",
    ".githooks",
    ".husky",
    ".github",
    ".vscode",
    ".vscode-insiders",
    ".idea",
    ".zed",
    ".devcontainer",
    ".direnv",
    ".cargo",
    "bin",
    "sbin",
    "cron.d",
    "profile.d",
    "conf.d",
    "launchagents",
    "launchdaemons",
    "autostart",
    "systemd",
    "startup",
];

// What a system or another program runs by itself or at a click, told by how its name ends. A script of a skill is one too.
pub const DENIED_ENDINGS: &[&str] = &[
    "sh",
    "bash",
    "zsh",
    "fish",
    "ksh",
    "csh",
    "tcsh",
    "nu",
    "ps1",
    "psm1",
    "psd1",
    "ps1xml",
    "pssc",
    "bat",
    "cmd",
    "com",
    "exe",
    "dll",
    "sys",
    "drv",
    "cpl",
    "scr",
    "msi",
    "msp",
    "mst",
    "msix",
    "msixbundle",
    "appx",
    "appxbundle",
    "appinstaller",
    "application",
    "gadget",
    "vbs",
    "vbe",
    "js",
    "jse",
    "mjs",
    "cjs",
    "jsx",
    "ts",
    "mts",
    "cts",
    "tsx",
    "ws",
    "wsf",
    "wsh",
    "wsc",
    "hta",
    "jar",
    "class",
    "py",
    "pyw",
    "pyc",
    "pyz",
    "pyzw",
    "pth",
    "rb",
    "pl",
    "pm",
    "php",
    "lua",
    "tcl",
    "awk",
    "el",
    "elc",
    "vim",
    "r",
    "command",
    "tool",
    "desktop",
    "app",
    "plist",
    "service",
    "timer",
    "socket",
    "path",
    "mount",
    "lnk",
    "url",
    "webloc",
    "reg",
    "inf",
    "chm",
    "so",
    "dylib",
    "node",
    "wasm",
    "kext",
    "applescript",
    "scpt",
    "scptd",
    "workflow",
    "action",
    "ahk",
    "au3",
    "xll",
    "scf",
    "sct",
    "msc",
    "theme",
    "website",
    "library-ms",
    "searchconnector-ms",
    "settingcontent-ms",
    "code-workspace",
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Base {
    Home,
    Wsl,
    Env(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Step {
    Name(String),
    One,
    Below,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pattern {
    pub base: Base,
    steps: Vec<Step>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Case {
    Kept,
    Folded,
}

pub struct Bases<'a> {
    pub home: Option<&'a Path>,
    pub wsl: &'a [PathBuf],
    pub env: &'a dyn Fn(&str) -> Option<PathBuf>,
    /// Whether a place is in Tisty's own folders, links followed: no pattern reaches them, however wide.
    pub own: &'a dyn Fn(&Path) -> bool,
    pub case: Case,
}

pub fn read(said: &[String]) -> Result<Vec<String>, Refusal> {
    if said.len() > MOST {
        return Err(Refusal::TooManyTargets(MOST));
    }
    let mut seen = BTreeSet::new();
    for one in said {
        if parse(one).is_none() {
            return Err(Refusal::BadTarget(one.clone()));
        }
        if !seen.insert(one.to_lowercase()) {
            return Err(Refusal::BadTarget(one.clone()));
        }
    }
    Ok(said.to_vec())
}

pub fn parse(said: &str) -> Option<Pattern> {
    if said.chars().count() > LONGEST
        || said
            .chars()
            .any(|c| c.is_control() || hidden_or_reordering(c))
    {
        return None;
    }
    let mut parts = said.split('/');
    let base = base(parts.next()?)?;
    let steps = parts.map(step).collect::<Option<Vec<_>>>()?;
    let literal_first = match &base {
        Base::Env(name) => app_home(name)?,
        Base::Home | Base::Wsl => 2,
    };
    let fixed = steps
        .iter()
        .take_while(|one| matches!(one, Step::Name(_)))
        .count();
    let wild = steps.iter().any(|one| !matches!(one, Step::Name(_)));
    let below_last = steps
        .iter()
        .position(|one| *one == Step::Below)
        .is_none_or(|at| at + 1 == steps.len());
    let named_file = match steps.last()? {
        Step::Name(name) => !denied(name, Case::Folded),
        Step::One | Step::Below => true,
    };
    let kept_out = steps
        .iter()
        .any(|one| matches!(one, Step::Name(name) if folder_denied(name, Case::Folded)));
    (!steps.is_empty()
        && below_last
        && named_file
        && !kept_out
        && (!wild || fixed >= literal_first))
        .then_some(Pattern { base, steps })
}

fn base(said: &str) -> Option<Base> {
    match said {
        "{home}" => Some(Base::Home),
        "{wsl}" => Some(Base::Wsl),
        _ => {
            let name = said.strip_prefix("{env:")?.strip_suffix('}')?;
            app_home(name).map(|_| Base::Env(name.to_owned()))
        }
    }
}

fn app_home(name: &str) -> Option<usize> {
    APP_HOMES
        .iter()
        .find(|(one, _)| *one == name)
        .map(|(_, literal_first)| *literal_first)
}

fn step(said: &str) -> Option<Step> {
    match said {
        "*" => Some(Step::One),
        "**" => Some(Step::Below),
        _ => named(said).then(|| Step::Name(said.to_owned())),
    }
}

// A name stays a name on every system: no separator, drive, home shortcut, wildcard, or Windows trailing dot or blank.
fn named(said: &str) -> bool {
    !said.is_empty()
        && said != "."
        && said != ".."
        && !said.ends_with(['.', ' '])
        && !said.contains(['\\', ':', '~', '*', '?', '"', '<', '>', '|', '{', '}'])
}

pub fn denied(name: &str, case: Case) -> bool {
    DENIED.iter().any(|one| barred(one, name, case)) || runs(name)
}

fn runs(name: &str) -> bool {
    name.rsplit_once('.').is_some_and(|(_, end)| {
        DENIED_ENDINGS
            .iter()
            .any(|one| barred(one, end, Case::Folded))
    })
}

pub fn folder_denied(name: &str, case: Case) -> bool {
    DENIED_FOLDERS.iter().any(|one| barred(one, name, case))
}

// macOS takes `ſ` for an `s`, which lower case leaves apart: what is kept out folds wider, and what is let in never does.
fn wide(name: &str) -> String {
    name.to_uppercase().to_lowercase()
}

fn barred(one: &str, name: &str, case: Case) -> bool {
    match case {
        Case::Kept => one == name,
        Case::Folded => one == wide(name),
    }
}

fn same(one: &str, other: &str, case: Case) -> bool {
    match case {
        Case::Kept => one == other,
        Case::Folded => one.to_lowercase() == other.to_lowercase(),
    }
}

// Judged on the path as resolved on disk, never on what a plugin said: the caller resolves links first.
pub fn allows(patterns: &[String], at: &Path, bases: &Bases<'_>) -> bool {
    let Some(name) = at.file_name().and_then(|one| one.to_str()) else {
        return false;
    };
    if denied(name, Case::Folded) || !at.is_absolute() || (bases.own)(at) {
        return false;
    }
    patterns.iter().filter_map(|one| parse(one)).any(|pattern| {
        roots(&pattern.base, bases)
            .iter()
            .any(|root| fits(&pattern.steps, root, at, bases.case))
    })
}

// Where a walk for each pattern starts, beside its root: the names it fixes before any wildcard.
pub fn starts(patterns: &[String], bases: &Bases<'_>) -> Vec<(PathBuf, PathBuf)> {
    patterns
        .iter()
        .filter_map(|one| parse(one))
        .flat_map(|pattern| {
            let fixed: PathBuf = pattern
                .steps
                .iter()
                .map_while(|one| match one {
                    Step::Name(name) => Some(name.as_str()),
                    Step::One | Step::Below => None,
                })
                .collect();
            roots(&pattern.base, bases)
                .into_iter()
                .map(move |root| (root.clone(), root.join(&fixed)))
        })
        .collect()
}

// Whether everything a pattern names on this computer is in Tisty's own folders, so a yes to it would give nothing.
pub fn only_own(pattern: &str, bases: &Bases<'_>) -> bool {
    let starts = starts(&[pattern.to_owned()], bases);
    !starts.is_empty() && starts.iter().all(|(_, at)| (bases.own)(at))
}

// Whether a place is a folder or something in it. The case never sets them apart, as with the names no pattern reaches.
pub fn inside(folder: &Path, at: &Path) -> bool {
    let mut at = at.components();
    folder.components().all(|one| {
        at.next().is_some_and(|other| {
            wide(&one.as_os_str().to_string_lossy()) == wide(&other.as_os_str().to_string_lossy())
        })
    })
}

// Where a pattern points on this computer, its wildcards as written: what the person is shown before saying yes.
// A base this computer does not have points nowhere, so there is nothing to ask about.
pub fn shown(pattern: &str, bases: &Bases<'_>) -> Option<PathBuf> {
    let pattern = parse(pattern)?;
    let [root] = roots(&pattern.base, bases).try_into().ok()?;
    Some(pattern.steps.iter().fold(root, |at, one| match one {
        Step::Name(name) => at.join(name),
        Step::One => at.join("*"),
        Step::Below => at.join("**"),
    }))
}

// Whether a yes to one pattern already reaches everything the other names, so nobody is told a file stays out when it does not.
pub fn covers(one: &str, other: &str, case: Case) -> bool {
    match (parse(one), parse(other)) {
        (Some(one), Some(other)) => one.base == other.base && holds(&one.steps, &other.steps, case),
        _ => false,
    }
}

fn holds(steps: &[Step], other: &[Step], case: Case) -> bool {
    match (steps.split_first(), other.split_first()) {
        (None, None) => true,
        (Some((Step::Below, left)), _) if holds(left, other, case) => true,
        (Some((Step::Below, _)), Some((_, rest))) => holds(steps, rest, case),
        (Some((Step::One, steps)), Some((Step::Name(_) | Step::One, rest))) => {
            holds(steps, rest, case)
        }
        (Some((Step::Name(name), steps)), Some((Step::Name(one), rest))) => {
            same(name, one, case) && holds(steps, rest, case)
        }
        _ => false,
    }
}

// Whether some pattern could still reach a file below this folder, so a walk never enters one it cannot use.
pub fn may_hold(patterns: &[String], dir: &Path, bases: &Bases<'_>) -> bool {
    if (bases.own)(dir) {
        return false;
    }
    patterns.iter().filter_map(|one| parse(one)).any(|pattern| {
        roots(&pattern.base, bases).iter().any(|root| {
            below(root, dir, bases.case).is_some_and(|rest| {
                !rest.iter().any(|one| folder_denied(one, Case::Folded))
                    && leads(&pattern.steps, &rest, bases.case)
            })
        })
    })
}

fn leads(steps: &[Step], rest: &[String], case: Case) -> bool {
    match (steps.split_first(), rest.split_first()) {
        (Some((Step::Below, _)), _) => true,
        (Some(_), None) => true,
        (None, Some(_)) => false,
        (None, None) => false,
        (Some((Step::One, steps)), Some((_, rest))) => leads(steps, rest, case),
        (Some((Step::Name(name), steps)), Some((one, rest))) => {
            same(name, one, case) && leads(steps, rest, case)
        }
    }
}

// A file as a plugin names it: from the base of the first pattern that reaches it, never by its whole path.
pub fn spelled(patterns: &[String], at: &Path, bases: &Bases<'_>) -> Option<String> {
    if !allows(patterns, at, bases) {
        return None;
    }
    patterns
        .iter()
        .filter_map(|one| parse(one))
        .find_map(|pattern| {
            roots(&pattern.base, bases).iter().find_map(|root| {
                fits(&pattern.steps, root, at, bases.case)
                    .then(|| below(root, at, bases.case))
                    .flatten()
                    .map(|rest| format!("{}/{}", spelled_base(&pattern.base), rest.join("/")))
            })
        })
}

fn spelled_base(base: &Base) -> String {
    match base {
        Base::Home => "{home}".to_owned(),
        Base::Wsl => "{wsl}".to_owned(),
        Base::Env(name) => format!("{{env:{name}}}"),
    }
}

// What a plugin named, back to one file on this computer beside its root: names only, never a wildcard.
pub fn unspelled(said: &str, bases: &Bases<'_>) -> Option<(PathBuf, PathBuf)> {
    let pattern = parse(said)?;
    let names = pattern
        .steps
        .iter()
        .map(|one| match one {
            Step::Name(name) => Some(name.as_str()),
            Step::One | Step::Below => None,
        })
        .collect::<Option<Vec<_>>>()?;
    let [root] = roots(&pattern.base, bases).try_into().ok()?;
    let at = names.iter().fold(root.clone(), |at, name| at.join(name));
    Some((root, at))
}

fn roots(base: &Base, bases: &Bases<'_>) -> Vec<PathBuf> {
    let found = match base {
        Base::Home => bases.home.map(Path::to_path_buf).into_iter().collect(),
        Base::Wsl => bases.wsl.to_vec(),
        Base::Env(name) => (bases.env)(name)
            .filter(|root| !too_wide(name, root, bases))
            .into_iter()
            .collect(),
    };
    found.into_iter().filter(|one| one.is_absolute()).collect()
}

// A variable that should name one app's folder but names the home folder, above it or a drive gives nothing.
fn too_wide(name: &str, root: &Path, bases: &Bases<'_>) -> bool {
    app_home(name) == Some(1)
        && (root.parent().is_none()
            || bases
                .home
                .is_some_and(|home| below(root, home, bases.case).is_some()))
}

fn fits(steps: &[Step], root: &Path, at: &Path, case: Case) -> bool {
    let Some(rest) = below(root, at, case) else {
        return false;
    };
    !rest.iter().any(|one| folder_denied(one, Case::Folded)) && matches(steps, &rest, case)
}

fn below(root: &Path, at: &Path, case: Case) -> Option<Vec<String>> {
    let mut root = root.components();
    let mut at = at.components();
    for one in root.by_ref() {
        let other = at.next()?;
        if !same(
            &one.as_os_str().to_string_lossy(),
            &other.as_os_str().to_string_lossy(),
            case,
        ) {
            return None;
        }
    }
    at.map(|one| match one {
        Component::Normal(name) => name.to_str().map(str::to_owned),
        _ => None,
    })
    .collect()
}

fn matches(steps: &[Step], rest: &[String], case: Case) -> bool {
    match (steps.split_first(), rest.split_first()) {
        (None, None) => true,
        (Some((Step::Below, _)), _) => !rest.is_empty(),
        (Some((Step::One, steps)), Some((_, rest))) => matches(steps, rest, case),
        (Some((Step::Name(name), steps)), Some((one, rest))) => {
            same(name, one, case) && matches(steps, rest, case)
        }
        _ => false,
    }
}

#[cfg(test)]
#[path = "targets_test.rs"]
mod tests;
