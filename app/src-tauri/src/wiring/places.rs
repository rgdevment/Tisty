use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Os {
    Windows,
    Macos,
    Linux,
}

/// Where assistants live: this computer, or one of its WSL distros, with how Tisty is reached from there.
#[derive(Debug, Clone)]
pub struct Place {
    pub distro: Option<String>,
    pub os: Os,
    pub home: PathBuf,
    pub config: PathBuf,
    pub dsh: PathBuf,
    pub appdata: Option<PathBuf>,
    pub local: Option<PathBuf>,
    pub bins: Vec<PathBuf>,
    pub command: String,
    pub open: bool,
    pub packaged: bool,
    /// Where the distro mounts Windows drives, `/mnt/` by default; empty on this computer.
    pub mount: String,
    /// Another Copilot home, such as `~/.copilot-work`, that every `~/.copilot` path resolves under.
    pub copilot: Option<CopilotHome>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CopilotHome {
    pub suffix: String,
    pub root: PathBuf,
}

impl Place {
    pub fn with_copilot(&self, home: CopilotHome) -> Self {
        Self {
            copilot: Some(home),
            ..self.clone()
        }
    }

    pub fn shown(&self, at: &Path) -> String {
        match at.strip_prefix(&self.home) {
            Ok(rest) => format!("~/{}", rest.to_string_lossy().replace('\\', "/")),
            Err(_) => at.display().to_string(),
        }
    }

    pub fn here(command: String) -> Option<Self> {
        let os = match () {
            _ if cfg!(windows) => Os::Windows,
            _ if cfg!(target_os = "macos") => Os::Macos,
            _ => Os::Linux,
        };
        let home = var(if os == Os::Windows {
            "USERPROFILE"
        } else {
            "HOME"
        })?;
        let config = var("XDG_CONFIG_HOME").unwrap_or_else(|| home.join(".config"));
        let dsh = dsh_home(&home);
        let mut bins: Vec<PathBuf> = std::env::var_os("PATH")
            .map(|all| std::env::split_paths(&all).collect())
            .unwrap_or_default();
        bins.extend(usual_bins(os, &home));
        Some(Self {
            distro: None,
            os,
            appdata: (os == Os::Windows).then(|| var("APPDATA")).flatten(),
            local: (os == Os::Windows).then(|| var("LOCALAPPDATA")).flatten(),
            home,
            config,
            dsh,
            bins,
            command,
            open: true,
            packaged: tisty_core::paths::from_the_store(),
            mount: String::new(),
            copilot: None,
        })
    }

    pub fn resolve(&self, said: &str) -> Option<PathBuf> {
        if let Some(home) = &self.copilot {
            let rest = match said {
                "~/.copilot" => Some(""),
                _ => said.strip_prefix("~/.copilot/"),
            };
            if let Some(rest) = rest {
                let steps: Vec<&str> = rest.split('/').filter(|one| !one.is_empty()).collect();
                return walked(home.root.clone(), &steps);
            }
        }
        let (base, rest) = if let Some(rest) = said.strip_prefix("~/") {
            (Some(self.home.clone()), rest)
        } else if let Some(rest) = said.strip_prefix("appdata:") {
            (self.appdata.clone(), rest)
        } else if let Some(rest) = said.strip_prefix("localappdata:") {
            (self.local.clone(), rest)
        } else if let Some(rest) = said.strip_prefix("config:") {
            (Some(self.config.clone()), rest)
        } else if let Some(rest) = said.strip_prefix("dshhome:") {
            (Some(self.dsh.clone()), rest)
        } else if let Some(rest) = said.strip_prefix("support:") {
            let base =
                (self.os == Os::Macos).then(|| self.home.join("Library/Application Support"));
            (base, rest)
        } else if let Some(rest) = said.strip_prefix("store:") {
            let (prefix, rest) = rest.split_once(':')?;
            (self.local.as_deref().and_then(|at| store(at, prefix)), rest)
        } else if said.starts_with('/') {
            return (self.os == Os::Macos && self.distro.is_none()).then(|| PathBuf::from(said));
        } else {
            return None;
        };
        let steps: Vec<&str> = rest.split('/').collect();
        walked(base?, &steps)
    }

    // A bare name is looked up on the PATH when the assistant starts it, so there is no file to check.
    pub fn reached(&self, said: &str) -> Option<PathBuf> {
        let said = said.trim();
        let Some(distro) = &self.distro else {
            let at = PathBuf::from(said);
            return at.is_absolute().then_some(at);
        };
        let drive = said
            .strip_prefix(self.mount.trim_end_matches('/'))
            .and_then(|rest| rest.strip_prefix('/'))
            .and_then(|rest| rest.split_once('/'))
            .filter(|(drive, _)| drive.len() == 1);
        if let Some((drive, rest)) = drive {
            let drive = drive.to_ascii_uppercase();
            return Some(PathBuf::from(format!(
                "{drive}:\\{}",
                rest.replace('/', "\\")
            )));
        }
        let rest = said.strip_prefix('/')?;
        Some(
            rest.split('/')
                .fold(distro_root(distro), |at, step| at.join(step)),
        )
    }

    pub fn moved_aside(&self, at: &Path) -> bool {
        self.packaged
            && self.os == Os::Windows
            && self.distro.is_none()
            && [&self.appdata, &self.local]
                .into_iter()
                .flatten()
                .any(|base| at.starts_with(base))
    }

    /// Packaged for the Store with its alias turned off, the bare name it falls back on runs nowhere.
    pub fn alias_off(&self) -> bool {
        self.os == Os::Windows
            && self.distro.is_none()
            && self.packaged
            && !self.command.contains(['/', '\\'])
            && self.on_path(&self.command).is_none()
    }

    pub fn runs(&self, name: &str) -> bool {
        self.on_path(name).is_some()
    }

    pub fn on_path(&self, name: &str) -> Option<PathBuf> {
        let named: &[&str] = match self.os {
            Os::Windows => &[".exe", ".cmd", ".bat", ""],
            _ => &[""],
        };
        self.bins
            .iter()
            .flat_map(|dir| {
                named
                    .iter()
                    .map(move |end| dir.join(format!("{name}{end}")))
            })
            .find(|at| at.is_file())
    }
}

/// An app opened from the Finder gets a bare PATH, without where Homebrew, npm or pipx put a command.
pub fn usual_bins(os: Os, home: &Path) -> Vec<PathBuf> {
    if os == Os::Windows {
        return Vec::new();
    }
    let system: &[&str] = match os {
        Os::Macos => &["/opt/homebrew/bin", "/usr/local/bin"],
        _ => &[],
    };
    let mut found: Vec<PathBuf> = system
        .iter()
        .map(PathBuf::from)
        .chain(
            [
                ".local/bin",
                ".npm-global/bin",
                ".bun/bin",
                ".volta/bin",
                ".cargo/bin",
            ]
            .iter()
            .map(|one| home.join(one)),
        )
        .collect();
    let nvm = home.join(".nvm").join("versions").join("node");
    let versions: Vec<PathBuf> = std::fs::read_dir(nvm)
        .map(|all| all.flatten().map(|one| one.path().join("bin")).collect())
        .unwrap_or_default();
    found.extend(versions);
    found
}

pub(super) fn var(named: &str) -> Option<PathBuf> {
    std::env::var_os(named)
        .filter(|it| !it.is_empty())
        .map(PathBuf::from)
}

fn dsh_home(home: &Path) -> PathBuf {
    dsh_home_of(home, var("DSH_HOME").as_deref())
}

fn dsh_home_of(home: &Path, told: Option<&Path>) -> PathBuf {
    told.filter(|at| at.is_absolute())
        .map(Path::to_path_buf)
        .unwrap_or_else(|| home.join(".dsh"))
}

/// Installed from the Store an app never sees `%APPDATA%`: Windows hands it a private copy under
/// its package, and the settings the person edits are the ones in there.
fn store(local: &Path, named: &str) -> Option<PathBuf> {
    let first = folders_in(&local.join("Packages"), named)
        .into_iter()
        .next()?;
    Some(first.join("LocalCache").join("Roaming"))
}

fn walked(at: PathBuf, steps: &[&str]) -> Option<PathBuf> {
    let Some((step, rest)) = steps.split_first() else {
        return Some(at);
    };
    let Some(named) = step.strip_suffix('*') else {
        return walked(at.join(step), rest);
    };
    let all = folders_in(&at, named);
    all.iter()
        .filter_map(|one| walked(one.clone(), rest))
        .find(|it| it.exists())
        .or_else(|| walked(all.into_iter().next()?, rest))
}

fn folders_in(folder: &Path, named: &str) -> Vec<PathBuf> {
    let named = named.to_lowercase();
    let mut found: Vec<PathBuf> = std::fs::read_dir(folder)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|it| {
            it.file_name()
                .to_string_lossy()
                .to_lowercase()
                .starts_with(&named)
        })
        .map(|it| it.path())
        .filter(|at| at.is_dir())
        .collect();
    found.sort();
    found
}

/// The same Windows file as a WSL distro reaches it: `C:\a\b` under its mount root, `/mnt/c/a/b`.
pub fn from_linux(windows: &str, root: &str) -> Option<String> {
    let (drive, rest) = windows.split_once(":\\")?;
    let drive = drive.to_ascii_lowercase();
    if drive.len() != 1 {
        return None;
    }
    let root = root.trim_end_matches('/');
    Some(format!("{root}/{drive}/{}", rest.replace('\\', "/")))
}

/// What `/etc/wsl.conf` says about where drives are mounted and whether Windows programs may run.
pub fn told_by(conf: &str) -> (String, bool) {
    let mut root = "/mnt/".to_string();
    let mut open = true;
    for (part, key, said) in settings(conf) {
        match (part.as_str(), key.as_str()) {
            ("automount", "root") => root = said,
            ("interop", "enabled") => open = !said.eq_ignore_ascii_case("false"),
            _ => {}
        }
    }
    (root, open)
}

/// `[user] default`, which WSL logs in as before the uid the registry keeps, often root's.
pub fn user_in(conf: &str) -> Option<String> {
    settings(conf)
        .into_iter()
        .find(|(part, key, said)| part == "user" && key == "default" && !said.is_empty())
        .map(|(_, _, said)| said)
}

fn settings(conf: &str) -> Vec<(String, String, String)> {
    let mut part = String::new();
    let mut found = Vec::new();
    for line in conf.lines() {
        let line = line.split('#').next().unwrap_or_default().trim();
        if let Some(named) = line.strip_prefix('[').and_then(|it| it.strip_suffix(']')) {
            part = named.trim().to_ascii_lowercase();
            continue;
        }
        let Some((key, said)) = line.split_once('=') else {
            continue;
        };
        let said = said.trim().trim_matches(['"', '\'']).to_string();
        found.push((part.clone(), key.trim().to_ascii_lowercase(), said));
    }
    found
}

/// The home of the distro's default user, read from its own `/etc/passwd`.
pub fn home_in(passwd: &str, uid: u32) -> Option<String> {
    home_where(passwd, |parts| parts[2] == uid.to_string())
}

pub fn home_of(passwd: &str, user: &str) -> Option<String> {
    home_where(passwd, |parts| parts[0] == user)
}

fn home_where(passwd: &str, wanted: impl Fn(&[&str]) -> bool) -> Option<String> {
    passwd.lines().find_map(|line| {
        let parts: Vec<&str> = line.split(':').collect();
        (parts.len() > 5 && wanted(&parts)).then(|| parts[5].to_string())
    })
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Registered {
    pub name: String,
    pub uid: u32,
    pub id: String,
}

pub fn distros() -> Vec<(String, u32)> {
    registered()
        .into_iter()
        .map(|one| (one.name, one.uid))
        .collect()
}

#[cfg(windows)]
pub fn registered() -> Vec<Registered> {
    use winreg::RegKey;
    use winreg::enums::HKEY_CURRENT_USER;
    let Ok(lxss) = RegKey::predef(HKEY_CURRENT_USER)
        .open_subkey("Software\\Microsoft\\Windows\\CurrentVersion\\Lxss")
    else {
        return Vec::new();
    };
    let mut found: Vec<Registered> = lxss
        .enum_keys()
        .flatten()
        .filter_map(|id| {
            let one = lxss.open_subkey(&id).ok()?;
            let name: String = one.get_value("DistributionName").ok()?;
            let uid: u32 = one.get_value("DefaultUid").unwrap_or(1000);
            Some(Registered { name, uid, id })
        })
        // Docker's own distros run its engine, never a person's assistants.
        .filter(|one| !one.name.starts_with("docker-desktop"))
        .collect();
    found.sort();
    found
}

#[cfg(not(windows))]
pub fn registered() -> Vec<Registered> {
    Vec::new()
}

#[cfg(windows)]
pub fn running() -> Vec<String> {
    use std::os::windows::process::CommandExt;
    let known: Vec<String> = distros().into_iter().map(|(name, _)| name).collect();
    if known.is_empty() {
        return Vec::new();
    }
    let child = std::process::Command::new("wsl.exe")
        .args(["--list", "--running", "--quiet"])
        .creation_flags(0x0800_0000)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::null())
        .spawn();
    child
        .ok()
        .and_then(answered)
        .map_or_else(Vec::new, |said| running_in(&said, &known))
}

// A WSL service that is stuck or updating never answers, and the look goes on without it.
#[cfg(windows)]
fn answered(mut child: std::process::Child) -> Option<Vec<u8>> {
    use std::io::Read;
    let until = std::time::Instant::now() + std::time::Duration::from_secs(5);
    loop {
        match child.try_wait() {
            Ok(Some(_)) => break,
            Ok(None) if std::time::Instant::now() <= until => {
                std::thread::sleep(std::time::Duration::from_millis(25));
            }
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                return None;
            }
        }
    }
    let mut said = Vec::new();
    child.stdout.take()?.read_to_end(&mut said).ok()?;
    Some(said)
}

#[cfg(not(windows))]
pub fn running() -> Vec<String> {
    Vec::new()
}

/// `wsl.exe` answers in UTF-16 and says «none running» in the system's language, so only known names count.
#[cfg(any(windows, test))]
pub fn running_in(raw: &[u8], known: &[String]) -> Vec<String> {
    let bare = raw.strip_prefix(&[0xFF, 0xFE]).unwrap_or(raw);
    let (pairs, odd) = bare.as_chunks::<2>();
    let wide = odd.is_empty() && pairs.iter().all(|pair| pair[1] == 0);
    let said = match wide {
        true => {
            let units: Vec<u16> = pairs.iter().map(|pair| u16::from_le_bytes(*pair)).collect();
            String::from_utf16_lossy(&units)
        }
        false => String::from_utf8_lossy(raw).into_owned(),
    };
    said.lines()
        .map(|line| line.trim_matches(|c: char| c.is_whitespace() || c == '\u{feff}'))
        .filter(|line| known.iter().any(|one| one == line))
        .map(str::to_string)
        .collect()
}

pub fn distro_root(name: &str) -> PathBuf {
    PathBuf::from(format!(r"\\wsl.localhost\{name}"))
}

/// An assistant installed with npm, bun, volta or cargo lives under the home, as on any Linux.
fn distro_bins(root: &Path, home: &Path) -> Vec<PathBuf> {
    ["usr/bin", "usr/local/bin", "bin"]
        .iter()
        .map(|dir| {
            dir.split('/')
                .fold(root.to_path_buf(), |at, step| at.join(step))
        })
        .chain(usual_bins(Os::Linux, home))
        .chain([home.join("bin")])
        .collect()
}

fn read_conf(name: &str) -> (PathBuf, String) {
    let root = distro_root(name);
    let conf = std::fs::read_to_string(root.join("etc").join("wsl.conf")).unwrap_or_default();
    (root, conf)
}

fn read_passwd(root: &Path) -> Option<String> {
    std::fs::read_to_string(root.join("etc").join("passwd")).ok()
}

fn linux_home(passwd: &str, conf: &str, uid: u32) -> Option<String> {
    user_in(conf)
        .and_then(|user| home_of(passwd, &user))
        .or_else(|| home_in(passwd, uid))
}

fn uid_of(passwd: &str, home: &str) -> Option<u32> {
    passwd.lines().find_map(|line| {
        let parts: Vec<&str> = line.split(':').collect();
        (parts.len() > 5 && parts[5] == home).then(|| parts[2].parse().ok())?
    })
}

/// The default user's home as Windows reaches it, from the distro's own `/etc/passwd` and `/etc/wsl.conf`.
pub fn home_under(root: &Path, passwd: &str, conf: &str, uid: u32) -> Option<PathBuf> {
    reached_under(root, &linux_home(passwd, conf, uid)?)
}

fn reached_under(root: &Path, linux_home: &str) -> Option<PathBuf> {
    let steps = linux_home.trim_start_matches('/').split('/');
    let home = steps
        .filter(|step| !step.is_empty())
        .try_fold(root.to_path_buf(), |at, step| {
            (step != "." && step != "..").then(|| at.join(step))
        })?;
    (home != root).then_some(home)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DistroHome {
    pub root: PathBuf,
    pub home: PathBuf,
    pub linux: String,
    pub uid: u32,
}

/// Where Agents may write: never root's home, nor a home on a Windows drive two distros could share.
pub fn agents_home(root: &Path, passwd: &str, conf: &str, uid: u32) -> Option<DistroHome> {
    let linux = linux_home(passwd, conf, uid)?;
    let owner = uid_of(passwd, &linux)?;
    let (mount, _) = told_by(conf);
    let on_a_drive = linux.starts_with(&format!("{}/", mount.trim_end_matches('/')));
    if owner == 0 || on_a_drive {
        return None;
    }
    Some(DistroHome {
        root: root.to_path_buf(),
        home: reached_under(root, &linux)?,
        linux,
        uid: owner,
    })
}

/// Read only when the distro is running or the person clicked: reading its files starts it.
pub fn distro_home(name: &str, uid: u32) -> Option<DistroHome> {
    let (root, conf) = read_conf(name);
    agents_home(&root, &read_passwd(&root)?, &conf, uid)
}

/// Whether the home belongs to the user Tisty writes as there, asked of the distro itself.
#[cfg(windows)]
pub fn owned_by(name: &str, home: &DistroHome) -> bool {
    use std::os::windows::process::CommandExt;
    let child = std::process::Command::new("wsl.exe")
        .args(["-d", name, "--exec", "stat", "-c", "%u", &home.linux])
        .creation_flags(0x0800_0000)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::null())
        .spawn();
    child
        .ok()
        .and_then(answered)
        .and_then(|said| String::from_utf8_lossy(&said).trim().parse::<u32>().ok())
        == Some(home.uid)
}

#[cfg(not(windows))]
pub fn owned_by(_: &str, _: &DistroHome) -> bool {
    false
}

/// A distro as a place: reading its files over `\\wsl.localhost` starts it when it was stopped.
pub fn distro(name: &str, uid: u32, windows_command: &str) -> Option<Place> {
    let (root, conf) = read_conf(name);
    let home = home_under(&root, &read_passwd(&root)?, &conf, uid)?;
    let (mount, open) = told_by(&conf);
    let bins = distro_bins(&root, &home);
    Some(Place {
        distro: Some(name.to_string()),
        os: Os::Linux,
        config: home.join(".config"),
        dsh: home.join(".dsh"),
        appdata: None,
        local: None,
        bins,
        command: from_linux(windows_command, &mount)?,
        home,
        open,
        packaged: false,
        mount,
        copilot: None,
    })
}

#[cfg(test)]
#[path = "places_test.rs"]
mod tests;
