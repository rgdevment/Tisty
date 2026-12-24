use std::io::Read;
use std::path::Path;
use std::process::ExitCode;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use reqwest::StatusCode;
use reqwest::blocking::Client;
use tisty_plugin::published::{PINS, bring};
use tisty_plugin::trust::Trust;
use tisty_plugin::{compiled, keys};

const HOME: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../app/src-tauri");
const PATIENCE: Duration = Duration::from_secs(60);
const TRIES: u32 = 3;

enum Failed {
    ForGood(String),
    ForNow(String),
}

fn asked(client: &Client, url: &str, most: u64) -> Result<Vec<u8>, Failed> {
    let for_now = |why: reqwest::Error| Failed::ForNow(why.to_string());
    let answer = client.get(url).send().map_err(for_now)?;
    let status = answer.status();
    if !status.is_success() {
        let passing = status.is_server_error() || status == StatusCode::TOO_MANY_REQUESTS;
        let kind = if passing {
            Failed::ForNow
        } else {
            Failed::ForGood
        };
        return Err(kind(format!("it answered {status}")));
    }
    let mut bytes = Vec::new();
    answer
        .take(most + 1)
        .read_to_end(&mut bytes)
        .map_err(|why| Failed::ForNow(why.to_string()))?;
    if bytes.len() as u64 > most {
        return Err(Failed::ForGood(format!("it is over {most} bytes")));
    }
    Ok(bytes)
}

fn downloaded(client: &Client, url: &str, most: u64, pause: Duration) -> Result<Vec<u8>, String> {
    let mut tried = 1;
    loop {
        match asked(client, url, most) {
            Ok(bytes) => return Ok(bytes),
            Err(Failed::ForNow(_)) if tried < TRIES => {
                std::thread::sleep(pause * tried);
                tried += 1;
            }
            Err(Failed::ForNow(why) | Failed::ForGood(why)) => return Err(why),
        }
    }
}

fn brought() -> Result<(), String> {
    let keys = compiled::list()
        .zip(compiled::roots())
        .map(|(list, roots)| keys::opened(list, roots))
        .transpose()
        .map_err(|why| format!("the keys of this Tisty do not hold: {why:?}"))?;
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|why| why.to_string())?
        .as_secs();
    let trust = Trust {
        keys: keys.as_ref(),
        now,
    };
    let client = Client::builder()
        .https_only(true)
        .timeout(PATIENCE)
        .user_agent("tisty-officials")
        .build()
        .map_err(|why| why.to_string())?;
    let pins = bring(Path::new(HOME), trust, |url, most| {
        downloaded(&client, url, most, Duration::from_secs(5))
    })
    .map_err(|why| why.to_string())?;
    if pins.is_empty() {
        println!("{PINS} fixes no official: every one comes from this repository");
    }
    for (id, pin) in &pins {
        println!("{id} {} is here, and its signature holds", pin.version);
    }
    Ok(())
}

fn main() -> ExitCode {
    match brought() {
        Ok(()) => ExitCode::SUCCESS,
        Err(why) => {
            eprintln!("{why}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
#[path = "main_test.rs"]
mod tests;
