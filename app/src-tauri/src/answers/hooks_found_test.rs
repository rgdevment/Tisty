use super::*;
use crate::wiring::places::Os;

fn place(home: &Path) -> Place {
    Place {
        distro: None,
        os: Os::Linux,
        home: home.to_path_buf(),
        config: home.join(".config"),
        dsh: home.join(".dsh"),
        appdata: None,
        local: None,
        bins: Vec::new(),
        command: "/opt/tisty".to_string(),
        open: true,
        packaged: false,
        mount: String::new(),
        copilot: None,
    }
}

// A home whose path is already the canonical one the checks compare against.
fn a_home() -> (tempfile::TempDir, PathBuf) {
    let tmp = tempfile::tempdir().unwrap();
    let home = canonical(tmp.path()).unwrap();
    (tmp, home)
}

fn put(at: &Path, bytes: &[u8]) {
    std::fs::create_dir_all(at.parent().unwrap()).unwrap();
    std::fs::write(at, bytes).unwrap();
}

fn entry(event: &str, matcher: Option<&str>, command: &str) -> Entry {
    Entry {
        event: event.to_string(),
        matcher: matcher.map(str::to_string),
        command: command.to_string(),
        timeout: None,
    }
}

#[test]
fn a_script_that_prints_its_choice_is_told_apart() {
    assert!(beside(
        "cd \"$(dirname \"$0\")\"
"
    ));
    assert!(!beside(
        "exit 0
"
    ));
}

#[test]
fn a_script_that_sources_another_or_names_its_own_place_is_beside() {
    for text in [
        "source ./lib.sh\n",
        "  . ./lib.sh\n",
        "cd $PSScriptRoot\n",
        "open(__file__)\n",
        "require(__dirname)\n",
        "echo ${BASH_SOURCE[0]}\n",
        "new URL(import.meta.url)\n",
    ] {
        assert!(beside(text), "{text:?}");
    }
    assert!(!beside("echo resources\nexit 2\n"));
}

#[test]
fn a_script_inside_plugins_or_a_clone_is_somebody_elses() {
    let (_tmp, home) = a_home();
    for inside in [
        ".claude/plugins/x/a.sh",
        "app/node_modules/x/a.sh",
        ".vscode/extensions/x/a.sh",
        ".claude/Plugins/a.sh",
    ] {
        let at = home.join(inside);
        put(&at, b"exit 0\n");
        assert!(third_party(&at, &home), "{inside}");
    }
    let clone = home.join("work/repo");
    std::fs::create_dir_all(clone.join(".git")).unwrap();
    put(&clone.join("tools/a.sh"), b"exit 0\n");
    assert!(third_party(&clone.join("tools/a.sh"), &home));
    let mine = home.join("bin/a.sh");
    put(&mine, b"exit 0\n");
    assert!(!third_party(&mine, &home));
    // The home itself being a clone does not make everything in it a third party's.
    std::fs::create_dir_all(home.join(".git")).unwrap();
    assert!(!third_party(&mine, &home));
}

#[test]
fn a_good_script_comes_back_with_its_lowercase_name_and_text() {
    let (_tmp, home) = a_home();
    let at = home.join("bin/Guard.sh");
    put(&at, b"exit 0\n");
    let got = script(&at, &home, &[]).unwrap();
    assert_eq!(got.name, "guard.sh");
    assert_eq!(got.text, "exit 0\n");
    assert!(got.path.starts_with(&home));
}

#[test]
fn a_script_that_does_not_fit_says_why() {
    let (_tmp, home) = a_home();
    let (_other, outside) = a_home();
    let taken = vec!["used.sh".to_string()];

    let gone = home.join("bin/gone.sh");
    assert_eq!(script(&gone, &home, &[]).err(), Some("missing"));

    let away = outside.join("a.sh");
    put(&away, b"exit 0\n");
    assert_eq!(script(&away, &home, &[]).err(), Some("outside"));

    let folder = home.join("dir.sh");
    std::fs::create_dir_all(&folder).unwrap();
    assert_eq!(script(&folder, &home, &[]).err(), Some("outside"));

    let big = home.join("big.sh");
    put(&big, &vec![b'#'; SCRIPT_AT_MOST as usize + 1]);
    assert_eq!(script(&big, &home, &[]).err(), Some("tooBig"));
    let edge = home.join("edge.sh");
    put(&edge, &vec![b'#'; SCRIPT_AT_MOST as usize]);
    assert!(script(&edge, &home, &[]).is_ok());

    let binary = home.join("bin.sh");
    put(&binary, &[0xff, 0xfe, 0x41, 0x0a]);
    assert_eq!(script(&binary, &home, &[]).err(), Some("notText"));

    let keyed = home.join("keyed.sh");
    put(
        &keyed,
        b"echo hi\n-----BEGIN RSA PRIVATE KEY-----\nabc\n-----END RSA PRIVATE KEY-----\n",
    );
    assert_eq!(script(&keyed, &home, &[]).err(), Some("secret"));

    let bad = home.join("Bad Name.sh");
    put(&bad, b"exit 0\n");
    assert_eq!(script(&bad, &home, &[]).err(), Some("nameBad"));

    let used = home.join("used.sh");
    put(&used, b"exit 0\n");
    assert_eq!(script(&used, &home, &taken).err(), Some("nameTaken"));
    assert!(script(&used, &home, &[]).is_ok());
}

#[test]
fn a_fitting_entry_is_looked_at_with_its_moment_and_warnings() {
    let (_tmp, home) = a_home();
    let at = home.join(".claude/plugins/p/guard.sh");
    put(&at, b"source ./lib.sh\necho '{\"decision\":\"block\"}'\n");
    let one = looked(
        Kind::Claude,
        &entry(
            "PreToolUse",
            Some("^(Bash|PowerShell)$"),
            &at.display().to_string(),
        ),
        &place(&home),
        &home,
        &[],
    );
    assert_eq!(one.unfit, None);
    assert_eq!(one.name, "guard.sh");
    assert_eq!(one.event.as_deref(), Some("before-tool"));
    assert_eq!(one.tools.as_deref(), Some("shell"));
    assert_eq!(one.timeout, UNTIMED);
    assert!(one.third_party && one.speaks && one.beside);
    assert_eq!(one.key.len(), KEY_CHARS);
    assert_eq!(one.path.map(PathBuf::from), canonical(&at));
}

#[test]
fn a_quiet_own_script_has_no_warnings() {
    let (_tmp, home) = a_home();
    let at = home.join("bin/quiet.sh");
    put(&at, b"exit 0\n");
    let mut said = entry("Stop", None, &at.display().to_string());
    said.timeout = Some(9);
    let one = looked(Kind::Claude, &said, &place(&home), &home, &[]);
    assert_eq!(one.unfit, None);
    assert_eq!(one.timeout, 9);
    assert!(!one.third_party && !one.speaks && !one.beside);
}

#[test]
fn an_entry_that_does_not_fit_keeps_its_reason_and_a_key_of_its_own() {
    let (_tmp, home) = a_home();
    let at = home.join("bin/a.sh");
    put(&at, b"exit 0\n");
    let path = at.display().to_string();
    let here = place(&home);

    let moment = looked(
        Kind::Claude,
        &entry("Notification", None, &path),
        &here,
        &home,
        &[],
    );
    assert_eq!(moment.unfit, Some("moment"));

    let inline = looked(
        Kind::Claude,
        &entry("Stop", None, "echo hi"),
        &here,
        &home,
        &[],
    );
    assert_eq!(inline.unfit, Some("inline"));
    assert!(inline.name.is_empty());

    let args = looked(
        Kind::Claude,
        &entry("Stop", None, &format!("{path} now")),
        &here,
        &home,
        &[],
    );
    assert_eq!(args.unfit, Some("arguments"));

    let gone = looked(
        Kind::Claude,
        &entry("Stop", None, &home.join("nope.sh").display().to_string()),
        &here,
        &home,
        &[],
    );
    assert_eq!(gone.unfit, Some("missing"));

    let taken = looked(
        Kind::Claude,
        &entry("Stop", None, &path),
        &here,
        &home,
        &["a.sh".into()],
    );
    assert_eq!(taken.unfit, Some("nameTaken"));

    // Two agents saying the same thing share a key; another moment or script does not.
    let again = looked(Kind::Codex, &entry("Stop", None, &path), &here, &home, &[]);
    let fine = looked(Kind::Claude, &entry("Stop", None, &path), &here, &home, &[]);
    assert_eq!(again.key, fine.key);
    let other = looked(
        Kind::Claude,
        &entry("PostToolUse", None, &path),
        &here,
        &home,
        &[],
    );
    assert_ne!(other.key, fine.key);
    assert_ne!(inline.key, args.key);
}

#[test]
fn a_key_is_stable_and_sixteen_characters() {
    assert_eq!(key_of("x"), key_of("x"));
    assert_ne!(key_of("x"), key_of("y"));
    assert_eq!(key_of("x").len(), KEY_CHARS);
}

const SETTINGS: &str = r#"{"hooks":{"PreToolUse":[{"matcher":"^(Bash|PowerShell)$","hooks":[{"type":"command","command":"bash ~/.claude/hooks/guard.sh","timeout":20}]}]}}"#;

#[test]
fn bringing_a_hook_makes_a_waiting_hook_for_this_computer_and_leaves_the_agent_file_alone() {
    let mut room = crate::answers::agents_sync::tests::room();
    room.bring(&[".claude/CLAUDE.md"]);
    let home = canonical(&room.home).unwrap();
    put(&home.join(".claude/hooks/guard.sh"), b"#!/bin/sh\nexit 0\n");
    let settings = home.join(".claude/settings.json");
    put(&settings, SETTINGS.as_bytes());
    let place = place(&home);

    let listed = found(&place, &hook_names(&room.session));
    let one = listed.iter().find(|one| one.unfit.is_none()).unwrap();
    assert_eq!(one.agents, vec!["claude-code".to_string()]);
    let doc = brought(&mut room.session, &place, &one.key).unwrap();

    let body = tisty_core::docs::read(&room.session.paths.docs(), &doc.id).unwrap();
    let card = Card::of(&body).unwrap();
    assert_eq!(card.kind, agents::Kind::Hook);
    assert_eq!(card.name, "guard.sh");
    assert_eq!(card.computer.as_ref(), Some(&room.session.config.device_id));
    let trigger = card.trigger.unwrap();
    assert_eq!(
        (trigger.event, trigger.tools, trigger.timeout),
        (Event::BeforeTool, Tools::Shell, 20)
    );
    assert_eq!(trigger.agents, vec!["claude-code".to_string()]);
    assert!(body.contains("exit 0"));

    let machine = crate::answers::agents_sync::here();
    let ledger = agents::Ledger::open(room.session.paths.data(), &machine);
    assert_eq!(ledger.hooks().count(), 0, "brought, never registered");
    assert_eq!(std::fs::read_to_string(&settings).unwrap(), SETTINGS);

    let again = found(&place, &hook_names(&room.session));
    assert_eq!(again[0].unfit, Some("nameTaken"));
    assert!(brought(&mut room.session, &place, &again[0].key).is_err());
}

#[test]
fn a_script_that_reads_like_a_credential_is_listed_but_never_brought() {
    let mut room = crate::answers::agents_sync::tests::room();
    room.bring(&[".claude/CLAUDE.md"]);
    let home = canonical(&room.home).unwrap();
    put(
        &home.join(".claude/hooks/guard.sh"),
        b"-----BEGIN RSA PRIVATE KEY-----\nMIIB\n-----END RSA PRIVATE KEY-----\n",
    );
    put(&home.join(".claude/settings.json"), SETTINGS.as_bytes());
    let place = place(&home);
    let listed = found(&place, &hook_names(&room.session));
    assert_eq!(listed[0].unfit, Some("secret"));
    assert!(brought(&mut room.session, &place, &listed[0].key).is_err());
}

#[test]
fn a_script_speaks_by_any_case_of_its_keys_and_at_the_start_by_printing_at_all() {
    assert!(speaks(
        "$o = @{ permissionDecision = 'deny' }",
        Some(Event::BeforeTool)
    ));
    assert!(speaks("print(json.dumps({'SystemMessage': 'x'}))", None));
    assert!(speaks("echo \"Today is $(date)\"\n", Some(Event::Start)));
    assert!(speaks("Write-Output 'context'", Some(Event::Prompt)));
    assert!(!speaks(
        "echo checked >&2\nexit 2\n",
        Some(Event::BeforeTool)
    ));
    assert!(!speaks("exit 0\n", Some(Event::Start)));
}

#[test]
fn bringing_a_hook_remembers_where_each_entry_came_from_with_its_print() {
    let mut room = crate::answers::agents_sync::tests::room();
    room.bring(&[".claude/CLAUDE.md"]);
    let home = canonical(&room.home).unwrap();
    put(&home.join(".claude/hooks/guard.sh"), b"#!/bin/sh\nexit 0\n");
    let settings = home.join(".claude/settings.json");
    put(&settings, SETTINGS.as_bytes());
    let place = place(&home);
    let listed = found(&place, &hook_names(&room.session));
    let doc = brought(&mut room.session, &place, &listed[0].key).unwrap();

    let ledger = agents::Ledger::open(
        room.session.paths.data(),
        &crate::answers::agents_sync::here(),
    );
    let kept = ledger.brought(&doc.id).expect("remembered");
    assert_eq!(
        kept.script_print,
        tisty_core::attach::printed(b"#!/bin/sh\nexit 0\n")
    );
    assert!(kept.script.ends_with("guard.sh"));
    let [from] = kept.from.as_slice() else {
        panic!("one entry came: {kept:?}");
    };
    assert_eq!(from.agent, "claude-code");
    assert_eq!(Path::new(&from.at), settings);
    assert_eq!(from.event, "PreToolUse");
    assert_eq!(from.matcher.as_deref(), Some("^(Bash|PowerShell)$"));
    assert_eq!(from.timeout, Some(20));
    assert_eq!(from.taken, None);
    // The entry is its group's only run, so the whole group is what would leave.
    let raw = r#"{"matcher":"^(Bash|PowerShell)$","hooks":[{"type":"command","command":"bash ~/.claude/hooks/guard.sh","timeout":20}]}"#;
    assert_eq!(from.print, found_hooks::print_said(raw));
}

#[test]
fn a_matcher_that_keeps_a_hook_out_is_named_with_what_would_bring_it() {
    let (_tmp, home) = a_home();
    let at = home.join("bin/a.sh");
    put(
        &at, b"exit 0
",
    );
    let path = at.display().to_string();
    let here = place(&home);

    let narrower = looked(
        Kind::Claude,
        &entry("PreToolUse", Some("Bash"), &path),
        &here,
        &home,
        &[],
    );
    assert_eq!(narrower.unfit, Some("narrower"));
    assert_eq!(narrower.matcher.as_deref(), Some("Bash"));
    assert_eq!(narrower.fits, vec!["^(Bash|PowerShell)$".to_string()]);

    let other = looked(
        Kind::Claude,
        &entry("PreToolUse", Some("^Read$"), &path),
        &here,
        &home,
        &[],
    );
    assert_eq!(other.unfit, Some("matcher"));
    assert_eq!(other.matcher.as_deref(), Some("^Read$"));
    assert!(other.fits.contains(&"^(Bash|PowerShell)$".to_string()));

    let fine = looked(Kind::Claude, &entry("Stop", None, &path), &here, &home, &[]);
    assert_eq!((fine.matcher, fine.fits), (None, Vec::new()));
}
