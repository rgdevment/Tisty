use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

const SAID_AT_MOST: usize = 64 * 1024;
const POLL: Duration = Duration::from_millis(20);
const SAID_AFTER: Duration = Duration::from_secs(1);
pub const BLOCKS: i32 = 2;
pub const EVENT_VAR: &str = "TISTY_HOOK_EVENT";
pub const AGENT_VAR: &str = "TISTY_HOOK_AGENT";
const TIMED_OUT_IN_LINUX: i32 = 124;
const NOT_FOUND_IN_LINUX: i32 = 127;
const NONE_IN_LINUX: &str = "tisty: nothing in this distro runs";
const IN_LINUX: &str = "p=$1; shift; command -v \"$p\" >/dev/null 2>&1 || { echo \"tisty: nothing in this distro runs $p\" >&2; exit 127; }; exec timeout -k 1 \"$@\"";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ran {
    pub code: Option<i32>,
    pub said: String,
    pub timed_out: bool,
    pub took: Duration,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NotRun {
    NoInterpreter(&'static str),
    Io(String),
}

pub struct Asked<'a> {
    pub name: &'a str,
    pub script: &'a [u8],
    pub scratch: &'a Path,
    pub heard: Vec<u8>,
    pub event: &'a str,
    pub agent: &'a str,
    pub timeout: Duration,
    pub linux: Option<Linux<'a>>,
}

pub struct Linux<'a> {
    pub distro: &'a str,
    pub folder: &'a str,
}

impl Ran {
    pub fn blocks(&self) -> bool {
        self.code == Some(BLOCKS) && !self.timed_out
    }
}

pub fn run(asked: Asked) -> Result<Ran, NotRun> {
    let ext = super::extension(asked.name).ok_or(NotRun::NoInterpreter("none"))?;
    let file = format!("{}-{}", ulid::Ulid::generate(), asked.name);
    let (command, bytes) = match &asked.linux {
        None => (
            here_command(ext, &asked.scratch.join(&file), &asked)?,
            asked.script.to_vec(),
        ),
        Some(linux) => (
            linux_command(ext, linux, &file, &asked)?,
            super::for_linux(asked.script.to_vec()),
        ),
    };
    std::fs::create_dir_all(asked.scratch).map_err(|e| NotRun::Io(e.to_string()))?;
    let copy = asked.scratch.join(&file);
    std::fs::write(&copy, bytes).map_err(|e| NotRun::Io(e.to_string()))?;
    let ran = started(command, &asked);
    let _ = std::fs::remove_file(&copy);
    let ran = ran?;
    match &asked.linux {
        Some(_) => in_linux(ran, ext, asked.timeout),
        None => Ok(ran),
    }
}

fn here_command(ext: &str, copy: &Path, asked: &Asked) -> Result<Command, NotRun> {
    let (program, args) = interpreter(ext)?;
    let mut command = Command::new(program);
    command
        .args(args)
        .arg(copy)
        .env(EVENT_VAR, asked.event)
        .env(AGENT_VAR, asked.agent);
    Ok(command)
}

fn linux_command(ext: &str, linux: &Linux, file: &str, asked: &Asked) -> Result<Command, NotRun> {
    let wsl = wsl().ok_or(NotRun::NoInterpreter(ext_word(ext)))?;
    let (program, args) = linux_interpreter(ext).ok_or(NotRun::NoInterpreter(ext_word(ext)))?;
    let seconds = asked.timeout.as_secs().max(1).to_string();
    let mut command = Command::new(wsl);
    command
        .args(["-d", linux.distro, "--exec", "/usr/bin/env"])
        .arg(format!("{EVENT_VAR}={}", asked.event))
        .arg(format!("{AGENT_VAR}={}", asked.agent))
        .args(["/bin/sh", "-c", IN_LINUX, "sh", program, &seconds, program])
        .args(args)
        .arg(format!("{}/{file}", linux.folder.trim_end_matches('/')));
    Ok(command)
}

fn in_linux(mut ran: Ran, ext: &str, timeout: Duration) -> Result<Ran, NotRun> {
    if ran.code == Some(NOT_FOUND_IN_LINUX) && ran.said.starts_with(NONE_IN_LINUX) {
        return Err(NotRun::NoInterpreter(ext_word(ext)));
    }
    ran.timed_out |= ran.code == Some(TIMED_OUT_IN_LINUX) && ran.took >= timeout;
    Ok(ran)
}

fn linux_interpreter(ext: &str) -> Option<(&'static str, &'static [&'static str])> {
    match ext {
        "sh" => Some(("bash", &[])),
        "py" => Some(("python3", &[])),
        "js" => Some(("node", &[])),
        "ps1" => Some(("pwsh", &["-NoProfile", "-NonInteractive", "-File"])),
        _ => None,
    }
}

fn started(mut command: Command, asked: &Asked) -> Result<Ran, NotRun> {
    command
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::piped());
    alone(&mut command);
    let began = Instant::now();
    let mut child = command.spawn().map_err(|e| NotRun::Io(e.to_string()))?;
    if let Some(mut into) = child.stdin.take() {
        let heard = asked.heard.clone();
        std::thread::spawn(move || {
            let _ = into.write_all(&heard);
        });
    }
    let kept = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let (tell, ended) = std::sync::mpsc::channel::<()>();
    if let Some(from) = child.stderr.take() {
        let into = std::sync::Arc::clone(&kept);
        std::thread::spawn(move || {
            let mut from = from.take(SAID_AT_MOST as u64);
            let mut chunk = [0u8; 4096];
            while let Ok(read @ 1..) = from.read(&mut chunk) {
                if let Ok(mut said) = into.lock() {
                    said.extend_from_slice(&chunk[..read]);
                }
            }
            let _ = tell.send(());
        });
    }
    let mut timed_out = false;
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break Some(status),
            Ok(None) if began.elapsed() >= asked.timeout => {
                timed_out = true;
                felled(&mut child);
                break child.wait().ok();
            }
            Ok(None) => std::thread::sleep(POLL),
            Err(_) => break None,
        }
    };
    // Something the script left running may hold its stderr open: what came within a second is enough.
    let _ = ended.recv_timeout(SAID_AFTER);
    let said = kept.lock().map(|said| said.clone()).unwrap_or_default();
    Ok(Ran {
        code: status.and_then(|it| it.code()),
        said: String::from_utf8_lossy(&said).trim().to_string(),
        timed_out,
        took: began.elapsed(),
    })
}

#[cfg(windows)]
fn alone(command: &mut Command) {
    std::os::windows::process::CommandExt::creation_flags(command, 0x0800_0000);
}

#[cfg(unix)]
fn alone(command: &mut Command) {
    std::os::unix::process::CommandExt::process_group(command, 0);
}

#[cfg(windows)]
fn felled(child: &mut std::process::Child) {
    if let Some(system) = system32() {
        let _ = Command::new(system.join("taskkill.exe"))
            .args(["/T", "/F", "/PID", &child.id().to_string()])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
    }
    let _ = child.kill();
}

// The shell's own kill, as POSIX writes it, reads `-- -pgid` as the whole group on Linux and macOS alike.
#[cfg(unix)]
fn felled(child: &mut std::process::Child) {
    let _ = Command::new("/bin/sh")
        .args([
            "-c",
            "kill -s KILL -- \"-$1\"",
            "sh",
            &child.id().to_string(),
        ])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
    let _ = child.kill();
}

pub fn interpreter(ext: &str) -> Result<(PathBuf, Vec<String>), NotRun> {
    let words = |all: &[&str]| all.iter().map(|one| (*one).to_string()).collect();
    match ext {
        "ps1" => powershell().map(|at| {
            let mut args: Vec<String> = words(&["-NoProfile", "-NonInteractive"]);
            if cfg!(windows) {
                args.extend(words(&["-ExecutionPolicy", "Bypass"]));
            }
            args.push("-File".to_string());
            (at, args)
        }),
        "sh" => bash().map(|at| (at, Vec::new())),
        "py" => python(),
        "js" => on_path("node").map(|at| (at, Vec::new())),
        _ => None,
    }
    .ok_or(NotRun::NoInterpreter(ext_word(ext)))
}

fn ext_word(ext: &str) -> &'static str {
    super::EXTENSIONS
        .into_iter()
        .find(|one| *one == ext)
        .unwrap_or("none")
}

#[cfg(windows)]
fn system32() -> Option<PathBuf> {
    let root = std::env::var_os("SystemRoot")?;
    Some(PathBuf::from(root).join("System32"))
}

#[cfg(windows)]
fn powershell() -> Option<PathBuf> {
    let at = system32()?.join("WindowsPowerShell/v1.0/powershell.exe");
    at.is_file().then_some(at)
}

#[cfg(windows)]
fn wsl() -> Option<PathBuf> {
    let at = system32()?.join("wsl.exe");
    at.is_file().then_some(at)
}

#[cfg(not(windows))]
fn wsl() -> Option<PathBuf> {
    None
}

#[cfg(not(windows))]
fn powershell() -> Option<PathBuf> {
    on_path("pwsh")
}

// WSL's bash.exe in System32 runs in another world, so on Windows only Git's own bash is taken.
#[cfg(windows)]
fn bash() -> Option<PathBuf> {
    let beside_git = on_path("git").and_then(|git| {
        git.ancestors()
            .skip(1)
            .take(3)
            .map(|root| root.join("bin").join("bash.exe"))
            .find(|at| at.is_file())
    });
    let installed = std::env::var_os("ProgramFiles")
        .map(|at| PathBuf::from(at).join("Git").join("bin").join("bash.exe"));
    [beside_git, installed]
        .into_iter()
        .flatten()
        .find(|at| at.is_file())
}

#[cfg(not(windows))]
fn bash() -> Option<PathBuf> {
    on_path("bash")
}

#[cfg(windows)]
fn python() -> Option<(PathBuf, Vec<String>)> {
    if let Some(launcher) = on_path("py") {
        return Some((launcher, vec!["-3".to_string()]));
    }
    on_path("python")
        .filter(|at| !at.to_string_lossy().to_lowercase().contains("windowsapps"))
        .map(|at| (at, Vec::new()))
}

#[cfg(not(windows))]
fn python() -> Option<(PathBuf, Vec<String>)> {
    on_path("python3").map(|at| (at, Vec::new()))
}

pub fn on_path(program: &str) -> Option<PathBuf> {
    let file = match cfg!(windows) {
        true => format!("{program}.exe"),
        false => program.to_string(),
    };
    std::env::split_paths(&std::env::var_os("PATH")?)
        .filter(|dir| dir.is_absolute())
        .map(|dir| dir.join(&file))
        .find(|at| at.is_file())
}

#[cfg(test)]
#[path = "hook_run_test.rs"]
mod tests;
