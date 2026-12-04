use std::os::windows::process::CommandExt;

use crate::platform::{Current, Distros};
use crate::wiring::places::{DistroHome, Os, Registered};

const DOCKER_ENGINE_ONLY: &str = "docker-desktop";

impl Distros for Current {
    const OS: Os = Os::Windows;

    fn registered(&self) -> Vec<Registered> {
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
            .filter(|one| !one.name.starts_with(DOCKER_ENGINE_ONLY))
            .collect();
        found.sort();
        found
    }

    fn running(&self) -> Vec<String> {
        let known: Vec<String> = self.registered().into_iter().map(|one| one.name).collect();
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

    fn owned_by(&self, name: &str, home: &DistroHome) -> bool {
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
}

// A WSL service that is stuck or updating never answers, and the look goes on without it.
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

/// `wsl.exe` answers in UTF-16 and says «none running» in the system's language, so only known names count.
fn running_in(raw: &[u8], known: &[String]) -> Vec<String> {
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

#[cfg(test)]
#[path = "distros_test.rs"]
mod tests;
