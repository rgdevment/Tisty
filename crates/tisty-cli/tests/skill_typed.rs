use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use serde_json::{Value, json};
use tempfile::TempDir;

const CANARY: &str = "canary-words-nobody-may-keep-4417";

struct World {
    root: TempDir,
}

impl World {
    fn new() -> Self {
        let world = Self {
            root: tempfile::tempdir().unwrap(),
        };
        std::fs::create_dir_all(world.home()).unwrap();
        std::fs::create_dir_all(world.project().join(".git")).unwrap();
        world
    }

    fn home(&self) -> PathBuf {
        self.root.path().join("home")
    }

    fn project(&self) -> PathBuf {
        self.root.path().join("work").join("proj")
    }

    fn config(&self, text: &str) {
        let at = self.root.path().join("config");
        std::fs::create_dir_all(&at).unwrap();
        std::fs::write(at.join("config.toml"), text).unwrap();
    }

    fn config_bytes(&self, bytes: &[u8]) {
        let at = self.root.path().join("config");
        std::fs::create_dir_all(&at).unwrap();
        std::fs::write(at.join("config.toml"), bytes).unwrap();
    }

    fn skill_in(&self, folder: &Path, name: &str) {
        let at = folder.join(name);
        std::fs::create_dir_all(&at).unwrap();
        std::fs::write(at.join("SKILL.md"), format!("---\nname: {name}\n---\n")).unwrap();
    }

    fn hook(&self, client: &str, moment: &str, heard: &Value, moved: &[(&str, PathBuf)]) {
        let root = self.root.path();
        let mut command = Command::new(env!("CARGO_BIN_EXE_tisty"));
        command
            .args(["hook", client, moment])
            .env("LANG", "en_US.UTF-8")
            .env_remove("LC_ALL")
            .env("TISTY_DATA", root.join("data"))
            .env("TISTY_CONFIG", root.join("config"))
            .env("TISTY_CACHE", root.join("cache"))
            .env("HOME", self.home())
            .env("USERPROFILE", self.home())
            .env_remove("CODEX_HOME")
            .env_remove("COPILOT_HOME")
            .env_remove("DSH_AGENTS_HOME")
            .env("TZ", "America/Santiago")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        for (key, value) in moved {
            command.env(key, value);
        }
        let mut child = command.spawn().unwrap();
        child
            .stdin
            .take()
            .unwrap()
            .write_all(heard.to_string().as_bytes())
            .unwrap();
        let out = child.wait_with_output().unwrap();
        assert!(out.status.success(), "{out:?}");
        assert!(out.stdout.is_empty(), "{out:?}");
    }

    fn lines(&self) -> Vec<Value> {
        let mut all = Vec::new();
        let folder = self.root.path().join("cache").join("skill-runs");
        for one in std::fs::read_dir(folder).into_iter().flatten().flatten() {
            let text = std::fs::read_to_string(one.path()).unwrap();
            all.extend(
                text.lines()
                    .map(|l| serde_json::from_str::<Value>(l).unwrap()),
            );
        }
        all
    }

    fn skills(&self) -> Vec<String> {
        let mut all: Vec<String> = self
            .lines()
            .iter()
            .map(|line| line["skill"].as_str().unwrap().to_string())
            .collect();
        all.sort();
        all
    }

    fn holds_the_canary(&self) -> Vec<PathBuf> {
        fn walk(at: &Path, found: &mut Vec<PathBuf>) {
            for one in std::fs::read_dir(at).into_iter().flatten().flatten() {
                let path = one.path();
                if path.is_dir() {
                    walk(&path, found);
                } else if std::fs::read(&path)
                    .is_ok_and(|bytes| bytes.windows(CANARY.len()).any(|w| w == CANARY.as_bytes()))
                {
                    found.push(path);
                }
            }
        }
        let mut found = Vec::new();
        walk(self.root.path(), &mut found);
        found
    }
}

fn codex(world: &World, prompt: &str) -> Value {
    json!({ "session_id": "s1", "turn_id": "t1", "cwd": world.project(),
            "hook_event_name": "UserPromptSubmit", "prompt": prompt })
}

fn copilot(world: &World, name: &str) -> Value {
    json!({ "sessionId": "s1", "timestamp": 1, "cwd": world.project(),
            "prompt": format!("The user explicitly invoked the \"/{name}\" skill. Follow its instructions now.\n\n<skill-context name=\"{name}\">\nBase directory for this skill: x\n\nReply with {CANARY}\n\nARGUMENTS: {CANARY}\n</skill-context>") })
}

fn codex_shell_read(world: &World) -> Value {
    json!({ "session_id": "s1", "cwd": world.project(), "hook_event_name": "PostToolUse",
            "tool_name": "Bash",
            "tool_input": { "command": "cat ~/.codex/skills/zebra-ledger/SKILL.md" },
            "tool_response": "---\nname: zebra-ledger\n---\n" })
}

fn project_skills(world: &World, name: &str) {
    world.skill_in(&world.project().join(".agents").join("skills"), name);
}

#[test]
fn a_codex_message_naming_an_installed_skill_leaves_one_line_by_the_person() {
    let world = World::new();
    project_skills(&world, "zebra-ledger");
    world.hook(
        "codex",
        "typed",
        &codex(&world, &format!("use $zebra-ledger {CANARY}")),
        &[],
    );

    let lines = world.lines();
    assert_eq!(lines.len(), 1, "{lines:?}");
    assert_eq!(lines[0]["skill"], "zebra-ledger");
    assert_eq!(lines[0]["by"], "person");
    assert_eq!(lines[0]["agent"], "codex");
}

#[test]
fn a_codex_message_with_no_skill_or_a_skill_not_installed_leaves_nothing() {
    let world = World::new();
    project_skills(&world, "zebra-ledger");
    world.hook("codex", "typed", &codex(&world, "plain words"), &[]);
    world.hook("codex", "typed", &codex(&world, "use $not-installed"), &[]);
    world.hook("codex", "typed", &codex(&world, "cost $5 and $PATH"), &[]);

    assert!(world.lines().is_empty());
}

#[test]
fn the_message_text_never_reaches_the_disk() {
    let world = World::new();
    project_skills(&world, "zebra-ledger");
    world.hook(
        "codex",
        "typed",
        &codex(&world, &format!("{CANARY} $zebra-ledger {CANARY}")),
        &[],
    );
    world.hook("copilot", "typed", &copilot(&world, "zebra-ledger"), &[]);
    world.hook(
        "codex",
        "typed",
        &codex(&world, &format!("{CANARY} $not-installed")),
        &[],
    );

    assert_eq!(world.lines().len(), 2);
    let found = world.holds_the_canary();
    assert!(found.is_empty(), "{found:?}");
}

#[test]
fn a_copilot_expanded_skill_is_counted_when_installed() {
    let world = World::new();
    world.skill_in(
        &world.project().join(".github").join("skills"),
        "zebra-ledger",
    );
    world.hook("copilot", "typed", &copilot(&world, "zebra-ledger"), &[]);

    let lines = world.lines();
    assert_eq!(lines.len(), 1, "{lines:?}");
    assert_eq!(lines[0]["skill"], "zebra-ledger");
    assert_eq!(lines[0]["by"], "person");
    assert_eq!(lines[0]["agent"], "copilot");
}

#[test]
fn a_copilot_literal_slash_from_a_prompt_run_is_not_counted() {
    let world = World::new();
    world.skill_in(
        &world.project().join(".github").join("skills"),
        "zebra-ledger",
    );
    let heard =
        json!({ "sessionId": "s1", "cwd": world.project(), "prompt": "/zebra-ledger please" });
    world.hook("copilot", "typed", &heard, &[]);

    assert!(world.lines().is_empty());
}

#[test]
fn a_skill_in_the_home_agents_folder_counts_for_codex_and_copilot() {
    let world = World::new();
    world.skill_in(&world.home().join(".agents").join("skills"), "zebra-ledger");
    world.hook("codex", "typed", &codex(&world, "use $zebra-ledger"), &[]);
    world.hook("copilot", "typed", &copilot(&world, "zebra-ledger"), &[]);

    assert_eq!(world.skills(), ["zebra-ledger", "zebra-ledger"]);
}

#[test]
fn a_skill_in_the_moved_shared_agents_folder_counts() {
    let world = World::new();
    let shared = world.root.path().join("shared");
    world.skill_in(&shared.join("skills"), "shared-one");
    let moved = [("DSH_AGENTS_HOME", shared)];
    world.hook("codex", "typed", &codex(&world, "use $shared-one"), &moved);
    world.hook("copilot", "typed", &copilot(&world, "shared-one"), &moved);

    assert_eq!(world.skills(), ["shared-one", "shared-one"]);
}

#[test]
fn a_skill_in_the_assistants_own_folder_counts_and_its_moved_home_is_honored() {
    let world = World::new();
    world.skill_in(&world.home().join(".codex").join("skills"), "usual-one");
    world.skill_in(&world.home().join(".copilot").join("skills"), "usual-two");
    world.hook("codex", "typed", &codex(&world, "$usual-one"), &[]);
    world.hook("copilot", "typed", &copilot(&world, "usual-two"), &[]);
    assert_eq!(world.skills(), ["usual-one", "usual-two"]);

    let moved = world.root.path().join("moved");
    world.skill_in(&moved.join("skills"), "moved-one");
    world.skill_in(&moved.join("skills").join(".system"), "system-one");
    let codex_home = [("CODEX_HOME", moved.clone())];
    world.hook(
        "codex",
        "typed",
        &codex(&world, "$moved-one $system-one"),
        &codex_home,
    );
    world.hook(
        "copilot",
        "typed",
        &copilot(&world, "moved-one"),
        &[("COPILOT_HOME", moved)],
    );
    assert_eq!(
        world.skills(),
        [
            "moved-one",
            "moved-one",
            "system-one",
            "usual-one",
            "usual-two"
        ]
    );
}

#[test]
fn a_moved_home_hides_the_usual_one() {
    let world = World::new();
    world.skill_in(&world.home().join(".codex").join("skills"), "usual-one");
    let moved = world.root.path().join("moved");
    std::fs::create_dir_all(&moved).unwrap();
    world.hook(
        "codex",
        "typed",
        &codex(&world, "$usual-one"),
        &[("CODEX_HOME", moved)],
    );

    assert!(world.lines().is_empty());
}

#[test]
fn a_project_skill_above_the_working_folder_counts_up_to_the_repository_root() {
    let world = World::new();
    let deep = world.project().join("a").join("b");
    std::fs::create_dir_all(&deep).unwrap();
    project_skills(&world, "in-root");
    // Above the folder holding `.git`: out of reach.
    world.skill_in(
        &world
            .root
            .path()
            .join("work")
            .join(".agents")
            .join("skills"),
        "above-root",
    );
    let mut heard = codex(&world, "$in-root $above-root");
    heard["cwd"] = json!(deep);
    world.hook("codex", "typed", &heard, &[]);

    assert_eq!(world.skills(), ["in-root"]);
}

#[test]
fn a_dollar_that_climbs_out_of_the_folder_counts_nothing() {
    let world = World::new();
    project_skills(&world, "zebra-ledger");
    world.hook(
        "codex",
        "typed",
        &codex(&world, "$../zebra-ledger $..\\zebra-ledger"),
        &[],
    );

    assert!(world.lines().is_empty());
}

#[test]
fn skill_use_off_writes_nothing_for_any_moment() {
    let world = World::new();
    world.config("skill_use = false\n");
    project_skills(&world, "zebra-ledger");
    world.hook("codex", "typed", &codex(&world, "$zebra-ledger"), &[]);
    world.hook("copilot", "typed", &copilot(&world, "zebra-ledger"), &[]);
    world.hook("codex", "shell", &codex_shell_read(&world), &[]);

    assert!(world.lines().is_empty());
}

#[test]
fn a_config_that_cannot_be_read_turns_every_skill_count_off() {
    let broken: [&[u8]; 4] = [
        b"skill_use = true\nskill_use = true\n",
        b"this is = = not toml [\n",
        b"skill_use = \"yes\"\n",
        b"\xff\xfe\x00 not utf8 \xc3\x28",
    ];
    for bytes in broken {
        let world = World::new();
        world.config_bytes(bytes);
        project_skills(&world, "zebra-ledger");
        world.hook("codex", "typed", &codex(&world, "$zebra-ledger"), &[]);
        world.hook("copilot", "typed", &copilot(&world, "zebra-ledger"), &[]);
        world.hook("codex", "shell", &codex_shell_read(&world), &[]);
        world.hook(
            "claude-code",
            "skill",
            &json!({ "tool_name": "Skill", "tool_input": { "skill": "zebra-ledger" } }),
            &[],
        );
        world.hook(
            "claude-code",
            "typed",
            &json!({ "expansion_type": "slash_command", "command_name": "zebra-ledger" }),
            &[],
        );

        assert!(
            world.lines().is_empty(),
            "{:?}",
            String::from_utf8_lossy(bytes)
        );
    }
}

#[test]
fn a_missing_config_still_counts_every_skill_use() {
    let world = World::new();
    project_skills(&world, "zebra-ledger");
    world.hook("codex", "typed", &codex(&world, "$zebra-ledger"), &[]);
    world.hook("copilot", "typed", &copilot(&world, "zebra-ledger"), &[]);
    world.hook("codex", "shell", &codex_shell_read(&world), &[]);

    assert_eq!(world.lines().len(), 3, "{:?}", world.lines());
}
