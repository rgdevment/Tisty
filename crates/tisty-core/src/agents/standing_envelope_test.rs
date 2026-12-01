use super::*;

const COPILOT: &str = "---\napplyTo: \"**\"\n---\n";
const ANTIGRAVITY: &str = "---\ntrigger: always_on\n---\n";

fn enveloped_target(room: &Room, file: &str, said: &str, envelope: Option<&'static str>) -> Target {
    let mut target = room.target(file, vec![rule(GLOBAL, "style.md", said)]);
    target.envelope = envelope;
    target
}

fn raw(target: &Target) -> Vec<u8> {
    std::fs::read(&target.at).unwrap()
}

#[test]
fn copilot_and_antigravity_get_their_envelope_and_claude_and_gemini_get_the_body_alone() {
    let mut room = room();
    for (file, envelope, head) in [
        (
            ".copilot/instructions/style.instructions.md",
            Some(COPILOT),
            COPILOT,
        ),
        (
            ".gemini/config/rules/style.md",
            Some(ANTIGRAVITY),
            ANTIGRAVITY,
        ),
        (".claude/rules/style.md", None, ""),
        (".gemini/shared-style.md", None, ""),
    ] {
        let target = enveloped_target(&room, file, "Spanish.\n", envelope);
        assert_eq!(room.round(std::slice::from_ref(&target)), [Standing::Wrote]);
        assert_eq!(
            raw(&target),
            format!("{head}Spanish.\n").into_bytes(),
            "{file}"
        );
        assert_eq!(
            room.round(std::slice::from_ref(&target)),
            [Standing::UpToDate],
            "{file}"
        );
    }
}

#[test]
fn bringing_a_copy_back_gives_the_text_without_the_envelope() {
    let mut room = room();
    for (file, envelope) in [(".x/a.md", COPILOT), (".x/b.md", ANTIGRAVITY)] {
        let target = enveloped_target(&room, file, "Spanish.\n", Some(envelope));
        room.round(std::slice::from_ref(&target));
        std::fs::write(&target.at, format!("{envelope}Spanish always.\n")).unwrap();

        assert!(matches!(
            room.round(std::slice::from_ref(&target))[0],
            Standing::Outside { piece: Some(0), .. }
        ));
        let body = bring(&room.ledger, &target, 0).unwrap();
        assert_eq!(body, rule(GLOBAL, "style.md", "Spanish always.\n"));
        assert!(!body.contains("applyTo") && !body.contains("trigger"));
    }
}

#[test]
fn a_copy_without_an_envelope_is_brought_as_it_is() {
    let mut room = room();
    let target = enveloped_target(&room, ".claude/rules/style.md", "Spanish.\n", None);
    room.round(std::slice::from_ref(&target));
    std::fs::write(&target.at, "Spanish always.\n").unwrap();

    assert_eq!(
        bring(&room.ledger, &target, 0).unwrap(),
        rule(GLOBAL, "style.md", "Spanish always.\n")
    );
}

#[test]
fn an_envelope_edited_on_disk_is_a_change_from_outside_and_cannot_be_brought() {
    let mut room = room();
    let target = enveloped_target(&room, ".x/style.md", "Spanish.\n", Some(COPILOT));
    room.round(std::slice::from_ref(&target));
    let edited = "---\napplyTo: \"src/**\"\n---\nSpanish.\n";
    std::fs::write(&target.at, edited).unwrap();

    assert!(matches!(
        room.round(std::slice::from_ref(&target))[0],
        Standing::Outside { .. }
    ));
    assert_eq!(bring(&room.ledger, &target, 0), Err(Refused::Unattributed));

    let changed = enveloped_target(&room, ".x/style.md", "Spanish, more.\n", Some(COPILOT));
    assert!(matches!(
        room.round(std::slice::from_ref(&changed))[0],
        Standing::Both { .. }
    ));
    assert_eq!(raw(&changed), edited.as_bytes());
}

#[test]
fn an_envelope_taken_off_on_disk_is_a_change_from_outside_and_cannot_be_brought() {
    let mut room = room();
    let target = enveloped_target(&room, ".x/style.md", "Spanish.\n", Some(ANTIGRAVITY));
    room.round(std::slice::from_ref(&target));
    std::fs::write(&target.at, "Spanish.\n").unwrap();

    assert!(matches!(
        room.round(std::slice::from_ref(&target))[0],
        Standing::Outside { .. }
    ));
    assert_eq!(bring(&room.ledger, &target, 0), Err(Refused::Unattributed));
    assert_eq!(raw(&target), b"Spanish.\n");
}

#[test]
fn a_body_that_starts_with_front_matter_is_not_written_for_an_agent_with_an_envelope() {
    let mut room = room();
    let said = "---\nname: mine\n---\nSpanish.\n";
    for (file, envelope) in [
        (".copilot/x.md", COPILOT),
        (".gemini/config/rules/x.md", ANTIGRAVITY),
    ] {
        let target = enveloped_target(&room, file, said, Some(envelope));
        assert_eq!(wanted(&target), Err((0, Refused::Fronted)));
        assert_eq!(
            room.round(std::slice::from_ref(&target)),
            [Standing::Broken {
                piece: 0,
                why: Refused::Fronted
            }]
        );
        assert!(!target.at.exists(), "{file}");
        assert_eq!(
            overwrite(room.data.path(), &mut room.ledger, &target),
            Err(Refused::Fronted)
        );
    }
}

#[test]
fn a_body_with_front_matter_after_a_bom_is_not_written_either() {
    let mut room = room();
    let target = enveloped_target(
        &room,
        ".copilot/x.md",
        "\u{feff}---\nname: mine\n---\nSpanish.\n",
        Some(COPILOT),
    );
    assert_eq!(
        room.round(std::slice::from_ref(&target)),
        [Standing::Broken {
            piece: 0,
            why: Refused::Fronted
        }]
    );
    assert!(!target.at.exists());
}

#[test]
fn a_body_that_starts_with_front_matter_is_written_as_it_is_where_there_is_no_envelope() {
    let mut room = room();
    let said = "---\nname: mine\n---\nSpanish.\n";
    let target = enveloped_target(&room, ".claude/rules/x.md", said, None);
    assert_eq!(room.round(std::slice::from_ref(&target)), [Standing::Wrote]);
    assert_eq!(raw(&target), said.as_bytes());
}

#[test]
fn a_body_with_a_rule_line_that_only_looks_like_dashes_is_not_front_matter() {
    let mut room = room();
    let target = enveloped_target(
        &room,
        ".copilot/x.md",
        "Spanish.\n---\nMore.\n",
        Some(COPILOT),
    );
    assert_eq!(room.round(std::slice::from_ref(&target)), [Standing::Wrote]);
    assert_eq!(
        raw(&target),
        format!("{COPILOT}Spanish.\n---\nMore.\n").into_bytes()
    );
}

#[test]
fn a_body_with_crlf_gets_the_envelope_with_crlf() {
    let mut room = room();
    for (file, envelope, head) in [
        (".x/a.md", COPILOT, "---\r\napplyTo: \"**\"\r\n---\r\n"),
        (
            ".x/b.md",
            ANTIGRAVITY,
            "---\r\ntrigger: always_on\r\n---\r\n",
        ),
    ] {
        let target = enveloped_target(&room, file, "One.\r\nTwo.\r\n", Some(envelope));
        assert_eq!(room.round(std::slice::from_ref(&target)), [Standing::Wrote]);
        assert_eq!(raw(&target), format!("{head}One.\r\nTwo.\r\n").into_bytes());
        assert_eq!(
            room.round(std::slice::from_ref(&target)),
            [Standing::UpToDate]
        );
        std::fs::write(&target.at, format!("{head}One.\r\nTwo, more.\r\n")).unwrap();
        assert_eq!(
            bring(&room.ledger, &target, 0).unwrap(),
            rule(GLOBAL, "style.md", "One.\r\nTwo, more.\r\n")
        );
    }
}

#[test]
fn a_body_with_a_bom_keeps_the_bom_first_and_then_the_envelope() {
    let mut room = room();
    let target = enveloped_target(&room, ".x/style.md", "\u{feff}Spanish.\n", Some(COPILOT));
    assert_eq!(room.round(std::slice::from_ref(&target)), [Standing::Wrote]);
    let mut want = b"\xEF\xBB\xBF".to_vec();
    want.extend_from_slice(COPILOT.as_bytes());
    want.extend_from_slice(b"Spanish.\n");
    assert_eq!(raw(&target), want);
    assert_eq!(
        room.round(std::slice::from_ref(&target)),
        [Standing::UpToDate]
    );

    let mut edited = want.clone();
    edited.extend_from_slice(b"More.\n");
    std::fs::write(&target.at, &edited).unwrap();
    let body = bring(&room.ledger, &target, 0).unwrap();
    assert!(body.ends_with("Spanish.\nMore.\n"), "{body:?}");
    assert!(!body.contains("applyTo"));
}

#[test]
fn a_blank_rule_never_writes_the_envelope_alone() {
    let mut room = room();
    for said in ["", "\n\n", "  \n"] {
        let target = enveloped_target(&room, ".x/style.md", said, Some(COPILOT));
        assert_eq!(room.round(std::slice::from_ref(&target)), [Standing::Empty]);
        assert!(!target.at.exists(), "{said:?}");
    }
}

#[test]
fn a_rule_that_goes_blank_leaves_the_file_with_its_envelope_untouched() {
    let mut room = room();
    let target = enveloped_target(&room, ".x/style.md", "Spanish.\n", Some(COPILOT));
    room.round(std::slice::from_ref(&target));
    let blank = enveloped_target(&room, ".x/style.md", "\n", Some(COPILOT));

    assert_eq!(room.round(std::slice::from_ref(&blank)), [Standing::Empty]);
    assert_eq!(raw(&target), format!("{COPILOT}Spanish.\n").into_bytes());
}

#[test]
fn a_file_by_hand_that_differs_is_asked_about_and_one_that_matches_the_envelope_agrees() {
    let mut room = room();
    let target = enveloped_target(&room, ".x/style.md", "Spanish.\n", Some(COPILOT));
    std::fs::create_dir_all(target.at.parent().unwrap()).unwrap();
    std::fs::write(&target.at, "By hand.\n").unwrap();
    assert_eq!(
        room.round(std::slice::from_ref(&target)),
        [Standing::Both {
            now: b"By hand.\n".to_vec()
        }]
    );
    assert_eq!(raw(&target), b"By hand.\n");

    std::fs::write(&target.at, format!("{COPILOT}Spanish.\n")).unwrap();
    assert!(matches!(
        room.round(std::slice::from_ref(&target))[0],
        Standing::Agreed | Standing::UpToDate
    ));
    assert_eq!(raw(&target), format!("{COPILOT}Spanish.\n").into_bytes());
}

#[test]
fn a_file_in_a_distro_with_an_envelope_is_written_with_lf_and_no_bom() {
    let mut room = room();
    let mut target = enveloped_target(&room, ".x/style.md", "\u{feff}One.\r\n", Some(COPILOT));
    target.distro = true;
    assert_eq!(room.round(std::slice::from_ref(&target)), [Standing::Wrote]);
    assert_eq!(raw(&target), format!("{COPILOT}One.\n").into_bytes());
}
