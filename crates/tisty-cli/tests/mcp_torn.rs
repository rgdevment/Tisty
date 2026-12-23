// A history a power cut or a stray hand left damaged: what the assistant's door says, and what it keeps.
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use serde_json::{Value, json};
use tempfile::TempDir;

use crate::person;

struct Served {
    home: TempDir,
}

impl Served {
    fn new() -> Self {
        let served = Self {
            home: tempfile::tempdir().unwrap(),
        };
        served.person().begins("algo mio");
        served.person().lets_the_agent_in();
        served
    }

    fn person(&self) -> person::Person {
        person::Person::at(self.home.path())
    }

    fn paths(&self) -> tisty_core::Paths {
        let root = self.home.path();
        tisty_core::Paths::new(root.join("data"), root.join("config"))
    }

    /// The machine's own log, the one the window writes.
    fn log(&self) -> PathBuf {
        let paths = self.paths();
        let config = tisty_core::Config::load_or_init(&paths).unwrap();
        paths.store().join(config.device_id.0).join("active.tisty")
    }

    fn call(&self, name: &str, args: Value) -> Value {
        let root = self.home.path();
        let mut child = Command::new(env!("CARGO_BIN_EXE_tisty"))
            .arg("mcp")
            .env("TISTY_DATA", root.join("data"))
            .env("TISTY_CONFIG", root.join("config"))
            .env("TISTY_CACHE", root.join("cache"))
            .env("TZ", "America/Santiago")
            .env("NO_COLOR", "1")
            .env("LANG", "en_US.UTF-8")
            .env_remove("LC_ALL")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
        {
            let mut pipe = child.stdin.take().unwrap();
            let asked = json!({
                "jsonrpc": "2.0", "id": 1, "method": "tools/call",
                "params": { "name": name, "arguments": args },
            });
            writeln!(pipe, "{asked}").unwrap();
        }
        let out = child.wait_with_output().unwrap();
        let line = String::from_utf8_lossy(&out.stdout)
            .lines()
            .find(|one| !one.trim().is_empty())
            .map(str::to_owned)
            .expect("an answer");
        serde_json::from_str(&line).unwrap()
    }

    fn search(&self) -> Value {
        self.call("workspace_search", json!({ "query": "algo" }))
    }

    fn agent_log(&self) -> PathBuf {
        let paths = self.paths();
        let config = tisty_core::Config::load_or_init(&paths).unwrap();
        paths
            .store()
            .join(config.agent_id.unwrap().0)
            .join("active.tisty")
    }

    fn cut(&self, bytes: u64) {
        cut(&self.log(), bytes);
    }
}

fn cut(log: &Path, bytes: u64) {
    let weighs = std::fs::metadata(log).unwrap().len();
    std::fs::OpenOptions::new()
        .write(true)
        .open(log)
        .unwrap()
        .set_len(weighs - bytes)
        .unwrap();
}

fn text(said: &Value) -> String {
    said["result"]["content"][0]["text"]
        .as_str()
        .unwrap_or_default()
        .to_owned()
}

fn failed(said: &Value) -> bool {
    said["result"]["isError"] == true
}

fn shows_no_path(said: &str, home: &Path) {
    assert!(!said.contains("active.tisty"), "{said}");
    assert!(!said.contains(&home.display().to_string()), "{said}");
    assert!(!said.contains(":\\"), "{said}");
}

const ASIDE: &str = "cut short";

fn all_text(said: &Value) -> String {
    said["result"]["content"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|one| one["text"].as_str())
        .collect::<Vec<_>>()
        .join(
            "
",
        )
}

#[test]
fn a_healthy_history_reads_whole_and_says_nothing_of_cuts() {
    let served = Served::new();
    served.person().captures("algo mas");
    served.call(
        "task_create",
        json!({ "for": "agent", "title": "algo del agente" }),
    );

    let said = served.search();

    assert!(!failed(&said), "{said}");
    let told = all_text(&said);
    for title in ["algo mio", "algo mas", "algo del agente"] {
        assert!(told.contains(title), "{title} went missing: {said}");
    }
    assert!(!told.contains(ASIDE), "{said}");
    assert!(!served.log().with_extension("torn").exists());
}

#[test]
fn a_torn_tail_is_set_aside_said_once_and_the_door_keeps_working() {
    let served = Served::new();
    served.person().captures("algo cortado");
    served.cut(10);

    let first = served.search();
    let again = served.search();

    assert!(!failed(&first), "{first}");
    assert!(all_text(&first).contains("algo mio"), "{first}");
    assert!(all_text(&first).contains(ASIDE), "{first}");
    assert!(!all_text(&again).contains(ASIDE), "said twice: {again}");
    assert!(served.log().with_extension("torn").is_file());
    shows_no_path(&all_text(&first), served.home.path());
}

#[test]
fn half_an_event_at_the_end_is_set_aside_and_only_that_event_is_lost() {
    let served = Served::new();
    let mut log = std::fs::OpenOptions::new()
        .append(true)
        .open(served.log())
        .unwrap();
    log.write_all(br#"{"v":17,"ts":"2026-12-10T05:00:00Z","by":"dev_x","op":"task.ad"#)
        .unwrap();
    drop(log);

    let said = served.search();

    assert!(!failed(&said), "{said}");
    assert!(all_text(&said).contains("algo mio"), "{said}");
    assert!(all_text(&said).contains(ASIDE), "{said}");
    let aside = std::fs::read_to_string(served.log().with_extension("torn")).unwrap();
    assert!(aside.contains("task.ad"), "{aside}");
}

#[test]
fn a_torn_tail_in_the_agents_own_log_is_set_aside_too() {
    let served = Served::new();
    served.call(
        "task_create",
        json!({ "for": "agent", "title": "algo del agente" }),
    );
    served.call(
        "task_create",
        json!({ "for": "agent", "title": "otro del agente" }),
    );
    cut(&served.agent_log(), 10);

    let said = served.search();

    assert!(!failed(&said), "{said}");
    assert!(all_text(&said).contains("algo mio"), "{said}");
}

#[test]
fn what_is_written_after_a_torn_tail_reads_back_with_the_rest() {
    let served = Served::new();
    served.person().captures("algo cortado");
    served.cut(10);

    let wrote = served.call(
        "task_create",
        json!({ "for": "agent", "title": "algo nuevo" }),
    );
    assert!(!failed(&wrote), "{wrote}");
    let said = served.search();

    let told = all_text(&said);
    assert!(
        told.contains("algo mio") && told.contains("algo nuevo"),
        "{said}"
    );
}

fn damaged(served: &Served, broken: &[u8]) {
    let log = served.log();
    std::fs::write(&log, broken).unwrap();

    let said = served.search();

    assert!(failed(&said), "{said}");
    let told = text(&said);
    assert!(told.contains("damaged"), "{said}");
    assert!(told.contains("left exactly as it is"), "{said}");
    shows_no_path(&told, served.home.path());
    assert_eq!(
        std::fs::read(&log).unwrap(),
        broken,
        "the damaged file was touched"
    );
    assert!(!log.with_extension("torn").exists());
}

#[test]
fn zeros_over_the_start_of_the_history_are_said_and_left_alone() {
    let served = Served::new();
    let mut broken = std::fs::read(served.log()).unwrap();
    broken[..16].fill(0);
    damaged(&served, &broken);
}

#[test]
fn a_broken_line_in_the_middle_is_said_and_left_alone() {
    let served = Served::new();
    served.person().captures("algo despues");
    let whole = std::fs::read_to_string(served.log()).unwrap();
    let mut lines: Vec<&str> = whole.lines().collect();
    let middle = lines.len() / 2;
    lines.insert(middle, "esto no es un evento");
    damaged(
        &served,
        format!(
            "{}
",
            lines.join(
                "
"
            )
        )
        .as_bytes(),
    );
}

#[test]
fn bytes_that_are_not_text_in_the_middle_are_said_and_left_alone() {
    let served = Served::new();
    served.person().captures("algo despues");
    let whole = std::fs::read(served.log()).unwrap();
    let cut = whole.iter().position(|one| *one == b'\n').unwrap() + 1;
    let mut broken = whole[..cut].to_vec();
    broken.extend_from_slice(&[0xff, 0xfe, 0x00, 0x9c, b'\n']);
    broken.extend_from_slice(&whole[cut..]);
    damaged(&served, &broken);
}

#[test]
fn an_emptied_history_says_it_was_lost_rather_than_that_no_agent_is_here() {
    let served = Served::new();
    std::fs::write(served.log(), b"").unwrap();

    let said = served.search();

    assert!(failed(&said), "{said}");
    let told = text(&said);
    assert!(told.contains("was lost"), "{said}");
    assert!(!told.contains("no agent is registered"), "{said}");
    shows_no_path(&told, served.home.path());
}

#[test]
fn a_history_of_nothing_but_zeros_is_set_aside_and_said_lost() {
    let served = Served::new();
    let weighs = std::fs::metadata(served.log()).unwrap().len() as usize;
    std::fs::write(served.log(), vec![0u8; weighs]).unwrap();

    let said = served.search();

    assert!(failed(&said), "{said}");
    assert!(text(&said).contains("was lost"), "{said}");
    assert!(served.log().with_extension("torn").is_file());
}

#[test]
fn an_emptied_agent_log_says_it_was_lost_rather_than_that_no_agent_is_here() {
    let served = Served::new();
    std::fs::write(served.agent_log(), b"").unwrap();

    let said = served.search();

    assert!(failed(&said), "{said}");
    let told = text(&said);
    assert!(told.contains("was lost"), "{said}");
    assert!(!told.contains("no agent is registered"), "{said}");
}
