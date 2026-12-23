use std::io::Write;
use std::process::{Command, Output, Stdio};
use std::time::{Duration, Instant};

use serde_json::{Value, json};
use tempfile::TempDir;
use tisty_core::agents::{self, Event, Ledger, Reach, Tools, Trigger, hook_doc, hook_run};

use crate::person;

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

fn by_shell<T>(windows: T, posix: T) -> T {
    match cfg!(windows) {
        true => windows,
        false => posix,
    }
}

fn name() -> &'static str {
    by_shell("guard.ps1", "guard.sh")
}

fn denying() -> &'static str {
    by_shell(
        "[Console]::Error.WriteLine('no rm here'); exit 2\n",
        "echo 'no rm here' >&2\nexit 2\n",
    )
}

fn passing() -> &'static str {
    "exit 0\n"
}

fn sleeping() -> &'static str {
    by_shell("Start-Sleep -Seconds 30; exit 2\n", "sleep 30\nexit 2\n")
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
        agents::keep_script(&agents::hooks_folder(&self.data()), &yes, &bytes).unwrap();
        let here = tisty_core::machine::here().unwrap();
        let mut ledger = Ledger::open(&self.data(), &here);
        ledger.register_hook(file, yes);
        ledger.keep(&self.data()).unwrap();
    }

    fn changes_the_script(&self, script: &str) {
        self.changes_the_script_of(name(), script);
    }

    fn changes_the_script_of(&self, file: &str, script: &str) {
        for at in agents::scripts_of(&agents::hooks_folder(&self.data()), file) {
            std::fs::write(at, script).unwrap();
        }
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
    for at in agents::scripts_of(&agents::hooks_folder(&home.data()), name()) {
        std::fs::remove_file(at).unwrap();
    }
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
    let said = silent(&home.hook("codex"));
    assert!(said.contains("was not allowed for codex"), "{said}");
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
fn an_exit_two_at_the_start_a_prompt_or_after_a_tool_blocks_nothing() {
    let home = Home::new();
    for event in [Event::Start, Event::Prompt, Event::AfterTool] {
        home.registers(denying(), event, &AGENTS, 30);
        assert_eq!(silent(&home.hook("codex")), "", "{event:?}");
    }
}

fn hands_back_shape(agent: &str, reason: &str) -> Value {
    match agent {
        "cursor" => json!({ "followup_message": reason }),
        "antigravity" => json!({ "decision": "continue", "reason": reason }),
        "opencode" => json!({ "followup": reason }),
        _ => json!({ "decision": "block", "reason": reason }),
    }
}

fn silent_denying() -> &'static str {
    "exit 2
"
}

fn heard_stop(active: Option<bool>, session: Option<&str>) -> String {
    let mut said = json!({});
    if let Some(active) = active {
        said["stop_hook_active"] = json!(active);
    }
    if let Some(id) = session {
        said["session_id"] = json!(id);
    }
    said.to_string()
}

#[test]
fn an_exit_two_at_turn_end_hands_the_turn_back_in_each_agents_own_words() {
    let home = Home::new();
    home.registers(denying(), Event::Stop, &AGENTS, 30);
    let heard = heard_stop(Some(false), None);
    for agent in AGENTS {
        let out = denied(&home.hook_named(name(), agent, &heard));
        assert_eq!(out, hands_back_shape(agent, "no rm here"), "{agent}");
    }
}

#[test]
fn a_stop_hook_already_active_is_let_go_and_says_nothing() {
    let home = Home::new();
    home.registers(denying(), Event::Stop, &AGENTS, 30);
    let heard = heard_stop(Some(true), Some("s1"));
    for agent in AGENTS {
        silent(&home.hook_named(name(), agent, &heard));
    }
}

#[test]
fn the_payload_flag_beats_the_session_memory() {
    let home = Home::new();
    home.registers(denying(), Event::Stop, &["claude-code"], 30);
    let heard = heard_stop(Some(false), Some("s1"));
    for _ in 0..3 {
        let out = denied(&home.hook_named(name(), "claude-code", &heard));
        assert_eq!(out["decision"], "block");
    }
}

#[test]
fn without_the_flag_a_session_is_handed_back_then_let_go_then_handed_back_again() {
    let home = Home::new();
    home.registers(denying(), Event::Stop, &["claude-code"], 30);
    let heard = heard_stop(None, Some("s1"));
    let first = denied(&home.hook_named(name(), "claude-code", &heard));
    assert_eq!(first, hands_back_shape("claude-code", "no rm here"));
    assert_eq!(silent(&home.hook_named(name(), "claude-code", &heard)), "");
    let third = denied(&home.hook_named(name(), "claude-code", &heard));
    assert_eq!(third, hands_back_shape("claude-code", "no rm here"));
    let other = heard_stop(None, Some("s2"));
    let elsewhere = denied(&home.hook_named(name(), "claude-code", &other));
    assert_eq!(elsewhere["decision"], "block");
}

#[test]
fn a_claude_code_stop_inside_cursor_leaves_cursor_s_own_hand_back_standing() {
    let home = Home::new();
    home.registers(denying(), Event::Stop, &["claude-code", "cursor"], 30);
    let heard = r#"{"session_id":"s1","cursor_version":"1.0"}"#;
    let cursor = || home.hook_named(name(), "cursor", heard);
    assert_eq!(denied(&cursor()), hands_back_shape("cursor", "no rm here"));
    assert_eq!(silent(&home.hook_named(name(), "claude-code", heard)), "");
    assert_eq!(silent(&cursor()), "");
    // The borrowed run coming first changes nothing either.
    let other = r#"{"session_id":"s2","cursor_version":"1.0"}"#;
    let cursor = || home.hook_named(name(), "cursor", other);
    assert_eq!(silent(&home.hook_named(name(), "claude-code", other)), "");
    assert_eq!(denied(&cursor()), hands_back_shape("cursor", "no rm here"));
    assert_eq!(silent(&home.hook_named(name(), "claude-code", other)), "");
    assert_eq!(silent(&cursor()), "");
}

#[test]
fn without_the_flag_or_a_session_a_stop_never_hands_back() {
    let home = Home::new();
    home.registers(denying(), Event::Stop, &AGENTS, 30);
    for _ in 0..2 {
        for agent in ["claude-code", "cursor"] {
            let out = home.hook_named(name(), agent, "{}");
            assert_eq!(silent(&out), "", "{agent}");
        }
    }
}

#[test]
fn a_continuation_that_passes_lets_the_next_block_hand_back_again() {
    let home = Home::new();
    home.registers(denying(), Event::Stop, &["claude-code"], 30);
    let heard = heard_stop(None, Some("s1"));
    let ask = || home.hook_named(name(), "claude-code", &heard);
    assert_eq!(denied(&ask())["decision"], "block");
    home.registers(passing(), Event::Stop, &["claude-code"], 30);
    assert_eq!(silent(&ask()), "");
    home.registers(denying(), Event::Stop, &["claude-code"], 30);
    assert_eq!(denied(&ask())["decision"], "block");
    assert_eq!(silent(&ask()), "");
}

#[test]
fn a_silent_exit_two_at_turn_end_names_the_hook_that_handed_the_turn_back() {
    let home = Home::new();
    home.registers(silent_denying(), Event::Stop, &AGENTS, 30);
    let heard = heard_stop(Some(false), None);
    let out = denied(&home.hook_named(name(), "claude-code", &heard));
    let text = format!("The hook {} handed this turn back.", name());
    assert_eq!(out, hands_back_shape("claude-code", &text));
}

#[test]
fn an_exit_zero_at_turn_end_hands_nothing_back() {
    let home = Home::new();
    home.registers(passing(), Event::Stop, &AGENTS, 30);
    let heard = heard_stop(Some(false), Some("s1"));
    assert_eq!(silent(&home.hook_named(name(), "claude-code", &heard)), "");
}

const LATE_LINE: &str = "did not finish within 1 s";
const FULL_LINE: &str =
    "so this call went through without its check. Only the person changes that hook";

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
                        "The person's hook {} did not answer within 1 s, so this call went through without its check. Only the person changes that hook or its settings. Before you end the turn, tell them which call it was and that the hook is slow or stuck.",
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
    assert!(first.0.contains(FULL_LINE), "{}", first.0);
    let again = late_in(&home, name(), Some("s1"));
    assert!(again.0.contains("Unchecked again"), "{}", again.0);
    assert!(
        again.0.contains("2 of your calls in this session"),
        "{}",
        again.0
    );
    assert!(again.1.contains(name()), "{}", again.1);
    let elsewhere = late_in(&home, name(), Some("s2"));
    assert!(elsewhere.0.contains(FULL_LINE), "{}", elsewhere.0);
    let another = late_in(&home, &other, Some("s1"));
    assert!(another.0.contains(&other), "{}", another.0);
    assert!(another.0.contains(FULL_LINE), "{}", another.0);
    assert!(
        late_in(&home, &other, Some("s1"))
            .0
            .contains("2 of your calls")
    );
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
        assert!(said.0.contains(FULL_LINE), "{}", said.0);
    }
}

#[test]
fn a_late_hook_without_a_session_tells_the_agent_every_time() {
    let home = Home::new();
    home.registers(sleeping(), Event::AfterTool, &["claude-code"], 1);
    for _ in 0..2 {
        let said = late_in(&home, name(), None);
        assert!(said.0.contains(FULL_LINE), "{}", said.0);
    }
}

// Tisty's own clock must end before the agent's, which is the hook's one second plus the slack.
const OWN_AT_MOST_MS: u128 = 1_000 + hook_run::SLACK.as_millis();
// The rest is process start and a loaded machine ending the script's tree; a tree left alive holds the pipe 20 s or more.
const AROUND_AT_MOST: Duration = Duration::from_secs(15);

fn answered_in_time(home: &Home, agent: &str, tool: &str) {
    let before = jiff::Timestamp::now();
    let began = Instant::now();
    let out = home.hook_named(name(), agent, &tooled(tool));
    let whole = began.elapsed();
    let after = jiff::Timestamp::now();
    assert!(out.status.success(), "{out:?}");
    let runs = home.runs();
    let run = runs
        .iter()
        .rfind(|run| run.tool.as_deref() == Some(tool))
        .unwrap_or_else(|| panic!("no line for {tool}: {runs:?}"));
    let own = Duration::from_millis(run.took_ms.unwrap());
    let starting = run.at.duration_since(before);
    let ending = after.duration_since(run.at) - jiff::SignedDuration::try_from(own).unwrap();
    let told = format!(
        "{agent} took {whole:?}: {starting:?} starting, {own:?} on Tisty's clock, {ending:?} ending"
    );
    eprintln!("{told}");
    assert_eq!(
        run.outcome,
        tisty_core::hook_runs::Outcome::TimedOut,
        "{run:?}"
    );
    assert!(run.budget_ms.unwrap() <= 1_000, "{run:?}");
    assert!(own.as_millis() < OWN_AT_MOST_MS, "{told}");
    assert!(whole.saturating_sub(own) < AROUND_AT_MOST, "{told}");
}

#[test]
fn a_late_answer_leaves_the_client_its_margin_of_two_seconds() {
    let home = Home::new();
    home.registers(sleeping(), Event::BeforeTool, &AGENTS, 1);
    assert!(home.hook("cursor").status.success());
    for agent in ["claude-code", "codex"] {
        answered_in_time(&home, agent, agent);
    }
}

#[test]
fn a_script_that_outlasts_its_time_after_a_tool_tells_the_agents_that_can_hear_it() {
    let home = Home::new();
    home.registers(sleeping(), Event::AfterTool, &AGENTS, 1);
    let text = format!(
        "The person's hook {} did not answer within 1 s, so this call went through without its check. Only the person changes that hook or its settings. Before you end the turn, tell them which call it was and that the hook is slow or stuck.",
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

const DISTRO_ID: &str = "ab12-cd34";

fn live_distro() -> Option<Reach> {
    let name = std::env::var("TISTY_WSL_DISTRO").ok()?;
    let home = std::env::var("TISTY_WSL_HOME").ok()?;
    Some(Reach { name, home })
}

impl Home {
    fn registers_in_distro(&self, reach: &Reach, file: &str, script: &str, timeout: u32) {
        let trigger = Trigger {
            event: Event::BeforeTool,
            tools: Tools::Shell,
            timeout,
            agents: vec!["claude-code".to_string()],
        };
        let body = hook_doc(file, None, &trigger, script).unwrap();
        let (yes, bytes) = agents::yes_for_linux(&body).unwrap();
        let here = tisty_core::machine::here().unwrap();
        let mut ledger = Ledger::of_distro(&self.data(), &here, DISTRO_ID).unwrap();
        agents::keep_script(&ledger.scripts(&self.data()), &yes, &bytes).unwrap();
        ledger.reached_by(reach.clone());
        ledger.register_hook(file, yes);
        ledger.keep(&self.data()).unwrap();
    }

    fn in_distro(&self, file: &str, heard: &str) -> Output {
        let args = [
            "run-hook",
            "--name",
            file,
            "--agent",
            "claude-code",
            "--wsl",
            DISTRO_ID,
        ];
        self.run(&args, heard)
    }
}

fn scratch_is_clean(reach: &Reach) {
    let left = std::fs::read_dir(reach.scratch()).map(|all| all.count());
    assert!(matches!(left, Ok(0) | Err(_)), "{left:?}");
}

#[test]
fn a_wsl_distro_hook_runs_in_that_linux_and_leaves_no_copy_behind() {
    let Some(reach) = live_distro() else {
        return;
    };
    let home = Home::new();
    let said_where = "echo \"$(uname -s) $TISTY_HOOK_EVENT $TISTY_HOOK_AGENT\" >&2
exit 2
";
    home.registers_in_distro(&reach, "linux.sh", said_where, 30);
    let out = denied(&home.in_distro("linux.sh", "{}"));
    let why = out["hookSpecificOutput"]["permissionDecisionReason"]
        .as_str()
        .unwrap();
    assert_eq!(out["hookSpecificOutput"]["permissionDecision"], "deny");
    assert_eq!(why.trim(), "Linux before-tool claude-code");
    scratch_is_clean(&reach);

    home.registers_in_distro(
        &reach,
        "guard.ps1",
        "exit 2
",
        30,
    );
    let said = silent(&home.in_distro("guard.ps1", "{}"));
    assert!(
        said.contains(&format!(
            "found nothing in {} to run a .ps1 script",
            reach.name
        )),
        "{said}"
    );
    scratch_is_clean(&reach);

    home.registers_in_distro(
        &reach,
        "slow.sh",
        "sleep 10
exit 2
",
        1,
    );
    let began = std::time::Instant::now();
    let out = home.in_distro("slow.sh", "{}");
    assert!(out.status.success(), "{out:?}");
    assert!(began.elapsed().as_secs() < 8, "{:?}", began.elapsed());
    let stdout = String::from_utf8_lossy(&out.stdout).to_string();
    let stderr = String::from_utf8_lossy(&out.stderr).to_string();
    assert!(stderr.contains(LATE_LINE), "{stderr}");
    never_decides(&stdout);
    scratch_is_clean(&reach);
}

#[test]
fn a_wsl_hook_that_is_not_registered_or_has_no_reach_runs_nothing() {
    let home = Home::new();
    let said = silent(&home.in_distro("linux.sh", "{}"));
    assert!(
        said.contains("is not registered on this computer"),
        "{said}"
    );
    let trigger = Trigger {
        event: Event::BeforeTool,
        tools: Tools::Shell,
        timeout: 30,
        agents: vec!["claude-code".to_string()],
    };
    let body = hook_doc(
        "bare.sh", None, &trigger, "exit 2
",
    )
    .unwrap();
    let (yes, bytes) = agents::yes_for_linux(&body).unwrap();
    let here = tisty_core::machine::here().unwrap();
    let mut ledger = Ledger::of_distro(&home.data(), &here, DISTRO_ID).unwrap();
    agents::keep_script(&ledger.scripts(&home.data()), &yes, &bytes).unwrap();
    ledger.register_hook("bare.sh", yes);
    ledger.keep(&home.data()).unwrap();
    let said = silent(&home.in_distro("bare.sh", "{}"));
    assert!(
        said.contains("is not registered on this computer"),
        "{said}"
    );
    let hers = silent(&home.hook_named("bare.sh", "claude-code", "{}"));
    assert!(
        hers.contains("is not registered on this computer"),
        "{hers}"
    );
}

#[test]
fn a_wsl_id_that_is_not_a_registry_key_says_so_and_runs_nothing() {
    let home = Home::new();
    home.registers(denying(), Event::BeforeTool, &AGENTS, 30);
    for id in ["Ubuntu", "{}", "xyz"] {
        let args = [
            "run-hook",
            "--name",
            name(),
            "--agent",
            "claude-code",
            "--wsl",
            id,
        ];
        let said = silent(&home.run(&args, "{}"));
        assert!(
            said.contains("names a WSL distro Tisty cannot read, so it did not run"),
            "{id}: {said}"
        );
    }
}

const WARNING: &str = "a hook of the person's did not run as written";

impl Home {
    fn log(&self) -> String {
        std::fs::read_to_string(self.home.path().join("config/private/tisty.log"))
            .unwrap_or_default()
    }

    fn hook_warnings(&self) -> Vec<String> {
        self.log()
            .lines()
            .filter(|line| line.contains(WARNING))
            .map(str::to_string)
            .collect()
    }
}

fn with_session(id: &str) -> String {
    json!({ "session_id": id }).to_string()
}

fn chatty_sleeping() -> &'static str {
    by_shell(
        "# CONTENTMARK\n[Console]::Error.WriteLine('STDERRMARK'); Start-Sleep -Seconds 10; exit 2\n",
        "# CONTENTMARK\necho STDERRMARK >&2\nsleep 10\nexit 2\n",
    )
}

#[test]
fn an_unregistered_hook_is_written_to_the_log_once_with_its_reason_and_name() {
    let home = Home::new();
    let said = silent(&home.hook("codex"));
    assert!(
        said.contains("is not registered on this computer"),
        "{said}"
    );
    let lines = home.hook_warnings();
    assert_eq!(lines.len(), 1, "{lines:?}");
    let line = &lines[0];
    assert!(line.contains("WARN"), "{line}");
    assert!(line.contains("  hook  "), "{line}");
    assert!(line.contains("why=unregistered"), "{line}");
    assert!(
        line.contains(&format!("hook_print={}", hook_run::print_of(name()))),
        "{line}"
    );
    assert!(!line.contains(name()), "{line}");
    assert!(line.contains("agent=codex"), "{line}");
    assert!(!line.contains("distro="), "{line}");
}

#[test]
fn the_same_session_hook_and_reason_are_written_every_time() {
    let home = Home::new();
    let heard = with_session("s1");
    for _ in 0..2 {
        let said = silent(&home.hook_named(name(), "codex", &heard));
        assert!(said.contains("is not registered"), "{said}");
    }
    assert_eq!(home.hook_warnings().len(), 2, "{}", home.log());

    silent(&home.hook_named(name(), "codex", &with_session("s2")));
    assert_eq!(home.hook_warnings().len(), 3, "{}", home.log());

    silent(&home.hook_named("other.ps1", "codex", &heard));
    assert_eq!(home.hook_warnings().len(), 4, "{}", home.log());
}

#[test]
fn without_a_session_every_failure_is_written() {
    let home = Home::new();
    for _ in 0..2 {
        silent(&home.hook("codex"));
    }
    let lines = home.hook_warnings();
    assert_eq!(lines.len(), 2, "{lines:?}");
}

#[test]
fn a_changed_script_is_written_as_changed() {
    let home = Home::new();
    home.registers(denying(), Event::BeforeTool, &AGENTS, 30);
    home.changes_the_script(passing());
    let said = silent(&home.hook_named(name(), "codex", &with_session("s1")));
    assert!(said.contains("changed since you registered it"), "{said}");
    let lines = home.hook_warnings();
    assert_eq!(lines.len(), 1, "{lines:?}");
    assert!(lines[0].contains("why=changed"), "{}", lines[0]);
    assert!(
        lines[0].contains(&format!("hook_print={}", hook_run::print_of(name()))),
        "{}",
        lines[0]
    );
    assert!(!lines[0].contains(name()), "{}", lines[0]);
}

#[test]
fn a_timed_out_script_is_written_with_its_seconds_and_never_its_words() {
    let home = Home::new();
    home.registers(chatty_sleeping(), Event::BeforeTool, &AGENTS, 1);
    let (_, stderr) = late_hook(&home, "codex");
    assert!(stderr.contains(LATE_LINE), "{stderr}");
    let lines = home.hook_warnings();
    assert_eq!(lines.len(), 1, "{lines:?}");
    assert!(lines[0].contains("why=timed-out"), "{}", lines[0]);
    assert!(lines[0].contains("seconds=1"), "{}", lines[0]);
    let log = home.log();
    assert!(!log.contains("STDERRMARK"), "{log}");
    assert!(!log.contains("CONTENTMARK"), "{log}");
}

#[test]
fn a_distro_tisty_cannot_read_is_written_with_its_name() {
    let home = Home::new();
    let args = [
        "run-hook",
        "--name",
        name(),
        "--agent",
        "claude-code",
        "--wsl",
        "Ubuntu",
    ];
    let said = silent(&home.run(&args, "{}"));
    assert!(
        said.contains("names a WSL distro Tisty cannot read, so it did not run"),
        "{said}"
    );
    let lines = home.hook_warnings();
    assert_eq!(lines.len(), 1, "{lines:?}");
    assert!(lines[0].contains("why=distro-unread"), "{}", lines[0]);
    assert!(lines[0].contains("distro=Ubuntu"), "{}", lines[0]);
    assert!(lines[0].contains("agent=claude-code"), "{}", lines[0]);
}

#[test]
fn with_the_door_closed_nothing_is_written_to_the_log() {
    let home = Home::new();
    home.person().shuts_the_agent_out();
    assert_eq!(silent(&home.hook("codex")), "");
    assert!(home.hook_warnings().is_empty(), "{}", home.log());
}

fn exiting_one() -> &'static str {
    by_shell(
        "[Console]::Error.WriteLine('SCRIPTWORDS'); exit 1\n",
        "echo SCRIPTWORDS >&2\nexit 1\n",
    )
}

fn stubborn_with_a_child() -> &'static str {
    by_shell(
        "Start-Process -NoNewWindow -FilePath powershell -ArgumentList '-NoProfile','-Command','Start-Sleep -Seconds 20'; Start-Sleep -Seconds 30; exit 2\n",
        "(sleep 20 &)\ntrap '' TERM HUP INT\nsleep 30\nexit 2\n",
    )
}

impl Home {
    fn runs(&self) -> Vec<tisty_core::hook_runs::Run> {
        let since = jiff::Timestamp::now() - jiff::SignedDuration::from_hours(48);
        tisty_core::hook_runs::read(&self.home.path().join("cache"), since)
    }
}

fn tooled(tool: &str) -> String {
    json!({ "tool_name": tool, "tool_input": { "command": "INPUTMARK" } }).to_string()
}

#[test]
fn every_call_leaves_a_line_with_its_outcome_tool_and_times_and_never_its_words() {
    let home = Home::new();
    home.registers(
        by_shell(
            "# CONTENTMARK\n[Console]::Error.WriteLine('STDERRMARK'); exit 2\n",
            "# CONTENTMARK\necho STDERRMARK >&2\nexit 2\n",
        ),
        Event::BeforeTool,
        &AGENTS,
        30,
    );
    let out = home.hook_named(name(), "codex", &tooled("Bash"));
    assert!(out.status.success(), "{out:?}");
    let runs = home.runs();
    assert_eq!(runs.len(), 1, "{runs:?}");
    let run = &runs[0];
    assert_eq!(run.outcome, tisty_core::hook_runs::Outcome::Ran);
    assert_eq!(run.tool.as_deref(), Some("Bash"));
    assert_eq!(run.hook, name());
    assert_eq!(run.agent, "codex");
    assert_eq!(run.code, Some(2));
    assert_eq!(run.timeout_s, 30);
    assert!(run.took_ms.is_some());
    let budget = run.budget_ms.unwrap();
    assert!(budget > 29_000 && budget <= 30_000, "{budget}");
    let folder = home.home.path().join("cache/hook-runs");
    for one in std::fs::read_dir(&folder).unwrap().flatten() {
        if one.path().extension().is_some_and(|ext| ext == "jsonl") {
            let text = std::fs::read_to_string(one.path()).unwrap();
            for word in ["INPUTMARK", "STDERRMARK", "CONTENTMARK"] {
                assert!(!text.contains(word), "{text}");
            }
        }
    }
    assert!(
        !folder.join("open").exists()
            || std::fs::read_dir(folder.join("open"))
                .unwrap()
                .next()
                .is_none()
    );
}

#[test]
fn a_timed_out_call_is_answered_before_the_agent_would_cut_it() {
    let home = Home::new();
    home.registers(sleeping(), Event::BeforeTool, &AGENTS, 1);
    assert!(home.hook("cursor").status.success());
    answered_in_time(&home, "claude-code", "Bash");
}

#[test]
fn several_timed_out_calls_at_once_each_answer_in_time() {
    let home = Home::new();
    home.registers(sleeping(), Event::BeforeTool, &AGENTS, 1);
    assert!(home.hook("cursor").status.success());
    let home = std::sync::Arc::new(home);
    let threads: Vec<_> = (0..6)
        .map(|one| {
            let home = std::sync::Arc::clone(&home);
            std::thread::spawn(move || {
                answered_in_time(&home, "codex", &format!("Bash{one}"));
            })
        })
        .collect();
    for thread in threads {
        thread.join().unwrap();
    }
}

#[test]
fn a_script_that_ignores_termination_and_leaves_a_child_on_stderr_still_answers_in_time() {
    let home = Home::new();
    home.registers(stubborn_with_a_child(), Event::BeforeTool, &AGENTS, 1);
    assert!(home.hook("cursor").status.success());
    answered_in_time(&home, "claude-code", "Bash");
}

#[test]
fn a_script_that_exits_one_is_failed_and_warned_every_call() {
    let home = Home::new();
    home.registers(exiting_one(), Event::BeforeTool, &AGENTS, 30);
    let heard = with_session("s1");
    for _ in 0..2 {
        let said = silent(&home.hook_named(name(), "codex", &heard));
        assert!(
            said.contains("ended with an error, so it checked nothing"),
            "{said}"
        );
        assert!(!said.contains("SCRIPTWORDS"), "{said}");
    }
    let lines = home.hook_warnings();
    assert_eq!(lines.len(), 2, "{lines:?}");
    assert!(lines[0].contains("why=failed"), "{}", lines[0]);
    assert!(lines[0].contains("code=\"1\""), "{}", lines[0]);
    let runs = home.runs();
    assert_eq!(runs.len(), 2, "{runs:?}");
    assert!(
        runs.iter()
            .all(|run| run.outcome == tisty_core::hook_runs::Outcome::Failed)
    );
    assert!(!home.log().contains("SCRIPTWORDS"));
}

#[test]
fn two_calls_in_one_session_write_two_warnings() {
    let home = Home::new();
    home.registers(sleeping(), Event::AfterTool, &["claude-code"], 1);
    for _ in 0..2 {
        late_in(&home, name(), Some("s1"));
    }
    assert_eq!(home.hook_warnings().len(), 2, "{}", home.log());
}

fn pushing(session: &str, subagent: Option<&str>) -> String {
    let mut heard = json!({
        "session_id": session,
        "tool_name": "Bash",
        "tool_input": { "command": "git push origin main" },
    });
    if let Some(id) = subagent {
        heard["agent_id"] = json!(id);
    }
    heard.to_string()
}

fn context_of(out: &Output) -> String {
    let said: Value = serde_json::from_slice(&out.stdout).unwrap_or(Value::Null);
    said["hookSpecificOutput"]["additionalContext"]
        .as_str()
        .unwrap_or_default()
        .to_string()
}

fn plain(session: &str, subagent: Option<&str>) -> String {
    let mut heard = json!({
        "session_id": session,
        "tool_name": "Bash",
        "tool_input": { "command": "ls" },
    });
    if let Some(id) = subagent {
        heard["agent_id"] = json!(id);
    }
    heard.to_string()
}

#[test]
fn a_late_call_is_told_in_full_first_and_as_a_count_after() {
    let home = Home::new();
    home.registers(sleeping(), Event::BeforeTool, &["claude-code"], 1);
    let first = context_of(&home.hook_named(name(), "claude-code", &plain("s1", None)));
    assert!(first.contains(FULL_LINE), "{first}");
    let second = context_of(&home.hook_named(name(), "claude-code", &plain("s1", None)));
    assert!(second.starts_with("Unchecked again:"), "{second}");
    assert!(
        second.contains("That makes 2 of your calls in this session."),
        "{second}"
    );
    let third = context_of(&home.hook_named(name(), "claude-code", &plain("s1", None)));
    assert!(third.contains("3 of your calls"), "{third}");
}

#[test]
fn a_publishing_command_late_is_always_told_in_full() {
    let home = Home::new();
    home.registers(sleeping(), Event::BeforeTool, &["claude-code"], 1);
    for _ in 0..2 {
        let said = context_of(&home.hook_named(name(), "claude-code", &pushing("s1", None)));
        assert!(said.contains("it publishes to a remote"), "{said}");
        assert!(said.contains("do not undo, force or repeat it"), "{said}");
    }
    let runs = home.runs();
    assert!(
        runs.iter().all(|run| run.published == Some(true)),
        "{runs:?}"
    );
    let plain_said = context_of(&home.hook_named(name(), "claude-code", &plain("s1", None)));
    assert!(plain_said.contains("3 of your calls"), "{plain_said}");
    assert_eq!(home.runs().last().unwrap().published, Some(false));
}

#[test]
fn a_subagent_has_its_own_count_in_the_same_session() {
    let home = Home::new();
    home.registers(sleeping(), Event::BeforeTool, &["claude-code"], 1);
    let parent = context_of(&home.hook_named(name(), "claude-code", &plain("s1", None)));
    assert!(parent.contains(FULL_LINE), "{parent}");
    let child = context_of(&home.hook_named(name(), "claude-code", &plain("s1", Some("sub1"))));
    assert!(child.contains(FULL_LINE), "{child}");
    let again = context_of(&home.hook_named(name(), "claude-code", &plain("s1", Some("sub1"))));
    assert!(again.contains("2 of your calls"), "{again}");
    let parent_again = context_of(&home.hook_named(name(), "claude-code", &plain("s1", None)));
    assert!(parent_again.contains("2 of your calls"), "{parent_again}");
}

#[test]
fn a_changed_script_tells_the_agent_once_per_session() {
    let home = Home::new();
    home.registers(denying(), Event::BeforeTool, &["claude-code"], 30);
    home.changes_the_script(passing());
    let first = context_of(&home.hook_named(name(), "claude-code", &plain("s1", None)));
    assert!(first.contains("is not running"), "{first}");
    assert!(
        first.contains("its script changed after they registered it"),
        "{first}"
    );
    let again = home.hook_named(name(), "claude-code", &plain("s1", None));
    assert!(again.stdout.is_empty(), "{again:?}");
    let elsewhere = context_of(&home.hook_named(name(), "claude-code", &plain("s2", None)));
    assert!(elsewhere.contains("is not running"), "{elsewhere}");
    assert_eq!(home.hook_warnings().len(), 3, "{}", home.log());
}

fn denying_while(flag: &std::path::Path) -> String {
    let at = flag.display().to_string().replace('\'', "''");
    by_shell(
        format!(
            "if (Test-Path '{at}') {{ [Console]::Error.WriteLine('no rm here'); exit 2 }} else {{ exit 1 }}\n"
        ),
        format!("if [ -e '{at}' ]; then echo 'no rm here' >&2; exit 2; else exit 1; fi\n"),
    )
}

#[test]
fn a_turn_end_that_fails_lets_the_next_block_hand_the_turn_back_again() {
    let home = Home::new();
    let flag = home.home.path().join("deny-now");
    std::fs::write(&flag, "").unwrap();
    home.registers(&denying_while(&flag), Event::Stop, &["claude-code"], 30);
    let heard = heard_stop(None, Some("s1"));
    let first = denied(&home.hook_named(name(), "claude-code", &heard));
    assert_eq!(first, hands_back_shape("claude-code", "no rm here"));
    std::fs::remove_file(&flag).unwrap();
    let failed = home.hook_named(name(), "claude-code", &heard);
    assert!(failed.stdout.is_empty(), "{failed:?}");
    std::fs::write(&flag, "").unwrap();
    let again = denied(&home.hook_named(name(), "claude-code", &heard));
    assert_eq!(again, hands_back_shape("claude-code", "no rm here"));
}

const FAILED: &str = "why=failed";
const SLOW: &str = "a hook of the person's was slow";

fn canary() -> String {
    let ext = name().rsplit('.').next().unwrap();
    format!("canario-7f3a-hook.{ext}")
}

fn failing() -> &'static str {
    "exit 1\n"
}

fn dawdling() -> &'static str {
    "sleep 3\nexit 0\n"
}

impl Home {
    fn lines_with(&self, words: &str) -> Vec<String> {
        self.log()
            .lines()
            .filter(|line| line.contains(words))
            .map(str::to_string)
            .collect()
    }

    // A busy machine can take the two seconds that make a call slow just starting the interpreter.
    fn not_called_slow_if_quick(&self) {
        let took = self.runs().last().unwrap().took_ms.unwrap();
        if took < 2_000 {
            assert!(self.lines_with(SLOW).is_empty(), "{}", self.log());
        }
    }

    fn never_names(&self, hook: &str) {
        let log = self.log();
        assert!(!log.contains(hook), "{log}");
        assert!(!log.contains("canario"), "{log}");
    }
}

#[test]
fn an_unregistered_hook_named_with_a_canary_is_told_by_its_print_alone() {
    let home = Home::new();
    let out = home.hook_named(&canary(), "codex", "{}");
    let said = silent(&out);
    assert!(
        said.contains("is not registered on this computer"),
        "{said}"
    );
    let lines = home.hook_warnings();
    assert_eq!(lines.len(), 1, "{lines:?}");
    assert!(
        lines[0].contains(&format!("hook_print={}", hook_run::print_of(&canary()))),
        "{}",
        lines[0]
    );
    home.never_names(&canary());
}

#[test]
fn a_changed_hook_named_with_a_canary_is_told_by_its_print_alone() {
    let home = Home::new();
    home.registers_as(&canary(), denying(), Event::BeforeTool, &AGENTS, 30);
    home.changes_the_script_of(&canary(), passing());
    let said = silent(&home.hook_named(&canary(), "codex", "{}"));
    assert!(said.contains("changed since you registered it"), "{said}");
    let lines = home.hook_warnings();
    assert_eq!(lines.len(), 1, "{lines:?}");
    assert!(lines[0].contains("why=changed"), "{}", lines[0]);
    assert!(lines[0].contains("hook_print="), "{}", lines[0]);
    home.never_names(&canary());
}

#[test]
fn a_hook_named_with_a_canary_that_times_out_is_told_by_its_print_alone() {
    let home = Home::new();
    home.registers_as(&canary(), sleeping(), Event::BeforeTool, &AGENTS, 1);
    let out = home.hook_named(&canary(), "codex", "{}");
    assert!(out.status.success(), "{out:?}");
    let lines = home.hook_warnings();
    assert_eq!(lines.len(), 1, "{lines:?}");
    assert!(lines[0].contains("why=timed-out"), "{}", lines[0]);
    assert!(lines[0].contains("hook_print="), "{}", lines[0]);
    assert!(home.lines_with(FAILED).is_empty(), "{}", home.log());
    home.never_names(&canary());
}

#[test]
fn a_hook_that_exits_one_is_written_as_failed_by_its_print_alone() {
    let home = Home::new();
    home.registers_as(&canary(), failing(), Event::BeforeTool, &AGENTS, 30);
    let out = home.hook_named(&canary(), "codex", "{}");
    assert!(out.status.success(), "{out:?}");
    let lines = home.lines_with(FAILED);
    assert_eq!(lines.len(), 1, "{}", home.log());
    assert!(
        lines[0].contains(&format!("hook_print={}", hook_run::print_of(&canary()))),
        "{}",
        lines[0]
    );
    assert!(home.lines_with(SLOW).is_empty(), "{}", home.log());
    home.never_names(&canary());
}

#[test]
fn a_hook_that_blocks_with_exit_two_is_not_written_as_failed() {
    let home = Home::new();
    home.registers_as(&canary(), denying(), Event::BeforeTool, &AGENTS, 30);
    let out = home.hook_named(&canary(), "codex", "{}");
    spoke(&out);
    assert!(home.lines_with(FAILED).is_empty(), "{}", home.log());
    home.not_called_slow_if_quick();
    home.never_names(&canary());
}

#[test]
fn a_hook_that_passes_quickly_writes_nothing() {
    let home = Home::new();
    home.registers_as(&canary(), passing(), Event::BeforeTool, &AGENTS, 30);
    let out = home.hook_named(&canary(), "codex", "{}");
    assert_eq!(silent(&out), "");
    assert!(home.lines_with(FAILED).is_empty(), "{}", home.log());
    home.not_called_slow_if_quick();
}

#[test]
fn a_hook_that_passes_slowly_is_written_as_slow_with_its_print() {
    let home = Home::new();
    home.registers_as(&canary(), dawdling(), Event::BeforeTool, &AGENTS, 30);
    let out = home.hook_named(&canary(), "codex", "{}");
    assert_eq!(silent(&out), "");
    let lines = home.lines_with(SLOW);
    assert_eq!(lines.len(), 1, "{}", home.log());
    let line = &lines[0];
    assert!(line.contains("NOTE"), "{line}");
    assert!(line.contains("hook_print="), "{line}");
    let ms = line
        .split_whitespace()
        .find_map(|word| word.strip_prefix("ms="))
        .and_then(|ms| ms.parse::<u32>().ok())
        .unwrap_or_else(|| panic!("no ms: {line}"));
    assert!((3_000..30_000).contains(&ms), "{line}");
    assert!(home.lines_with(FAILED).is_empty(), "{}", home.log());
    home.never_names(&canary());
}

#[test]
fn a_kept_line_carries_the_first_characters_of_the_yes_print() {
    let home = Home::new();
    home.registers(passing(), Event::BeforeTool, &AGENTS, 30);
    let here = tisty_core::machine::here().unwrap();
    let print = Ledger::open(&home.data(), &here)
        .hook_yes(name())
        .unwrap()
        .print
        .clone();
    let out = home.hook_named(name(), "codex", &tooled("Bash"));
    assert!(out.status.success(), "{out:?}");
    let runs = home.runs();
    assert_eq!(runs.len(), 1, "{runs:?}");
    let version = runs[0].version.as_deref().unwrap();
    assert_eq!(version.len(), 12);
    assert!(print.starts_with(version), "{print} {version}");
}

fn only_run(home: &Home) -> tisty_core::hook_runs::Run {
    let mut runs = home.runs();
    assert_eq!(runs.len(), 1, "{runs:?}");
    runs.remove(0)
}

fn kept_text(home: &Home) -> String {
    let folder = home.home.path().join("cache/hook-runs");
    std::fs::read_dir(folder)
        .unwrap()
        .flatten()
        .filter(|one| one.path().extension().is_some_and(|ext| ext == "jsonl"))
        .map(|one| std::fs::read_to_string(one.path()).unwrap())
        .collect()
}

#[test]
fn a_before_tool_exit_two_with_words_is_kept_as_acted_and_spoke() {
    let home = Home::new();
    home.registers(denying(), Event::BeforeTool, &AGENTS, 30);
    denied(&home.hook_named(name(), "codex", &tooled("Bash")));
    let run = only_run(&home);
    assert_eq!(run.acted, Some(true));
    assert_eq!(run.spoke, Some(true));
}

#[test]
fn a_before_tool_exit_two_without_words_is_kept_as_acted_and_not_spoke() {
    let home = Home::new();
    home.registers(silent_denying(), Event::BeforeTool, &AGENTS, 30);
    denied(&home.hook_named(name(), "codex", &tooled("Bash")));
    let run = only_run(&home);
    assert_eq!(run.acted, Some(true));
    assert_eq!(run.spoke, Some(false));
}

#[test]
fn a_before_tool_exit_zero_is_kept_as_not_acted_with_no_spoke() {
    let home = Home::new();
    home.registers(passing(), Event::BeforeTool, &AGENTS, 30);
    assert_eq!(
        silent(&home.hook_named(name(), "claude-code", &tooled("Bash"))),
        ""
    );
    let run = only_run(&home);
    assert_eq!(run.acted, Some(false));
    assert_eq!(run.spoke, None);
    assert!(!kept_text(&home).contains("\"spoke\""));
}

#[test]
fn a_stop_exit_two_is_acted_the_first_time_and_not_the_second_in_a_session() {
    let home = Home::new();
    home.registers(denying(), Event::Stop, &["claude-code"], 30);
    let heard = heard_stop(None, Some("s1"));
    denied(&home.hook_named(name(), "claude-code", &heard));
    silent(&home.hook_named(name(), "claude-code", &heard));
    let mut runs = home.runs();
    runs.sort_by_key(|run| run.at);
    assert_eq!(runs.len(), 2, "{runs:?}");
    assert_eq!((runs[0].acted, runs[0].spoke), (Some(true), Some(true)));
    assert_eq!((runs[1].acted, runs[1].spoke), (Some(false), None));
}

#[test]
fn a_stop_exit_two_with_the_hook_already_active_is_kept_as_not_acted() {
    let home = Home::new();
    home.registers(denying(), Event::Stop, &["claude-code"], 30);
    silent(&home.hook_named(name(), "claude-code", &heard_stop(Some(true), Some("s1"))));
    let run = only_run(&home);
    assert_eq!(run.acted, Some(false));
    assert_eq!(run.spoke, None);
}

#[test]
fn a_stop_exit_zero_is_kept_as_not_acted() {
    let home = Home::new();
    home.registers(passing(), Event::Stop, &["claude-code"], 30);
    silent(&home.hook_named(name(), "claude-code", &heard_stop(Some(false), Some("s1"))));
    let run = only_run(&home);
    assert_eq!(run.acted, Some(false));
    assert_eq!(run.spoke, None);
}

#[test]
fn an_after_tool_run_is_kept_without_acted_or_spoke() {
    let home = Home::new();
    home.registers(denying(), Event::AfterTool, &AGENTS, 30);
    silent(&home.hook_named(name(), "codex", &tooled("Bash")));
    let run = only_run(&home);
    assert_eq!(run.acted, None);
    assert_eq!(run.spoke, None);
    let text = kept_text(&home);
    assert!(
        !text.contains("\"acted\"") && !text.contains("\"spoke\""),
        "{text}"
    );
}

#[test]
fn a_timed_out_run_is_kept_without_acted_and_with_the_script_time() {
    let home = Home::new();
    home.registers(sleeping(), Event::BeforeTool, &AGENTS, 1);
    assert!(
        home.hook_named(name(), "cursor", &tooled("Bash"))
            .status
            .success()
    );
    let run = only_run(&home);
    assert_eq!(run.outcome, tisty_core::hook_runs::Outcome::TimedOut);
    assert_eq!(run.acted, None);
    assert_eq!(run.spoke, None);
    let script = run.script_ms.expect("the script ran");
    assert!(script <= run.took_ms.unwrap(), "{run:?}");
}

#[test]
fn the_script_time_never_exceeds_the_whole_time_of_a_call() {
    let home = Home::new();
    home.registers(passing(), Event::BeforeTool, &AGENTS, 30);
    silent(&home.hook_named(name(), "claude-code", &tooled("Bash")));
    let run = only_run(&home);
    assert!(run.script_ms.unwrap() <= run.took_ms.unwrap(), "{run:?}");
}
