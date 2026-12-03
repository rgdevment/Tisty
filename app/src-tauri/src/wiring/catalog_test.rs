use super::*;

#[test]
fn the_catalog_reads_and_names_each_assistant_once() {
    let all = all();
    assert!(all.len() >= 25, "{}", all.len());
    let mut ids: Vec<&str> = all.iter().map(|it| it.id.as_str()).collect();
    ids.sort_unstable();
    let before = ids.len();
    ids.dedup();
    assert_eq!(ids.len(), before);
}

#[test]
fn every_assistant_has_a_file_on_each_system_it_runs_on() {
    let here = Place::here("tisty".to_string()).unwrap();
    for client in all() {
        let any = client.everywhere.len()
            + client.windows.len()
            + client.macos.len()
            + client.linux.len();
        assert!(any > 0, "{} has nowhere to write", client.id);
    }
    assert!(all().iter().any(|client| client.file(&here).is_some()));
}

#[test]
fn only_its_program_says_an_assistant_is_still_here() {
    let tmp = tempfile::tempdir().unwrap();
    let mut here = Place {
        distro: None,
        os: Os::Linux,
        home: tmp.path().to_path_buf(),
        config: tmp.path().join(".config"),
        dsh: tmp.path().join(".dsh"),
        appdata: None,
        local: None,
        bins: Vec::new(),
        command: "/opt/tisty".into(),
        open: true,
        packaged: false,
        mount: String::new(),
        copilot: None,
    };
    let cursor = all().into_iter().find(|it| it.id == "cursor").unwrap();
    let left = tmp.path().join(".cursor").join("mcp.json");
    std::fs::create_dir_all(left.parent().unwrap()).unwrap();
    std::fs::write(left, "{}").unwrap();

    assert_eq!(cursor.found(&here), Some(Found::Sure));
    assert!(!cursor.installed(&here), "its settings outlived it");
    std::fs::write(tmp.path().join("cursor"), "").unwrap();
    here.bins.push(tmp.path().to_path_buf());
    assert!(cursor.installed(&here));
}

#[test]
fn antigravity_is_found_by_its_agy_program_as_well_as_by_its_own_name() {
    for program in ["antigravity", "agy"] {
        let tmp = tempfile::tempdir().unwrap();
        let mut here = Place {
            distro: None,
            os: Os::Linux,
            home: tmp.path().to_path_buf(),
            config: tmp.path().join(".config"),
            dsh: tmp.path().join(".dsh"),
            appdata: None,
            local: None,
            bins: Vec::new(),
            command: "/opt/tisty".into(),
            open: true,
            packaged: false,
            mount: String::new(),
            copilot: None,
        };
        let antigravity = all().into_iter().find(|it| it.id == "antigravity").unwrap();

        assert!(!antigravity.installed(&here), "{program}");
        std::fs::write(tmp.path().join(program), "").unwrap();
        here.bins.push(tmp.path().to_path_buf());

        assert!(antigravity.installed(&here), "{program}");
    }
}

#[test]
fn the_assistants_whose_program_the_catalog_names_nowhere_are_known() {
    let nowhere: Vec<String> = all()
        .into_iter()
        .filter(|it| it.bins.is_empty() && it.apps.is_empty())
        .map(|it| it.id)
        .collect();
    assert_eq!(nowhere, ["cline", "roo", "continue"]);
}

#[test]
fn a_store_package_still_here_says_so_by_its_own_folder() {
    let tmp = tempfile::tempdir().unwrap();
    let here = Place {
        distro: None,
        os: Os::Windows,
        home: tmp.path().to_path_buf(),
        config: tmp.path().join(".config"),
        dsh: tmp.path().join(".dsh"),
        appdata: Some(tmp.path().join("Roaming")),
        local: Some(tmp.path().join("Local")),
        bins: Vec::new(),
        command: "C:\\Tisty\\tisty.exe".into(),
        open: true,
        packaged: false,
        mount: String::new(),
        copilot: None,
    };
    let claude = all()
        .into_iter()
        .find(|it| it.id == "claude-desktop")
        .unwrap();

    assert!(!claude.installed(&here));
    std::fs::create_dir_all(tmp.path().join("Local/Packages/Claude_abc")).unwrap();
    assert!(claude.installed(&here));
}

#[test]
fn a_file_another_program_reads_still_matters_while_that_program_is_here() {
    let tmp = tempfile::tempdir().unwrap();
    let mut here = Place {
        distro: None,
        os: Os::Windows,
        home: tmp.path().to_path_buf(),
        config: tmp.path().join(".config"),
        dsh: tmp.path().join(".dsh"),
        appdata: Some(tmp.path().join("Roaming")),
        local: Some(tmp.path().join("Local")),
        bins: Vec::new(),
        command: "C:\\Tisty\\tisty.exe".into(),
        open: true,
        packaged: false,
        mount: String::new(),
        copilot: None,
    };
    let named = |id: &str| all().into_iter().find(|it| it.id == id).unwrap();

    assert!(!named("copilot").installed(&here) && !named("codex").installed(&here));
    std::fs::write(tmp.path().join("code.cmd"), "").unwrap();
    here.bins.push(tmp.path().to_path_buf());
    assert!(named("copilot").installed(&here), "VS Code reads it");
    std::fs::create_dir_all(tmp.path().join("Local/Packages/OpenAI.ChatGPT_x")).unwrap();
    assert!(named("codex").installed(&here), "ChatGPT reads it");
    assert!(!named("cursor").installed(&here));
}

fn named(id: &str) -> Client {
    all().into_iter().find(|it| it.id == id).unwrap()
}

#[test]
fn the_new_assistants_are_in_the_catalog_with_their_program_and_folder() {
    for (id, shape, bin, dir) in [
        ("kimi", Shape::Plain, "kimi", "~/.kimi"),
        ("openclaw", Shape::Manual, "openclaw", "~/.openclaw"),
        ("vibe", Shape::TomlArray, "vibe", "~/.vibe"),
        ("crush", Shape::Manual, "crush", "~/.config/crush"),
    ] {
        let one = named(id);
        assert_eq!(one.shape, shape, "{id}");
        assert_eq!(one.bins, [bin], "{id}");
        assert_eq!(one.dirs, [dir], "{id}");
        assert!(!one.everywhere.is_empty(), "{id}");
    }
    assert_eq!(named("kimi").everywhere, ["~/.kimi/mcp.json"]);
    assert_eq!(named("vibe").everywhere, ["~/.vibe/config.toml"]);
    assert_eq!(named("vibe").key, "mcp_servers");
    assert_eq!(named("openclaw").key, "mcp.servers");
    assert_eq!(named("openclaw").paste, Paste::Json);
    assert_eq!(named("crush").paste, Paste::Shell);
    assert_eq!(named("goose").paste, Paste::YamlMap);
    assert_eq!(named("continue").paste, Paste::YamlList);
}

#[test]
fn the_new_assistants_say_how_to_add_tisty_by_their_own_command() {
    assert!(named("kimi").cli.unwrap().starts_with("kimi mcp add"));
    assert!(
        named("openclaw")
            .cli
            .unwrap()
            .starts_with("openclaw mcp add")
    );
    assert!(named("vibe").cli.unwrap().starts_with("vibe mcp add"));
    assert!(named("crush").cli.is_none());
}

#[test]
fn a_snippet_follows_the_paste_the_assistant_reads() {
    let crush = named("crush").snippet("tisty", "/usr/bin/tisty");
    assert_eq!(crush, "mcp add tisty --command '/usr/bin/tisty' --args mcp");
    let claw: serde_json::Value =
        serde_json::from_str(&named("openclaw").snippet("tisty", "/usr/bin/tisty")).unwrap();
    assert_eq!(claw["mcp"]["servers"]["tisty"]["command"], "/usr/bin/tisty");
    assert!(
        named("goose")
            .snippet("tisty", "/x")
            .starts_with("extensions:\n  tisty:")
    );
    assert!(
        named("continue")
            .snippet("tisty", "/x")
            .starts_with("mcpServers:\n  - name: tisty")
    );
    assert!(
        named("vibe")
            .snippet("tisty", "/x")
            .starts_with("[[mcp_servers]]")
    );
    assert!(
        named("codex")
            .snippet("tisty", "/x")
            .starts_with("[mcp_servers.tisty]")
    );
}

#[test]
fn a_manual_client_reads_and_holds_nothing() {
    let crush = named("crush");
    assert!(crush.reads("anything").is_none());
    assert!(!crush.holds("tisty"));
}

#[test]
fn a_toml_client_reads_holds_and_judges_a_change_by_toml() {
    let codex = named("codex");
    let was = "model = \"gpt\"\n# mine\n";
    let now =
        "model = \"gpt\"\n# mine\n\n[mcp_servers.tisty]\ncommand = \"/t\"\nargs = [\"mcp\"]\n";

    assert_eq!(codex.reads(now).as_deref(), Some("/t"));
    assert!(codex.holds(now));
    assert!(!codex.holds(was));
    assert!(codex.sound(was, now));
    assert!(codex.sound(now, was));
    assert!(!codex.sound(was, &now.replace("gpt", "other")));
    assert!(!codex.sound(was, "[mcp_servers.other]\ncommand = \"x\"\n"));
    assert!(!codex.sound(was, "[[broken"));
}

#[test]
fn a_toml_array_client_reads_holds_and_judges_a_change_by_toml() {
    let vibe = named("vibe");
    let was = "active_model = \"x\"\n\n[[mcp_servers]]\nname = \"o\"\ncommand = \"o\"\n";
    let now = format!(
        "{was}\n[[mcp_servers]]\nname = \"tisty\"\ntransport = \"stdio\"\ncommand = \"/t\"\nargs = [\"mcp\"]\n"
    );

    assert_eq!(vibe.reads(&now).as_deref(), Some("/t"));
    assert!(vibe.holds(&now));
    assert!(!vibe.holds(was));
    assert!(vibe.reads(was).is_none());
    assert!(vibe.sound(was, &now));
    assert!(vibe.sound(&now, was));
    assert!(vibe.sound("", ""));
    assert!(!vibe.sound(
        was,
        &now.replace("active_model = \"x\"", "active_model = \"y\"")
    ));
    assert!(!vibe.sound(was, &now.replace("command = \"o\"", "command = \"p\"")));
    assert!(!vibe.sound(was, "[[broken"));
}

#[test]
fn a_json_client_still_judges_a_change_by_json() {
    let kimi = named("kimi");
    let was = "{\"theme\":\"dark\"}";
    let now =
        "{\"theme\":\"dark\",\"mcpServers\":{\"tisty\":{\"command\":\"/t\",\"args\":[\"mcp\"]}}}";
    let other = "{\"theme\":\"light\",\"mcpServers\":{\"tisty\":{\"command\":\"/t\"}}}";
    assert!(kimi.sound(was, now));
    assert!(!kimi.sound(was, other));
    assert_eq!(kimi.reads(now).as_deref(), Some("/t"));
}
