use tisty_markdown::front::{self, title, titled_as};

#[test]
fn a_title_with_both_quotes_is_written_as_yaml_and_reads_back_as_written() {
    let name = "Mario's \"cosas\"";
    let out = titled_as("---\ntitle: Viejo\n---\n", name).unwrap();
    assert_eq!(out, "---\ntitle: 'Mario''s \"cosas\"'\n---\n");
    assert_eq!(title(&out).as_deref(), Some(name));
}

#[test]
fn a_backslash_in_a_title_is_kept_literal_as_yaml_reads_it() {
    let name = r"C:\new: docs";
    let out = titled_as("---\ntitle: Viejo\n---\n", name).unwrap();
    assert_eq!(out, "---\ntitle: 'C:\\new: docs'\n---\n");
    assert_eq!(title(&out).as_deref(), Some(name));
}

#[test]
fn a_language_is_read_in_its_usual_case() {
    assert_eq!(
        front::lang("---\nlang: ES\n---\n# a").as_deref(),
        Some("es")
    );
    assert_eq!(
        front::lang("---\nlang: pt_br\n---\n# a").as_deref(),
        Some("pt-BR")
    );
    assert_eq!(
        front::lang("---\nLang: \"zh-hant-tw\"\n---\n# a").as_deref(),
        Some("zh-Hant-TW")
    );
    assert_eq!(
        front::lang("---\nlang: es-419\n---\n# a").as_deref(),
        Some("es-419")
    );
}

#[test]
fn what_is_not_a_language_names_none() {
    for said in ["Spanish", "e", "es-", "es-CL-x", "1a", "es CL"] {
        assert_eq!(
            front::lang(&format!("---\nlang: {said}\n---\n# a")),
            None,
            "{said}"
        );
    }
    assert_eq!(front::lang("# lang: es"), None);
}

#[test]
fn setting_a_property_rewrites_its_line_or_adds_it_last_and_leaves_the_rest() {
    assert_eq!(
        front::with_field("---\nlang: es\npaper: letter\n---\n# a\n", "lang", "en"),
        "---\nlang: en\npaper: letter\n---\n# a\n"
    );
    assert_eq!(
        front::with_field("---\npaper: letter\n---\n# a\n", "lang", "en"),
        "---\npaper: letter\nlang: en\n---\n# a\n"
    );
    assert_eq!(
        front::with_field("# a\n", "lang", "en"),
        "---\nlang: en\n---\n# a\n"
    );
    assert_eq!(
        front::with_field("\u{feff}# a\n", "lang", "en"),
        "\u{feff}---\nlang: en\n---\n# a\n"
    );
}

#[test]
fn taking_a_property_out_leaves_the_rest_and_the_block_goes_with_its_last() {
    assert_eq!(
        front::without_field("---\nlang: es\npaper: letter\n---\n# a\n", "paper"),
        "---\nlang: es\n---\n# a\n"
    );
    assert_eq!(
        front::without_field("---\nsheets: on\n---\n\n# a\n", "sheets"),
        "# a\n"
    );
    assert_eq!(front::without_field("# a\n", "paper"), "# a\n");
}

#[test]
fn a_property_taken_out_takes_its_listed_values_with_it() {
    assert_eq!(
        front::without_field(
            "---\ntags: [a]\npaper:\n  - letter\nlang: es\n---\n# a\n",
            "paper"
        ),
        "---\ntags: [a]\nlang: es\n---\n# a\n"
    );
}

#[test]
fn the_paper_and_the_sheets_are_read_as_the_window_reads_them() {
    let laid = front::laid("---\npaper: Letter\nsheets: on\norientation: landscape\n---\n# a");
    assert_eq!(
        laid,
        front::Laid {
            paper: Some("letter"),
            sheets: true,
            landscape: true,
            design: None,
        }
    );
    // Lying across only means something while the sheets are laid, and a paper the window lacks is no paper.
    let loose = front::laid("---\npaper: A0\norientation: landscape\n---\n# a");
    assert_eq!(loose, front::Laid::default());
}

#[test]
fn a_design_is_read_in_any_capitals_with_or_without_sheets_and_one_nobody_knows_is_none() {
    for one in front::DESIGNS {
        let said = format!("---\ndesign: {}\n---\n# a", one.to_uppercase());
        assert_eq!(front::laid(&said).design.as_deref(), Some(one));
    }
    for own in ["own", "own/arena/vino/cafe/source_serif", "own/arena"] {
        let said = format!("---\ndesign: {own}\n---\n# a");
        assert_eq!(front::laid(&said).design.as_deref(), Some(own));
    }
    for none in [
        "tisty",
        "pergamino",
        "3",
        "own/#ff0000",
        "own/a/b/c/d/e",
        "ownx/arena",
    ] {
        assert_eq!(
            front::laid(&format!("---\ndesign: {none}\n---\n# a")).design,
            None
        );
    }
}

#[test]
fn the_notes_view_and_the_brainstorm_are_asked_by_their_own_words_in_any_capitals() {
    let both = "---\nview: Notes\nbrainstorm: ON\n---\n# Ideas";
    assert!(front::noted(both));
    assert!(front::brainstorm(both));
    let neither = "---\nview: list\nbrainstorm: off\n---\n# Ideas";
    assert!(!front::noted(neither));
    assert!(!front::brainstorm(neither));
    assert!(!front::brainstorm("# Ideas\n\nbrainstorm: on\n"));
}

#[test]
fn a_diary_is_asked_by_its_own_word_in_any_capitals_and_only_in_the_properties() {
    assert!(front::diary("---\ndiary: On\n---\n# Diario 2026"));
    assert!(!front::diary("---\ndiary: off\n---\n# Diario 2026"));
    assert!(!front::diary("---\nbrainstorm: on\n---\n# Diario 2026"));
    assert!(!front::diary("# Diario 2026\n\ndiary: on\n"));
}

fn limit(name: &str) -> usize {
    let contract: serde_json::Value =
        serde_json::from_str(tisty_contracts::CONTRACT).expect("the contract is JSON");
    contract["contracts"]["front_matter"]["values"][name]
        .as_u64()
        .expect("a limit the contract names") as usize
}

#[test]
fn a_block_is_read_up_to_the_bytes_the_contract_gives_it() {
    let frame = "---\ntitle: a\n#\n---\n".len();
    let sized = |bytes: usize| format!("---\ntitle: a\n#{}\n---\n", "x".repeat(bytes - frame));
    let at_most = limit("block_bytes_at_most");
    assert_eq!(sized(at_most).len(), at_most);
    assert_eq!(title(&sized(at_most)).as_deref(), Some("a"));
    assert_eq!(title(&sized(at_most + 1)), None);
    assert_eq!(title(sized(at_most + 1).trim_end()).as_deref(), Some("a"));
    assert_eq!(title(sized(at_most + 2).trim_end()), None);
}

#[test]
fn a_block_is_read_up_to_the_properties_the_contract_gives_it() {
    let keyed = |keys: usize| {
        let others: String = (1..keys).map(|one| format!("k{one}: v\n")).collect();
        format!("---\ntitle: a\n{others}---\n")
    };
    let at_most = limit("properties_at_most");
    assert_eq!(title(&keyed(at_most)).as_deref(), Some("a"));
    assert_eq!(title(&keyed(at_most + 1)), None);
}

#[test]
fn a_value_is_read_up_to_the_characters_the_contract_gives_it() {
    // One emoji is one character but more than one byte, so counting bytes reads less than the contract says.
    let said = |characters: usize| format!("---\ntitle: 😀{}\n---\n", "x".repeat(characters - 1));
    let at_most = limit("value_characters_at_most");
    assert_eq!(
        title(&said(at_most)).map(|one| one.chars().count()),
        Some(at_most)
    );
    assert_eq!(title(&said(at_most + 1)), None);
}

#[test]
fn the_flag_naming_a_computer_reads_only_when_it_is_a_plain_device_id() {
    assert_eq!(
        front::agent_computer("on-dev_ab12cd34"),
        Some("dev_ab12cd34")
    );
    for flag in [
        "on-",
        "on-Dev_AB",
        "on-dev ab",
        "on-dev/ab",
        "dev_ab12cd34",
        "crlf",
    ] {
        assert_eq!(front::agent_computer(flag), None, "{flag}");
    }
    assert_eq!(
        front::agent_computer(&format!("on-{}", "a".repeat(49))),
        None
    );
}

#[test]
fn a_card_marked_for_a_computer_is_still_a_card() {
    let marked = "---\nagent: [claude/rule/CLAUDE.md, crlf, on-dev_ab12cd34]\n---\nx\n";
    assert!(front::carded(marked));
    let odd = "---\nagent: [claude/rule/CLAUDE.md, on-Dev]\n---\nx\n";
    assert!(!front::carded(odd));
}

fn mended(inner: &str) -> front::Mended {
    front::yaml_mended(&format!("---\n{inner}---\n"))
}

#[test]
fn a_value_yaml_would_refuse_or_cut_is_put_in_single_quotes() {
    let cases = [
        (
            "description: a VM (`tvm`: Ubuntu)",
            "description: 'a VM (`tvm`: Ubuntu)'",
        ),
        ("description: `tvm` runs it", "description: '`tvm` runs it'"),
        ("description: @here now", "description: '@here now'"),
        ("description: %TAG x", "description: '%TAG x'"),
        ("description: , lead", "description: ', lead'"),
        ("description: # all comment", "description: '# all comment'"),
        ("description: - x", "description: '- x'"),
        (
            "description: \"Use\" when asked",
            "description: '\"Use\" when asked'",
        ),
        ("description: 'unclosed", "description: '''unclosed'"),
        ("description: it's: odd", "description: 'it''s: odd'"),
        ("description: a #b", "description: 'a #b'"),
        ("description: ends with:", "description: 'ends with:'"),
        ("key:value", "key: 'value'"),
        (
            "description: con acento: ñandú `x`",
            "description: 'con acento: ñandú `x`'",
        ),
    ];
    for (given, wanted) in cases {
        let out = mended(&format!("{given}\n"));
        assert_eq!(out.text, format!("---\n{wanted}\n---\n"), "{given}");
        assert_eq!(out.quoted.len(), 1, "{given}");
        assert!(out.unread.is_empty(), "{given}");
    }
}

#[test]
fn a_value_yaml_reads_as_written_is_never_touched() {
    let cases = [
        "name: pr",
        "description: Opens `a` PR, with é",
        "description: 50% done",
        "description: C# is fine",
        "a: true",
        "a: 3",
        "a: [a, b]",
        "a: {x: 1}",
        "a: >",
        "a: |",
        "a: &anchor value",
        "a: *anchor",
        "a: !tag value",
        "a: 'it''s'",
        "a: \"a \\\" b\"",
        "a: \"quoted\" # a note",
        "a: 'quoted'   # a note",
        "a:",
        "# a comment",
        "a: -x",
        "list:\n  - one\n  - two",
        "a: first part\n  second part: still it",
        "a: >\n  folded: text\n  more",
    ];
    for given in cases {
        let out = mended(&format!("{given}\n"));
        assert_eq!(out.text, format!("---\n{given}\n---\n"), "{given}");
        assert!(out.quoted.is_empty(), "{given}");
        assert!(out.unread.is_empty(), "{given}");
    }
}

#[test]
fn line_endings_and_the_lines_around_a_mended_value_are_kept() {
    let out =
        front::yaml_mended("---\r\nname: pr\r\ndescription: a: b\r\nother: c\r\n---\r\nBody\r\n");
    assert_eq!(
        out.text,
        "---\r\nname: pr\r\ndescription: 'a: b'\r\nother: c\r\n---\r\nBody\r\n"
    );
    assert_eq!(out.quoted, ["description"]);
}

#[test]
fn a_line_with_no_colon_is_reported_and_left_alone() {
    let out = mended("name: pr\nthis is not a key\ndescription: ok\n");
    assert_eq!(
        out.text,
        "---\nname: pr\nthis is not a key\ndescription: ok\n---\n"
    );
    assert_eq!(out.unread, ["this is not a key"]);
    assert!(out.quoted.is_empty());
}

#[test]
fn only_the_top_level_lines_between_the_fences_are_mended() {
    let out = front::yaml_mended("---\na:\n  b: c: d\n---\n");
    assert_eq!(out.text, "---\na:\n  b: c: d\n---\n");
    assert!(out.quoted.is_empty());
}

#[test]
fn a_comment_after_a_setting_stays_a_comment_and_only_prose_is_quoted_at_a_hash() {
    let block =
        "---\nmodel: haiku # cheap\nargument-hint: # none\ndescription: use C # and more\n---\n";
    let out = front::yaml_mended(block);
    assert_eq!(
        out.text,
        "---\nmodel: haiku # cheap\nargument-hint: # none\ndescription: 'use C # and more'\n---\n"
    );
    assert_eq!(out.quoted, vec!["description".to_string()]);
}

#[test]
fn a_line_whose_colon_is_no_key_is_unread_not_given_a_key() {
    let out = front::yaml_mended("---\nhttps://x.y\nname:app\n---\n");
    assert_eq!(out.text, "---\nhttps://x.y\nname: 'app'\n---\n");
    assert_eq!(out.unread, vec!["https://x.y".to_string()]);
}

#[test]
fn a_kind_line_names_a_plugin_s_type_in_lowercase() {
    assert_eq!(
        front::kinds("---\nkind: Acme/Invoice\n---\n# Factura"),
        ["acme/invoice"]
    );
    assert_eq!(
        front::kinds("---\nKIND: acme/invoice-2\n---\n# Factura"),
        ["acme/invoice-2"]
    );
}

#[test]
fn several_kind_values_are_each_kept_once_in_one_order() {
    let body =
        "---\nkind: [zeta/ticket, acme/note, \"acme/note\"]\nkind: acme/invoice\n---\n# Muchos";
    assert_eq!(
        front::kinds(body),
        ["acme/invoice", "acme/note", "zeta/ticket"]
    );
    assert_eq!(
        front::kinds("---\nkind:\n  - b/two\n  - a/one\n---\n# Lista"),
        ["a/one", "b/two"]
    );
}

#[test]
fn a_kind_that_is_not_a_plugin_s_type_is_not_one() {
    for bad in [
        "plain",
        "/name",
        "plugin/",
        "a/b/c",
        "Bad Plugin/name",
        "acme/in voice",
        "acme/in_voice",
        "acme/ñandú",
        "",
    ] {
        let body = format!("---\nkind: \"{bad}\"\n---\n# Mala");
        assert!(front::kinds(&body).is_empty(), "{bad:?}");
    }
    let long = "x".repeat(41);
    assert!(front::kinds(&format!("---\nkind: {long}/a\n---\n")).is_empty());
    assert!(front::kinds(&format!("---\nkind: a/{long}\n---\n")).is_empty());
    let edge = "x".repeat(40);
    assert_eq!(
        front::kinds(&format!("---\nkind: {edge}/{edge}\n---\n")).len(),
        1
    );
}

#[test]
fn a_kind_line_outside_the_front_matter_marks_nothing() {
    assert!(front::kinds("# Nota\n\nkind: acme/invoice\n").is_empty());
    assert!(front::kinds("").is_empty());
    assert!(front::kinds("---\ntitle: x\n---\n# Sin tipo").is_empty());
    assert_eq!(
        front::kinds("---\nkind: acme/ok, nope\n---\n"),
        Vec::<String>::new(),
        "one word is one value: a comma list needs its brackets"
    );
}
