use super::*;

const CLAUDE: &[u8] = include_bytes!("fixtures/CLAUDE.md");
const AGENTS: &[u8] = include_bytes!("fixtures/AGENTS.md");
const SKILL: &[u8] = include_bytes!("fixtures/SKILL.md");
const NOTIFY: &[u8] = include_bytes!("fixtures/notify.cmd");
const FIELDS: &[u8] = include_bytes!("fixtures/fields.sh");
const COPILOT: &[u8] = include_bytes!("fixtures/copilot-instructions.md");
const MIXED: &[u8] = include_bytes!("fixtures/mixed.txt");

fn every_fixture() -> [(&'static str, Kind, &'static str, &'static [u8]); 7] {
    [
        ("claude-code", Kind::Rule, "CLAUDE.md", CLAUDE),
        (GLOBAL, Kind::Rule, "AGENTS.md", AGENTS),
        ("claude-code", Kind::Skill, "pdf-forms/SKILL.md", SKILL),
        ("claude-code", Kind::Rule, "hooks/notify.cmd", NOTIFY),
        ("codex", Kind::Skill, "pdf-forms/scripts/fields.sh", FIELDS),
        ("copilot", Kind::Rule, "copilot-instructions.md", COPILOT),
        ("gemini", Kind::Rule, "notes/mixed.txt", MIXED),
    ]
}

#[test]
fn a_real_agent_file_comes_back_byte_for_byte() {
    for (level, kind, name, file) in every_fixture() {
        let body = doc_of(level, kind, name, file).unwrap();
        assert_eq!(rendered(&body).unwrap(), file, "{name}");
    }
}

#[test]
fn the_round_trip_holds_after_the_document_is_stored() {
    let dir = tempfile::tempdir().unwrap();
    let device = crate::event::DeviceId("dev-a".into());
    for (level, kind, name, file) in every_fixture() {
        let doc = crate::docs::create(
            dir.path(),
            &device,
            &doc_of(level, kind, name, file).unwrap(),
        )
        .unwrap();
        let stored = crate::docs::read(dir.path(), &doc.id).unwrap();
        assert_eq!(rendered(&stored).unwrap(), file, "{name}");
    }
}

#[test]
fn the_round_trip_holds_after_the_editor_saves_it_untouched() {
    for (level, kind, name, file) in every_fixture() {
        let body = doc_of(level, kind, name, file).unwrap();
        let as_the_editor_hands_it = body.replace("\r\n", "\n");
        let as_the_editor_hands_it = as_the_editor_hands_it.trim_end_matches('\n');
        if Card::of(&body).unwrap().endings == Endings::AsIs {
            continue;
        }
        assert_eq!(rendered(as_the_editor_hands_it).unwrap(), file, "{name}");
    }
}

#[test]
fn the_markdown_an_agent_reads_is_kept_as_written_not_translated() {
    let body = doc_of("claude-code", Kind::Rule, "CLAUDE.md", CLAUDE).unwrap();
    let text = std::str::from_utf8(CLAUDE).unwrap();
    assert!(body.ends_with(text));
    assert!(body.contains("@~/.claude/rules/style.md"));
    assert!(body.contains("<important>"));
    assert!(body.contains("::: not a callout"));
}

#[test]
fn a_skill_keeps_its_own_front_matter_under_tistys_card() {
    let body = doc_of("claude-code", Kind::Skill, "pdf-forms/SKILL.md", SKILL).unwrap();
    let card = Card::of(&body).unwrap();
    assert_eq!(card.address(), "claude-code/skill/pdf-forms/SKILL.md");
    let written = rendered(&body).unwrap();
    assert!(written.starts_with(b"---\nname: pdf-forms\ndescription: "));
    assert!(!String::from_utf8(written).unwrap().contains("agent:"));
}

#[test]
fn a_file_without_front_matter_gets_none_back() {
    let body = doc_of(GLOBAL, Kind::Rule, "AGENTS.md", AGENTS).unwrap();
    assert!(rendered(&body).unwrap().starts_with(b"# AGENTS.md"));
}

#[test]
fn a_script_lives_in_a_code_block_wide_enough_for_the_fences_it_holds() {
    let body = doc_of("codex", Kind::Skill, "pdf-forms/scripts/fields.sh", FIELDS).unwrap();
    assert!(body.contains("\n````sh\n#!/usr/bin/env sh\n"));
    let card = Card::of(&body).unwrap();
    assert!(card.open_end);
    assert!(card.code());
}

#[test]
fn the_card_says_only_what_the_bytes_need() {
    let plain = doc_of(GLOBAL, Kind::Rule, "AGENTS.md", AGENTS).unwrap();
    assert!(plain.starts_with(
        "---\nagent: global/rule/AGENTS.md\ntitle: global · AGENTS.md\n---\n# AGENTS.md"
    ));
    let windows = doc_of("copilot", Kind::Rule, "copilot-instructions.md", COPILOT).unwrap();
    assert!(
        windows.starts_with(
            "---\nagent: [copilot/rule/copilot-instructions.md, crlf, bom, open-end]\n"
        )
    );
    let mixed = doc_of("gemini", Kind::Rule, "notes/mixed.txt", MIXED).unwrap();
    assert_eq!(Card::of(&mixed).unwrap().endings, Endings::AsIs);
}

#[test]
fn an_edit_in_tisty_reaches_the_file_with_the_files_own_endings() {
    let body = doc_of("claude-code", Kind::Rule, "hooks/notify.cmd", NOTIFY).unwrap();
    let edited = body.replace("\r\n", "\n").replace("exit /b 0", "exit /b 1");
    let written = rendered(&edited).unwrap();
    assert_eq!(
        written,
        String::from_utf8(NOTIFY.to_vec())
            .unwrap()
            .replace("exit /b 0", "exit /b 1")
            .into_bytes()
    );
}

#[test]
fn bringing_a_change_in_keeps_the_other_properties_of_the_card() {
    let body = doc_of(GLOBAL, Kind::Rule, "AGENTS.md", AGENTS).unwrap();
    let tagged = body.replacen("title:", "tags: [agents]\ntitle:", 1);
    let now = b"# AGENTS.md\r\n\r\nChanged outside.";
    let back = brought(&tagged, now).unwrap();
    assert!(back.contains("tags: [agents]\n"));
    assert!(back.contains("agent: [global/rule/AGENTS.md, crlf, open-end]\n"));
    assert_eq!(rendered(&back).unwrap(), now);
}

#[test]
fn a_name_that_could_leave_its_folder_or_break_the_card_is_refused() {
    for name in [
        "../escape.md",
        "/abs.md",
        "a//b.md",
        "C:\\x.md",
        "a,b.md",
        "x/./y.md",
        "",
    ] {
        assert_eq!(
            doc_of(GLOBAL, Kind::Rule, name, b"x\n"),
            Err(Refused::Name),
            "{name}"
        );
    }
    assert_eq!(
        doc_of("Claude Code", Kind::Rule, "a.md", b"x\n"),
        Err(Refused::Name)
    );
}

#[test]
fn a_new_name_hides_nothing_and_one_already_held_that_does_still_opens_and_changes() {
    for hidden in [
        "gpj.\u{202e}exe",
        "a\u{200b}.md",
        "a\u{2800}.md",
        "a\u{e0041}.md",
    ] {
        assert!(!new_name(hidden), "{hidden:?}");
        let body = doc_of(GLOBAL, Kind::Skill, hidden, b"x\n").unwrap();
        assert_eq!(Card::of(&body).unwrap().name, hidden);
        let changed = brought(&body, b"y\n").unwrap();
        assert_eq!(rendered(&changed).unwrap(), b"y\n");
    }
    for plain in ["a.md", "x/año nuevo.md", "日本語.md", "❤\u{fe0f}.md"] {
        assert!(new_name(plain), "{plain:?}");
    }
    assert!(!new_name("../a.md"));
}

#[test]
fn a_file_that_is_not_text_is_refused_rather_than_mangled() {
    assert_eq!(
        doc_of(GLOBAL, Kind::Skill, "logo.png", &[0x89, b'P', 0xff, 0xfe]),
        Err(Refused::NotText)
    );
}

#[test]
fn a_card_with_a_flag_this_tisty_does_not_know_is_not_read() {
    assert!(Card::of("---\nagent: [global/rule/a.md, utf16]\n---\nx\n").is_none());
    assert!(Card::of("---\nagent: global/hook/a.json\n---\nx\n").is_none());
}

#[test]
fn a_code_block_broken_by_an_edit_is_never_written() {
    let body = doc_of("claude-code", Kind::Rule, "hooks/notify.cmd", NOTIFY).unwrap();
    let broken = body.replace("```cmd", "the fence is gone");
    assert_eq!(rendered(&broken), Err(Refused::BrokenFence));
}

#[test]
fn the_odd_endings_a_file_can_have_still_come_back_whole() {
    let odd: [(&str, &[u8]); 5] = [
        ("x.json", b"x\r"),
        ("x.md", b"x\r"),
        ("x.md", b"\xef\xbb\xbf\xef\xbb\xbfa"),
        ("notes.`", b"plain\n"),
        ("x.sh", b"a\r\nb"),
    ];
    for (name, file) in odd {
        let body = doc_of(GLOBAL, Kind::Rule, name, file).unwrap();
        assert_eq!(rendered(&body).unwrap(), file, "{name}");
        let stored = crate::docs::settled(&body);
        assert_eq!(rendered(&stored).unwrap(), file, "{name} stored");
    }
}

#[test]
fn bringing_a_change_in_rewrites_only_the_cards_own_line() {
    let body = "---\nagent: global/rule/AGENTS.md\nnotes:\n  agent: kept as written\n---\nOld.\n";
    let back = brought(body, b"New.\n").unwrap();
    assert!(back.contains("\n  agent: kept as written\n"));
    assert!(back.ends_with("---\nNew.\n"));
}

#[test]
fn the_translator_and_the_engine_agree_on_what_a_card_is() {
    let addresses = [
        "global/rule/AGENTS.md",
        "[claude-code/skill/pdf/SKILL.md, crlf, bom]",
        "yo",
        "global/note/x.md",
        "Global/rule/x.md",
        "global/rule/",
        "[global/rule/x.md, odd]",
        "[global/rule/x.md, on-dev_aaaa1111, on-dev_bbbb2222]",
        "claude/rule/notes#1.md",
        "claude/rule/../CLAUDE.md",
        "claude/rule/a//b.md",
        "a-very-long-level-name-that-no-assistant-has-ever-had/rule/x.md",
    ];
    for address in addresses {
        let body = format!("---\n{KEY}: {address}\n---\nbody\n");
        let carded = tisty_markdown::front::carded(&body);
        assert_eq!(Card::of(&body).is_some(), carded, "{address}");
    }
}

const ON: &str = "dev_ab12cd34";

fn marked(flags: &str) -> String {
    format!("---\nagent: [claude/rule/CLAUDE.md{flags}]\ntitle: claude · CLAUDE.md\n---\nx\n")
}

fn device(id: &str) -> crate::event::DeviceId {
    crate::event::DeviceId(id.into())
}

#[test]
fn a_computer_mark_round_trips_byte_for_byte_with_the_other_flags() {
    let body = marked(&format!(", crlf, bom, open-end, on-{ON}"));
    let card = Card::of(&body).unwrap();
    assert_eq!(card.computer, Some(device(ON)));
    assert!(card.bom && card.open_end && card.endings == Endings::Crlf);
    assert_eq!(
        meant_for(&body, Some(&device(ON))).as_deref(),
        Some(body.as_str())
    );
}

#[test]
fn two_computer_marks_or_a_bad_one_make_a_card_unread() {
    assert!(Card::of(&marked(&format!(", on-{ON}, on-dev_other"))).is_none());
    assert!(Card::of(&marked(", on-")).is_none());
    assert!(Card::of(&marked(", on-DEV_AB")).is_none());
    assert!(Card::of(&marked(", on-dev ab")).is_none());
}

#[test]
fn meant_for_adds_and_removes_only_the_mark() {
    let plain = marked(", crlf");
    let on = meant_for(&plain, Some(&device(ON))).unwrap();
    assert_eq!(on, marked(&format!(", crlf, on-{ON}")));
    assert_eq!(meant_for(&on, None).unwrap(), plain);
    assert_eq!(meant_for(&plain, None).unwrap(), plain);
    let other = meant_for(&on, Some(&device("dev_other"))).unwrap();
    assert_eq!(other, marked(", crlf, on-dev_other"));
}

#[test]
fn bringing_a_change_in_keeps_the_computer_mark() {
    let body = marked(&format!(", on-{ON}"));
    let back = brought(&body, b"Changed outside.\n").unwrap();
    assert_eq!(Card::of(&back).unwrap().computer, Some(device(ON)));
    assert!(back.contains(&format!("on-{ON}")));
    assert_eq!(rendered(&back).unwrap(), b"Changed outside.\n");
}

#[test]
fn a_card_with_an_unknown_flag_beside_a_computer_mark_is_still_not_read() {
    assert!(Card::of(&marked(&format!(", on-{ON}, utf16"))).is_none());
}

fn stop_trigger() -> Trigger {
    Trigger {
        event: crate::agents::Event::Stop,
        tools: crate::agents::Tools::Any,
        timeout: 30,
        agents: vec!["codex".into(), "cursor".into()],
    }
}

#[test]
fn a_hook_document_reads_back_as_a_hook_card_with_its_trigger_and_script() {
    let body = hook_doc("done.sh", None, &stop_trigger(), "echo done\n").unwrap();
    let card = Card::of(&body).unwrap();
    assert_eq!(card.kind, Kind::Hook);
    assert_eq!(card.kind.word(), "hook");
    assert_eq!(card.level, GLOBAL);
    assert_eq!(card.name, "done.sh");
    assert_eq!(card.trigger, Some(stop_trigger()));
    assert_eq!(rendered(&body).unwrap(), b"echo done\n");
}

#[test]
fn a_hook_made_for_one_computer_keeps_the_mark() {
    let me = device(ON);
    let body = hook_doc("done.py", Some(&me), &stop_trigger(), "print(1)\n").unwrap();
    assert_eq!(Card::of(&body).unwrap().computer, Some(me));
}

#[test]
fn a_hook_card_with_a_bad_level_name_or_missing_trigger_is_not_a_card() {
    let body = hook_doc("done.sh", None, &stop_trigger(), "x\n").unwrap();
    let not_global = body.replace("global/hook", "codex/hook");
    let bad_name = body.replace("done.sh", "Done.exe");
    let lines = stop_trigger().lines();
    let without = body.replace(&lines, "");
    for broken in [not_global, bad_name, without] {
        assert!(Card::of(&broken).is_none(), "{broken}");
    }
}

#[test]
fn a_hook_is_refused_a_bad_name_and_never_made_from_a_file_on_disk() {
    assert_eq!(
        hook_doc("Done.sh", None, &stop_trigger(), "x\n"),
        Err(Refused::Name)
    );
    assert_eq!(
        hook_doc("done.exe", None, &stop_trigger(), "x\n"),
        Err(Refused::Name)
    );
    assert_eq!(
        doc_of(GLOBAL, Kind::Hook, "done.sh", b"x\n"),
        Err(Refused::Name)
    );
}

#[test]
fn a_hook_script_without_a_final_newline_and_with_crlf_comes_back_byte_for_byte() {
    for script in ["a\r\nb", "no end", "a\nb\n"] {
        let body = hook_doc("x.ps1", None, &stop_trigger(), script).unwrap();
        assert_eq!(rendered(&body).unwrap(), script.as_bytes(), "{script:?}");
    }
}

#[test]
fn leveled_changes_only_the_level_of_the_agent_line() {
    let body = marked(&format!(", crlf, on-{ON}")).replace("claude/rule", "codex/skill");
    let now = leveled(&body, "global").unwrap();
    assert_eq!(
        now,
        marked(&format!(", crlf, on-{ON}")).replace("claude/rule", "global/skill")
    );
    assert_eq!(Card::of(&now).unwrap().level, "global");
    assert_eq!(leveled(&now, "codex").unwrap(), body);
}

#[test]
fn leveled_refuses_an_unknown_level_and_a_document_without_a_card() {
    let body = marked("");
    assert!(leveled(&body, "Bad Level").is_none());
    assert!(leveled(&body, "a/b").is_none());
    assert!(leveled(&body, "").is_none());
    assert!(leveled("no card here\n", "global").is_none());
}

#[test]
fn the_agent_key_alone_claims_a_document_in_any_case_or_quoted_or_with_any_value() {
    for body in [
        "---\nagent: claude/rule/CLAUDE.md\n---\n# Rule\n",
        "---\nAgent: claude/rule/CLAUDE.md\n---\n# Rule\n",
        "---\nAGENT: x\n---\n# Rule\n",
        "---\n\"agent\": claude/rule/CLAUDE.md\n---\n# Rule\n",
        "---\n'agent': x\n---\n# Rule\n",
        "---\ntitle: Mine\nagent:\n---\n# Rule\n",
        "\u{feff}---\nagent: x\n---\n# Rule\n",
        "---\r\nagent: x\r\n---\r\n# Rule\r\n",
    ] {
        assert!(claimed(body), "{body:?}");
    }
}

#[test]
fn an_invalid_card_or_a_block_too_large_to_read_is_still_claimed() {
    let broken = "---\nagent: not an address at all\nzzz: crlf\n---\n# Rule\n";
    assert!(Card::of(broken).is_none());
    assert!(claimed(broken));
    let many: String = (0..40).map(|n| format!("k{n}: v\n")).collect();
    let crowded = format!("---\n{many}agent: claude/rule/CLAUDE.md\n---\n# Rule\n");
    assert!(front::fields(&crowded).is_empty(), "too many keys to read");
    assert!(claimed(&crowded));
    let wide = format!(
        "---\nnote: {}\nagent: claude/rule/CLAUDE.md\n---\n# Rule\n",
        "x".repeat(front::BLOCK_AT_MOST)
    );
    assert!(front::fields(&wide).is_empty(), "block past the readable");
    assert!(claimed(&wide));
}

#[test]
fn the_agent_key_only_nested_or_in_the_text_claims_nothing() {
    for body in [
        "# Notes\n\nagent: claude/rule/CLAUDE.md\n",
        "---\ntitle: Mine\n---\nagent: claude/rule/CLAUDE.md\n",
        "---\ntitle: Mine\nmeta:\n  agent: claude/rule/CLAUDE.md\n---\n# Notes\n",
        "---\ntitle: Mine\nmeta:\n\tagent: x\n---\n# Notes\n",
        "---\ntags:\n  - agent\n---\n# Notes\n",
        "---\ntitle: agent: claude/rule/CLAUDE.md\n---\n# Notes\n",
        "---\nagents: x\n---\n# Notes\n",
        "---\ntisty-agent: x\n---\n# Notes\n",
        "# Notes\n\n---\nagent: x\n---\n",
        "---\n\nagent: x\n---\n# Notes\n",
        "---\nagent: never closed\n# Notes\n",
        "",
    ] {
        assert!(!claimed(body), "{body:?}");
    }
}

fn saved_with_crlf(body: &str) -> String {
    body.replace("\r\n", "\n").replace('\n', "\r\n")
}

#[test]
fn a_file_with_no_last_line_end_gets_none_back_once_its_document_is_saved_with_crlf() {
    let script = "one\r\nexit 0";
    let hook = hook_doc("done.ps1", None, &stop_trigger(), script).unwrap();
    let rule = doc_of("codex", Kind::Rule, "AGENTS.md", script.as_bytes()).unwrap();
    for body in [hook, rule] {
        assert_eq!(rendered(&body).unwrap(), script.as_bytes());
        assert_eq!(
            rendered(&saved_with_crlf(&body)).unwrap(),
            script.as_bytes()
        );
    }
    let plain = hook_doc("done.sh", None, &stop_trigger(), "one\nexit 0").unwrap();
    assert_eq!(rendered(&saved_with_crlf(&plain)).unwrap(), b"one\nexit 0");
}

#[test]
fn a_last_carriage_return_of_the_file_itself_stays_until_its_document_is_saved_with_crlf() {
    let file = b"one\r\ntwo\r";
    let body = doc_of("codex", Kind::Rule, "AGENTS.md", file).unwrap();
    assert_eq!(rendered(&body).unwrap(), file);
    let mixed = doc_of("codex", Kind::Rule, "AGENTS.md", b"one\r\ntwo\nend").unwrap();
    let saved = rendered(&saved_with_crlf(&mixed)).unwrap();
    assert!(saved.ends_with(b"end"));
}
