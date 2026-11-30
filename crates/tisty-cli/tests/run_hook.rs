use std::io::Write;
use std::process::{Command, Output, Stdio};

use serde_json::{Value, json};
use tempfile::TempDir;
use tisty_core::agents::{self, Event, Ledger, Tools, Trigger, hook_doc};

mod person;

const AGENTS: [&str; 10] = [
    "claude-code",
    "codex",
    "cursor",
    "copilot",
    "antigravity",
    "gemini-cli",
    "qwen",
    "factory",
    "opencode",
    "devin",
];

fn name() -> &'static str {
    match cfg!(windows) {
        true => "guard.ps1",
        false => "guard.sh",
    }
}

fn denying() -> &'static str {
    match cfg!(windows) {
        true => "[Console]::Error.WriteLine('no rm here'); exit 2\n",
        false => "echo 'no rm here' >&2\nexit 2\n",
    }
}

fn passing() -> &'static str {
    "exit 0\n"
}

fn sleeping() -> &'static str {
    match cfg!(windows) {
        true => "Start-Sleep -Seconds 10; exit 2\n",
        false => "sleep 10\nexit 2\n",
    }
}

fn warm_interpreter(dir: &std::path::Path) {
    let ext = name().rsplit('.').next().unwrap();
    let Ok((at, args)) = tisty_core::agents::hook_run::interpreter(ext) else {
        panic!("no interpreter for {ext}");
    };
    let script = dir.join(format!("warm.{ext}"));
    std::fs::write(&script, passing()).unwrap();
    let out = Command::new(at)
        .args(args)
        .arg(&script)
        .stdin(Stdio::null())
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "warming the interpreter failed: {out:?}"
    );
}

struct Home {
    home: TempDir,
}

impl Home {
    fn new() -> Self {
        let home = Self {
            home: tempfile::tempdir().unwrap(),
        };
        warm_interpreter(home.home.path());
        home.person().begins("algo mio");
        home.person().lets_the_agent_in();
        home
    }

    fn person(&self) -> person::Person {
        person::Person::at(self.home.path())
    }

    fn data(&self) -> std::path::PathBuf {
        self.home.path().join("data")
    }

    fn registers(&self, script: &str, event: Event, agents: &[&str], timeout: u32) {
        self.registers_as(name(), script, event, agents, timeout);
    }

    fn registers_as(&self, file: &str, script: &str, event: Event, agents: &[&str], timeout: u32) {
        let trigger = Trigger {
            event,
            tools: match event.on_tools() {
                true => Tools::Shell,
                false => Tools::Any,
            },
            timeout,
            agents: agents.iter().map(|one| (*one).to_string()).collect(),
        };
        let body = hook_doc(file, None, &trigger, script).unwrap();
        let (yes, bytes) = agents::yes_of(&body).unwrap();
        agents::keep_script(&self.data(), &yes, &bytes).unwrap();
        let here = tisty_core::machine::here().unwrap();
        let mut ledger = Ledger::open(&self.data(), &here);
        ledger.register_hook(file, yes);
        ledger.keep(&self.data()).unwrap();
    }

    fn changes_the_script(&self, script: &str) {
        std::fs::write(agents::script_at(&self.data(), name()), script).unwrap();
    }

    fn run(&self, args: &[&str], heard: &str) -> Output {
        self.run_as(args, heard, false)
    }

    fn run_as(&self, args: &[&str], heard: &str, in_devin: bool) -> Output {
        let root = self.home.path();
        let mut command = Command::new(env!("CARGO_BIN_EXE_tisty"));
        command
            .args(args)
            .env("TISTY_DATA", root.join("data"))
            .env("TISTY_CONFIG", root.join("config"))
            .env("TISTY_CACHE", root.join("cache"))
            .env("TZ", "America/Santiago")
            .env("LANG", "en_US.UTF-8")
            .env_remove("LC_ALL");
        match in_devin {
            true => command.env("DEVIN_PROJECT_DIR", root),
            false => command.env_remove("DEVIN_PROJECT_DIR"),
        };
        let mut child = command
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        match child.stdin.take().unwrap().write_all(heard.as_bytes()) {
            Ok(()) => {}
            Err(error) if error.kind() == std::io::ErrorKind::BrokenPipe => {}
            Err(error) => panic!("writing the hook input failed: {error}"),
        }
        child.wait_with_output().unwrap()
    }

    fn hook(&self, agent: &str) -> Output {
        self.hook_named(name(), agent, "{}")
    }

    fn hook_named(&self, hook: &str, agent: &str, heard: &str) -> Output {
        self.run(&["run-hook", "--name", hook, "--agent", agent], heard)
    }
}

fn silent(out: &Output) -> String {
    assert!(out.status.success(), "{out:?}");
    assert!(
        out.stdout.is_empty(),
        "{}",
        String::from_utf8_lossy(&out.stdout)
    );
    String::from_utf8_lossy(&out.stderr).to_string()
}

fn spoke(out: &Output) {
    assert!(!out.stdout.is_empty(), "{out:?}");
}

fn denied(out: &Output) -> Value {
    assert!(out.status.success(), "{out:?}");
    serde_json::from_slice(&out.stdout)
        .unwrap_or_else(|error| panic!("no JSON on stdout ({error}): {out:?}"))
}

#[test]
fn a_registered_script_that_exits_two_before_a_tool_is_denied_in_each_agents_own_words() {
    let home = Home::new();
    home.registers(denying(), Event::BeforeTool, &AGENTS, 30);
    let said = |agent| denied(&home.hook(agent));
    for agent in ["claude-code", "codex", "qwen", "factory"] {
        let out = said(agent);
        assert_eq!(out["hookSpecificOutput"]["permissionDecision"], "deny");
        assert_eq!(
            out["hookSpecificOutput"]["permissionDecisionReason"],
            "no rm here"
        );
    }
    assert_eq!(
        said("cursor"),
        json!({ "permission": "deny", "agent_message": "no rm here" })
    );
    for agent in ["antigravity", "gemini-cli"] {
        assert_eq!(
            said(agent),
            json!({ "decision": "deny", "reason": "no rm here" })
        );
    }
    assert_eq!(
        said("copilot"),
        json!({ "permissionDecision": "deny", "permissionDecisionReason": "no rm here" })
    );
    assert_eq!(said("opencode"), json!({ "deny": "no rm here" }));
    assert_eq!(
        said("devin"),
        json!({ "decision": "block", "reason": "no rm here" })
    );
}

#[test]
fn a_script_that_exits_zero_says_nothing() {
    let home = Home::new();
    home.registers(passing(), Event::BeforeTool, &AGENTS, 30);
    let agents: &[&str] = match cfg!(windows) {
        true => &["claude-code", "copilot"],
        false => &AGENTS,
    };
    for agent in agents {
        assert_eq!(silent(&home.hook(agent)), "", "{agent}");
    }
}

#[test]
fn a_script_changed_after_it_was_registered_does_not_run_and_says_so() {
    let home = Home::new();
    home.registers(denying(), Event::BeforeTool, &AGENTS, 30);
    home.changes_the_script(passing());
    let said = silent(&home.hook("codex"));
    assert!(said.contains("changed since you registered it"), "{said}");
    home.changes_the_script("[Console]::Error.WriteLine('different'); exit 2\n");
    let said = silent(&home.hook("codex"));
    assert!(said.contains("changed since you registered it"), "{said}");
}

#[test]
fn a_script_that_vanished_does_not_run_and_says_so() {
    let home = Home::new();
    home.registers(denying(), Event::BeforeTool, &AGENTS, 30);
    std::fs::remove_file(agents::script_at(&home.data(), name())).unwrap();
    let said = silent(&home.hook("codex"));
    assert!(said.contains("changed since you registered it"), "{said}");
}

#[test]
fn with_the_door_closed_nothing_runs() {
    let home = Home::new();
    home.registers(denying(), Event::BeforeTool, &AGENTS, 30);
    spoke(&home.hook("codex"));
    home.person().shuts_the_agent_out();
    assert_eq!(silent(&home.hook("codex")), "");
}

#[test]
fn a_hook_that_is_not_registered_says_so_and_runs_nothing() {
    let home = Home::new();
    let said = silent(&home.hook("codex"));
    assert!(
        said.contains("is not registered on this computer"),
        "{said}"
    );
    home.registers(denying(), Event::BeforeTool, &AGENTS, 30);
    let other = silent(&home.hook_named("other.ps1", "codex", "{}"));
    assert!(other.contains("other.ps1 is not registered"), "{other}");
}

#[test]
fn only_the_agents_a_hook_was_registered_with_hear_it() {
    let home = Home::new();
    home.registers(denying(), Event::BeforeTool, &["claude-code"], 30);
    assert_eq!(silent(&home.hook("codex")), "");
    spoke(&home.hook("claude-code"));
}

#[test]
fn a_claude_code_entry_inside_cursor_answers_as_cursor_unless_cursor_has_its_own() {
    let home = Home::new();
    let in_cursor = r#"{"cursor_version":"1.0"}"#;
    home.registers(denying(), Event::BeforeTool, &["claude-code"], 30);
    let out = denied(&home.hook_named(name(), "claude-code", in_cursor));
    assert_eq!(out["permission"], "deny");
    home.registers(denying(), Event::BeforeTool, &["claude-code", "cursor"], 30);
    let said = silent(&home.hook_named(name(), "claude-code", in_cursor));
    assert_eq!(said, "");
    spoke(&home.hook("cursor"));
}

#[test]
fn an_exit_two_on_any_event_but_before_a_tool_blocks_nothing() {
    let home = Home::new();
    for event in [Event::Start, Event::Prompt, Event::AfterTool, Event::Stop] {
        home.registers(denying(), event, &AGENTS, 30);
        assert_eq!(silent(&home.hook("codex")), "", "{event:?}");
    }
}

const LATE_LINE: &str = "did not finish within 1 s";

fn never_decides(stdout: &str) {
    for word in ["permissionDecision", "\"block\"", "\"deny\"", "deny"] {
        assert!(!stdout.contains(word), "{word}: {stdout}");
    }
}

fn late_hook(home: &Home, agent: &str) -> (String, String) {
    let out = home.hook(agent);
    assert!(out.status.success(), "{out:?}");
    (
        String::from_utf8_lossy(&out.stdout).to_string(),
        String::from_utf8_lossy(&out.stderr).to_string(),
    )
}

#[test]
fn a_script_that_outlasts_its_time_before_a_tool_is_let_through_and_says_so() {
    let home = Home::new();
    home.registers(sleeping(), Event::BeforeTool, &AGENTS, 1);
    for agent in AGENTS {
        let (stdout, stderr) = late_hook(&home, agent);
        never_decides(&stdout);
        assert!(stderr.contains(LATE_LINE), "{agent}: {stderr}");
        match agent {
            "claude-code" => assert_eq!(
                serde_json::from_str::<Value>(&stdout).unwrap(),
                json!({ "hookSpecificOutput": {
                    "hookEventName": "PreToolUse",
                    "additionalContext": format!(
                        "The hook {} did not answer within 1 s and Tisty let this call through unchecked. Tell the person the hook is too slow or stuck.",
                        name()
                    ),
                } })
            ),
            _ => assert_eq!(stdout, "", "{agent}"),
        }
    }
}

fn late_in(home: &Home, hook: &str, session: Option<&str>) -> (String, String) {
    let heard = match session {
        Some(id) => json!({ "session_id": id }).to_string(),
        None => "{}".to_string(),
    };
    let out = home.hook_named(hook, "claude-code", &heard);
    assert!(out.status.success(), "{out:?}");
    let stderr = String::from_utf8_lossy(&out.stderr).to_string();
    assert!(stderr.contains(LATE_LINE), "{stderr}");
    (String::from_utf8_lossy(&out.stdout).to_string(), stderr)
}

#[test]
fn a_late_hook_tells_the_agent_once_per_session_and_hook_but_always_tells_stderr() {
    let home = Home::new();
    let other = format!("other-{}", name());
    home.registers(sleeping(), Event::AfterTool, &["claude-code"], 1);
    home.registers_as(&other, sleeping(), Event::AfterTool, &["claude-code"], 1);
    let first = late_in(&home, name(), Some("s1"));
    assert!(first.0.contains("did not finish within 1 s"), "{}", first.0);
    let again = late_in(&home, name(), Some("s1"));
    assert_eq!(again.0, "");
    assert!(again.1.contains(name()), "{}", again.1);
    let elsewhere = late_in(&home, name(), Some("s2"));
    assert!(elsewhere.0.contains("did not finish"), "{}", elsewhere.0);
    let another = late_in(&home, &other, Some("s1"));
    assert!(another.0.contains(&other), "{}", another.0);
    assert_eq!(late_in(&home, &other, Some("s1")).0, "");
}

#[test]
fn a_late_hook_tells_the_agent_every_time_when_the_session_cannot_remember() {
    let home = Home::new();
    home.registers(sleeping(), Event::AfterTool, &["claude-code"], 1);
    let cache = home.home.path().join("cache");
    std::fs::create_dir_all(&cache).unwrap();
    std::fs::write(cache.join("turns"), "not a folder").unwrap();
    for _ in 0..2 {
        let said = late_in(&home, name(), Some("s1"));
        assert!(said.0.contains("did not finish within 1 s"), "{}", said.0);
    }
}

#[test]
fn a_late_hook_without_a_session_tells_the_agent_every_time() {
    let home = Home::new();
    home.registers(sleeping(), Event::AfterTool, &["claude-code"], 1);
    for _ in 0..2 {
        let said = late_in(&home, name(), None);
        assert!(said.0.contains("did not finish within 1 s"), "{}", said.0);
    }
}

#[test]
fn a_late_answer_leaves_the_client_its_margin_of_two_seconds() {
    let home = Home::new();
    home.registers(sleeping(), Event::BeforeTool, &AGENTS, 1);
    assert!(home.hook("cursor").status.success());
    for agent in ["claude-code", "codex"] {
        let began = std::time::Instant::now();
        let out = home.hook(agent);
        let took = began.elapsed();
        assert!(out.status.success(), "{out:?}");
        eprintln!("late answer of {agent} took {took:?}");
        assert!(took.as_secs_f64() < 3.0, "{agent}: {took:?}");
    }
}

#[test]
fn a_script_that_outlasts_its_time_after_a_tool_tells_the_agents_that_can_hear_it() {
    let home = Home::new();
    home.registers(sleeping(), Event::AfterTool, &AGENTS, 1);
    let text = format!(
        "The hook {} did not finish within 1 s and was stopped. Tell the person it is too slow or stuck.",
        name()
    );
    for agent in ["claude-code", "devin"] {
        let (stdout, stderr) = late_hook(&home, agent);
        assert!(stderr.contains(LATE_LINE), "{agent}: {stderr}");
        let said: Value = serde_json::from_str(&stdout).unwrap();
        assert_eq!(said["hookSpecificOutput"]["hookEventName"], "PostToolUse");
        assert_eq!(said["hookSpecificOutput"]["additionalContext"], text);
    }
    let (stdout, stderr) = late_hook(&home, "codex");
    assert_eq!(stdout, "");
    assert!(stderr.contains(LATE_LINE), "{stderr}");
}

#[test]
fn a_script_that_outlasts_its_time_at_the_start_tells_the_agent_in_its_own_shape() {
    let home = Home::new();
    home.registers(sleeping(), Event::Start, &AGENTS, 1);
    let text = format!(
        "The hook {} did not finish within 1 s and was stopped. Tell the person it is too slow or stuck.",
        name()
    );
    let (stdout, stderr) = late_hook(&home, "claude-code");
    assert!(stderr.contains(LATE_LINE), "{stderr}");
    assert_eq!(
        serde_json::from_str::<Value>(&stdout).unwrap(),
        json!({ "hookSpecificOutput": {
            "hookEventName": "SessionStart",
            "additionalContext": text,
        } })
    );
    let (stdout, stderr) = late_hook(&home, "cursor");
    assert!(stderr.contains(LATE_LINE), "{stderr}");
    assert_eq!(
        serde_json::from_str::<Value>(&stdout).unwrap(),
        json!({ "additional_context": text })
    );
}

#[test]
fn a_script_that_outlasts_its_time_at_a_prompt_or_a_stop_says_nothing_on_stdout() {
    let home = Home::new();
    for event in [Event::Prompt, Event::Stop] {
        home.registers(sleeping(), event, &AGENTS, 1);
        let (stdout, stderr) = late_hook(&home, "claude-code");
        assert_eq!(stdout, "", "{event:?}");
        assert!(stderr.contains(LATE_LINE), "{event:?}: {stderr}");
    }
}

#[test]
fn anything_but_the_exact_arguments_does_nothing_and_still_succeeds() {
    let home = Home::new();
    home.registers(denying(), Event::BeforeTool, &AGENTS, 30);
    for args in [
        vec!["run-hook"],
        vec!["run-hook", "--agent", "codex", "--name", name()],
        vec!["run-hook", name(), "codex"],
        vec!["run-hook", "--name", name()],
        vec!["run-hook", "--name", name(), "--agent", "codex", "--more"],
    ] {
        assert_eq!(silent(&home.run(&args, "{}")), "", "{args:?}");
    }
}

#[test]
fn claude_code_run_inside_devin_is_denied_in_devins_words_and_with_a_transcript_in_claudes() {
    let home = Home::new();
    home.registers(denying(), Event::BeforeTool, &AGENTS, 30);
    let in_devin = |heard: &str| {
        let args = ["run-hook", "--name", name(), "--agent", "claude-code"];
        denied(&home.run_as(&args, heard, true))
    };

    assert_eq!(
        in_devin(r#"{"tool_name":"exec"}"#),
        json!({ "decision": "block", "reason": "no rm here" })
    );
    let claude = in_devin(r#"{"tool_name":"Bash","transcript_path":"/t.jsonl"}"#);
    assert_eq!(claude["hookSpecificOutput"]["permissionDecision"], "deny");
}
