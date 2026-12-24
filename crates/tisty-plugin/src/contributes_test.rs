use super::*;
use crate::manifest;

const ALL: &str = r#"{"id":"ui.commands","why":"It needs it.","required":true},{"id":"ui.views","why":"It needs it.","required":true},
    {"id":"ui.bars","why":"It needs it.","required":true},{"id":"ui.blocks","why":"It needs it.","required":true}"#;

fn manifest_with(permissions: &str, contributes: &str) -> Result<manifest::Manifest, Refusal> {
    let bytes = format!(
        r#"{{"id":"kanban-board","name":"Kanban","version":"1.0.0","api":"1.0.0",
        "description":"A board.","author":{{"name":"Ana","url":"https://example.com"}},"repository":"https://example.com/kanban","license":"MIT","tisty":">=1.0.0","platforms":["windows","macos","linux"],
        "permissions":[{permissions}],"contributes":{contributes}}}"#
    );
    manifest::read(bytes.as_bytes())
}

fn read_all(contributes: &str) -> Result<Contributes, Refusal> {
    manifest_with(ALL, contributes).map(|one| one.contributes)
}

fn bad_one(result: Result<Contributes, Refusal>, kind: &'static str) {
    match result {
        Err(Refusal::BadContribution { kind: got, .. }) => assert_eq!(got, kind),
        other => panic!("expected a bad contribution, got {other:?}"),
    }
}

fn command(id: &str) -> String {
    format!(r#"{{"commands":[{{"id":"{id}","title":"Do"}}]}}"#)
}

fn view(extra: &str) -> String {
    format!(
        r#"{{"views":[{{"id":"board","title":"Board","icon":"kanban","entry":"board.html"{extra}}}]}}"#
    )
}

fn view_with(field: &str, value: &str) -> String {
    let mut fields = vec![
        ("id", "board"),
        ("title", "Board"),
        ("icon", "kanban"),
        ("entry", "board.html"),
    ];
    for one in &mut fields {
        if one.0 == field {
            one.1 = value;
        }
    }
    let body: Vec<String> = fields
        .iter()
        .map(|(name, text)| format!(r#""{name}":"{text}""#))
        .collect();
    format!(r#"{{"views":[{{{}}}]}}"#, body.join(","))
}

fn block(language: &str) -> String {
    format!(r#"{{"blocks":[{{"language":"{language}","title":"Chart","entry":"chart.html"}}]}}"#)
}

#[test]
fn a_valid_contributes_with_all_four_kinds_parses_and_keeps_order() {
    let got = read_all(
        r#"{"commands":[{"id":"zeta","title":"Z"},{"id":"alpha","title":"A"}],
        "views":[{"id":"two","title":"Two","icon":"grid","entry":"v/two.html"},
                 {"id":"one","title":"One","icon":"bolt","entry":"one.html"}],
        "bars":[{"id":"go","title":"Go","where":"doc","command":"alpha"},
                {"id":"run","title":"Run","where":"task","command":"zeta"}],
        "blocks":[{"language":"kanban-board:main","title":"Main","entry":"main.html"},
                  {"language":"kanban-board:chart","title":"Chart","entry":"chart.html"}]}"#,
    )
    .unwrap();

    let ids = |all: Vec<&str>| all.iter().map(|one| (*one).to_owned()).collect::<Vec<_>>();
    assert_eq!(
        ids(got.commands.iter().map(|one| one.id.as_str()).collect()),
        ["zeta", "alpha"]
    );
    assert_eq!(
        ids(got.views.iter().map(|one| one.id.as_str()).collect()),
        ["two", "one"]
    );
    assert_eq!(got.views[0].icon, "grid");
    assert_eq!(got.views[0].entry, "v/two.html");
    assert_eq!(got.bars[0].at, Bar::Doc);
    assert_eq!(got.bars[1].at, Bar::Task);
    assert_eq!(got.bars[1].command.as_deref(), Some("zeta"));
    assert_eq!(
        ids(got.blocks.iter().map(|one| one.language.as_str()).collect()),
        ["kanban-board:main", "kanban-board:chart"]
    );
    assert!(!got.is_empty());
}

#[test]
fn a_manifest_without_contributes_is_refused() {
    let bytes = br#"{"id":"kanban-board","name":"Kanban","version":"1.0.0","api":"1.0.0",
        "description":"A board.","author":{"name":"Ana","url":"https://example.com"},
        "repository":"https://example.com/kanban","license":"MIT","tisty":">=1.0.0",
        "platforms":["windows","macos","linux"],"permissions":[]}"#;

    assert_eq!(
        manifest::read(bytes),
        Err(Refusal::MissingField("contributes".to_owned()))
    );
}

#[test]
fn an_empty_contributes_object_is_empty_and_needs_no_permission() {
    let manifest = manifest_with("", "{}").unwrap();

    assert!(manifest.contributes.is_empty());
}

#[test]
fn each_kind_without_its_permission_is_refused() {
    let cases = [
        (command("go"), "commands", "ui.commands"),
        (view(""), "views", "ui.views"),
        (
            r#"{"bars":[{"id":"go","title":"Go","where":"doc","command":"go"}]}"#.to_owned(),
            "bars",
            "ui.bars",
        ),
        (block("kanban-board"), "blocks", "ui.blocks"),
    ];
    for (contributes, kind, permission) in cases {
        assert_eq!(
            manifest_with("", &contributes).map(|one| one.contributes),
            Err(Refusal::ContributionUnasked { kind, permission }),
            "{kind}"
        );
    }
}

#[test]
fn another_ui_permission_does_not_stand_in_for_the_one_asked() {
    assert_eq!(
        manifest_with(
            r#"{"id":"ui.views","why":"It needs it.","required":true}"#,
            &command("go")
        )
        .map(|one| one.contributes),
        Err(Refusal::ContributionUnasked {
            kind: "commands",
            permission: "ui.commands"
        })
    );
}

#[test]
fn an_optional_permission_counts_as_asked() {
    let got = manifest_with(
        r#"{"id":"ui.commands","why":"It needs it.","required":false}"#,
        &command("go"),
    )
    .unwrap();

    assert_eq!(got.contributes.commands.len(), 1);
}

#[test]
fn too_many_of_each_kind_is_refused() {
    let many = |count: usize, one: &dyn Fn(usize) -> String| {
        (0..count).map(one).collect::<Vec<_>>().join(",")
    };
    let commands = |count| {
        format!(
            r#"{{"commands":[{}]}}"#,
            many(count, &|n| format!(
                r#"{{"id":"c{}","title":"T"}}"#,
                letters(n)
            ))
        )
    };
    let views = |count| {
        format!(
            r#"{{"views":[{}]}}"#,
            many(count, &|n| format!(
                r#"{{"id":"v{}","title":"T","icon":"grid","entry":"v.html"}}"#,
                letters(n)
            ))
        )
    };
    let bars = |count| {
        format!(
            r#"{{"commands":[{{"id":"go","title":"T"}}],"bars":[{}]}}"#,
            many(count, &|n| format!(
                r#"{{"id":"b{}","title":"T","where":"doc","command":"go"}}"#,
                letters(n)
            ))
        )
    };
    let blocks = |count| {
        format!(
            r#"{{"blocks":[{}]}}"#,
            many(count, &|n| format!(
                r#"{{"language":"kanban-board:b{}","title":"T","entry":"b.html"}}"#,
                letters(n)
            ))
        )
    };

    assert!(read_all(&commands(MOST_COMMANDS)).is_ok());
    assert!(read_all(&views(MOST_VIEWS)).is_ok());
    assert!(read_all(&bars(bars::MOST)).is_ok());
    assert!(read_all(&blocks(MOST_BLOCKS)).is_ok());
    assert_eq!(
        read_all(&commands(MOST_COMMANDS + 1)),
        Err(Refusal::TooManyContributions {
            kind: "commands",
            most: MOST_COMMANDS
        })
    );
    assert_eq!(
        read_all(&views(MOST_VIEWS + 1)),
        Err(Refusal::TooManyContributions {
            kind: "views",
            most: MOST_VIEWS
        })
    );
    assert_eq!(
        read_all(&bars(bars::MOST + 1)),
        Err(Refusal::TooManyContributions {
            kind: "bars",
            most: bars::MOST
        })
    );
    assert_eq!(
        read_all(&blocks(MOST_BLOCKS + 1)),
        Err(Refusal::TooManyContributions {
            kind: "blocks",
            most: MOST_BLOCKS
        })
    );
}

// Lowercase letters only, so an index makes a valid id.
fn letters(n: usize) -> String {
    let mut text = String::new();
    let mut left = n;
    loop {
        text.push((b'a' + (left % 26) as u8) as char);
        left /= 26;
        if left == 0 {
            return text;
        }
    }
}

#[test]
fn a_duplicate_id_is_refused_in_every_kind() {
    bad_one(
        read_all(r#"{"commands":[{"id":"go","title":"A"},{"id":"go","title":"B"}]}"#),
        "commands",
    );
    bad_one(
        read_all(
            r#"{"views":[{"id":"v","title":"A","icon":"grid","entry":"a.html"},
            {"id":"v","title":"B","icon":"grid","entry":"b.html"}]}"#,
        ),
        "views",
    );
    bad_one(
        read_all(
            r#"{"commands":[{"id":"go","title":"A"}],
            "bars":[{"id":"b","title":"A","where":"doc","command":"go"},
            {"id":"b","title":"B","where":"task","command":"go"}]}"#,
        ),
        "bars",
    );
    bad_one(
        read_all(
            r#"{"blocks":[{"language":"kanban-board:main","title":"A","entry":"a.html"},
            {"language":"kanban-board:main","title":"B","entry":"b.html"}]}"#,
        ),
        "blocks",
    );
}

#[test]
fn a_bad_id_is_refused() {
    let forty = "a".repeat(40);
    let long = "a".repeat(41);
    for id in [
        "", "Go", "1go", "-go", "go-", "go--on", "go_on", "go on", "gó", &long,
    ] {
        bad_one(read_all(&command(id)), "commands");
    }
    for id in ["go", "go-on", "g1", forty.as_str()] {
        assert!(read_all(&command(id)).is_ok(), "{id}");
    }
}

#[test]
fn an_empty_too_long_or_control_title_is_refused() {
    let long = "a".repeat(61);
    let edge = "a".repeat(60);
    for title in [
        "",
        " ",
        " padded",
        "padded ",
        long.as_str(),
        "tab\\tbed",
        "new\\nline",
        "bell\\u0007",
        "rtl\\u202eoverride",
    ] {
        let one = format!(r#"{{"commands":[{{"id":"go","title":"{title}"}}]}}"#);
        bad_one(read_all(&one), "commands");
        let two = format!(
            r#"{{"views":[{{"id":"v","title":"{title}","icon":"grid","entry":"a.html"}}]}}"#
        );
        bad_one(read_all(&two), "views");
    }
    let fine = format!(r#"{{"commands":[{{"id":"go","title":"{edge}"}}]}}"#);
    assert!(read_all(&fine).is_ok());
}

#[test]
fn a_view_icon_that_tisty_does_not_draw_is_refused() {
    for icon in ["", "Grid", "rocket", "grid "] {
        bad_one(read_all(&view_with("icon", icon)), "views");
    }
    for icon in ICONS {
        assert!(read_all(&view_with("icon", icon)).is_ok(), "{icon}");
    }
}

#[test]
fn an_entry_that_is_not_a_safe_html_path_is_refused() {
    let long = format!("{}.html", "a".repeat(196));
    let edge = format!("{}.html", "a".repeat(195));
    for entry in [
        "",
        "page",
        "page.htm",
        "page.html.js",
        "../page.html",
        "a/../page.html",
        ".hidden.html",
        "a/.hidden/page.html",
        "/page.html",
        "a//page.html",
        "a/page.html/",
        "a b.html",
        "a\\\\b.html",
        "pagé.html",
        long.as_str(),
    ] {
        bad_one(read_all(&view_with("entry", entry)), "views");
        bad_one(
            read_all(&format!(
                r#"{{"blocks":[{{"language":"kanban-board:main","title":"T","entry":"{entry}"}}]}}"#
            )),
            "blocks",
        );
    }
    for entry in ["page.html", "a/b-c_d.1/page.html", edge.as_str()] {
        assert!(read_all(&view_with("entry", entry)).is_ok(), "{entry}");
    }
}

#[test]
fn a_bar_must_run_a_command_the_plugin_declares() {
    bad_one(
        read_all(r#"{"bars":[{"id":"b","title":"B","where":"doc","command":"ghost"}]}"#),
        "bars",
    );
    bad_one(
        read_all(
            r#"{"commands":[{"id":"go","title":"G"}],
            "bars":[{"id":"b","title":"B","where":"doc","command":"stop"}]}"#,
        ),
        "bars",
    );
}

#[test]
fn a_bar_where_other_than_doc_or_tasks_does_not_parse() {
    for place in ["", "Doc", "sidebar", "calendar"] {
        let one = format!(
            r#"{{"commands":[{{"id":"go","title":"G"}}],
            "bars":[{{"id":"b","title":"B","where":"{place}","command":"go"}}]}}"#
        );
        assert!(
            matches!(read_all(&one), Err(Refusal::Unreadable(_))),
            "{place}"
        );
    }
}

#[test]
fn a_block_language_is_mermaid_or_the_plugin_id_a_colon_and_a_name() {
    for language in ["kanban-board:chart", "kanban-board:a-1", "mermaid"] {
        assert!(read_all(&block(language)).is_ok(), "{language}");
    }
    for language in [
        "kanban-board",
        "other-plugin",
        "other-plugin:chart",
        "python",
        "mmd",
        "widget",
        "math",
        "mermaid:chart",
        "kanban-board:",
        "kanban-board:Bad",
        "kanban-board:bad_name",
        "kanban-board:-x",
        "kanban-board:a:b",
        "kanban",
        "",
        ":chart",
    ] {
        bad_one(read_all(&block(language)), "blocks");
    }
}

#[test]
fn a_field_it_does_not_know_is_unreadable_in_contributes_and_in_every_item() {
    let cases = [
        r#"{"widgets":[]}"#.to_owned(),
        r#"{"commands":[{"id":"go","title":"G","icon":"grid"}]}"#.to_owned(),
        r#"{"views":[{"id":"v","title":"V","icon":"grid","entry":"a.html","width":3}]}"#.to_owned(),
        r#"{"commands":[{"id":"go","title":"G"}],
        "bars":[{"id":"b","title":"B","where":"doc","command":"go","colour":"red"}]}"#
            .to_owned(),
        r#"{"blocks":[{"language":"kanban-board:main","title":"T","entry":"a.html","icon":"grid"}]}"#
            .to_owned(),
    ];
    for one in cases {
        assert!(
            matches!(read_all(&one), Err(Refusal::Unreadable(_))),
            "{one}"
        );
    }
}

#[test]
fn a_missing_field_of_an_item_is_unreadable() {
    for one in [
        r#"{"commands":[{"id":"go"}]}"#,
        r#"{"views":[{"id":"v","title":"V","icon":"grid"}]}"#,
        r#"{"blocks":[{"language":"kanban-board:main","title":"T"}]}"#,
    ] {
        assert!(
            matches!(read_all(one), Err(Refusal::Unreadable(_))),
            "{one}"
        );
    }
}

#[test]
fn the_entries_hold_index_html_only_when_there_are_commands() {
    let none = read_all(&view("")).unwrap();
    assert_eq!(
        none.entries().into_iter().collect::<Vec<_>>(),
        ["board.html"]
    );

    let with = read_all(&command("go")).unwrap();
    assert_eq!(with.entries().into_iter().collect::<Vec<_>>(), [MAIN_ENTRY]);
    assert_eq!(MAIN_ENTRY, "index.html");

    assert!(Contributes::default().entries().is_empty());
}

#[test]
fn each_view_and_block_entry_is_listed_once() {
    let got = read_all(
        r#"{"commands":[{"id":"go","title":"G"}],
        "views":[{"id":"a","title":"A","icon":"grid","entry":"shared.html"},
                 {"id":"b","title":"B","icon":"grid","entry":"b.html"}],
        "blocks":[{"language":"kanban-board:main","title":"T","entry":"shared.html"},
                  {"language":"kanban-board:x","title":"X","entry":"index.html"}]}"#,
    )
    .unwrap();

    assert_eq!(
        got.entries().into_iter().collect::<Vec<_>>(),
        ["b.html", "index.html", "shared.html"]
    );
}

#[test]
fn contributions_read_back_from_their_record_as_they_were_written() {
    let contributes = Contributes {
        commands: vec![Command {
            id: "count".to_owned(),
            title: "Count".to_owned(),
        }],
        views: vec![],
        bars: vec![BarItem {
            id: "here".to_owned(),
            title: "Count here".to_owned(),
            at: Bar::Doc,
            command: Some("count".to_owned()),
            menu: false,
            icon: None,
            when: None,
            reason: None,
        }],
        blocks: vec![],
        captures: vec![],
        sheets: vec![],
        create: vec![],
        trees: vec![],
        cards: vec![crate::cards::Card {
            id: "file".to_owned(),
            title: "Files".to_owned(),
            root: crate::manifest::Root::Agents,
            entry: "card.html".to_owned(),
            ahead: Vec::new(),
        }],
        settings: vec![crate::settings::Setting {
            id: "days".to_owned(),
            title: "Days".to_owned(),
            hint: None,
            kind: crate::settings::Kind::Number {
                min: 1,
                max: 30,
                step: 1,
                default: 7,
            },
        }],
    };
    let written = serde_json::to_string(&contributes).unwrap();

    assert!(written.contains(r#""where":"doc""#));
    assert_eq!(
        serde_json::from_str::<Contributes>(&written).unwrap(),
        contributes
    );
}

#[test]
fn a_record_written_before_contributions_reads_as_none() {
    let read: Contributes = serde_json::from_str("{}").unwrap();

    assert!(read.is_empty());
}

#[test]
fn the_probe_plugin_of_the_end_to_end_checks_reads() {
    let read = crate::manifest::read(include_bytes!(
        "../../../app/e2e/plugins/probe/manifest.json"
    ))
    .unwrap();

    assert_eq!(read.contributes.commands.len(), 1);
    assert_eq!(read.contributes.views.len(), 1);
    assert_eq!(read.contributes.bars.len(), 2);
    assert_eq!(read.contributes.blocks.len(), 1);
    assert!(read.theme.is_some());
}

#[test]
fn the_probe_plugin_declares_a_window_for_its_block_and_may_write_to_it() {
    let read = crate::manifest::read(include_bytes!(
        "../../../app/e2e/plugins/probe/manifest.json"
    ))
    .unwrap();

    assert_eq!(
        read.contributes.blocks[0].window.as_deref(),
        Some("window.html")
    );
    assert!(read.contributes.entries().contains("window.html"));
    assert!(
        read.permissions
            .iter()
            .any(|one| one.rule.id == "blocks.write" && !one.required)
    );
}

fn block_with_picture(picture: &str) -> String {
    format!(
        r#"{{"blocks":[{{"language":"kanban-board:main","title":"T","entry":"a.html","picture":"{picture}"}}]}}"#
    )
}

#[test]
fn a_block_picture_is_an_html_entry_of_the_package() {
    let got = read_all(&block_with_picture("ui/picture.html")).unwrap();

    assert_eq!(got.blocks[0].picture.as_deref(), Some("ui/picture.html"));
    assert_eq!(got.blocks[0].window, None);
    assert!(got.entries().contains("ui/picture.html"));
    for picture in ["", "p.js", "p.svg", "../p.html", "/p.html", "a b.html"] {
        bad_one(read_all(&block_with_picture(picture)), "blocks");
    }
}

#[test]
fn the_probe_plugin_declares_a_picture_for_its_block() {
    let read = crate::manifest::read(include_bytes!(
        "../../../app/e2e/plugins/probe/manifest.json"
    ))
    .unwrap();

    assert_eq!(
        read.contributes.blocks[0].picture.as_deref(),
        Some("picture.html")
    );
}

fn block_with_window(window: &str) -> String {
    format!(
        r#"{{"blocks":[{{"language":"kanban-board:main","title":"T","entry":"a.html","window":"{window}"}}]}}"#
    )
}

#[test]
fn a_block_window_is_an_html_entry_of_the_package() {
    let got = read_all(&block_with_window("ui/window.html")).unwrap();

    assert_eq!(got.blocks[0].window.as_deref(), Some("ui/window.html"));
    assert_eq!(got.blocks[0].entry, "a.html");
}

#[test]
fn a_block_window_that_is_not_a_safe_html_path_is_refused() {
    for window in [
        "",
        "w",
        "w.js",
        "../w.html",
        "/w.html",
        ".w.html",
        "a b.html",
        "a//w.html",
    ] {
        bad_one(read_all(&block_with_window(window)), "blocks");
    }
}

#[test]
fn a_block_window_is_listed_among_the_entries_once() {
    let got = read_all(&block_with_window("w.html")).unwrap();
    assert_eq!(
        got.entries().into_iter().collect::<Vec<_>>(),
        ["a.html", "w.html"]
    );

    let shared = read_all(&block_with_window("a.html")).unwrap();
    assert_eq!(shared.entries().into_iter().collect::<Vec<_>>(), ["a.html"]);
}

#[test]
fn a_block_without_a_window_still_reads_and_writes_back_without_one() {
    let got = read_all(&block("kanban-board:main")).unwrap();

    assert_eq!(got.blocks[0].window, None);
    let written = serde_json::to_string(&got).unwrap();
    assert!(!written.contains("window"));
    assert_eq!(serde_json::from_str::<Contributes>(&written).unwrap(), got);

    let with = read_all(&block_with_window("w.html")).unwrap();
    let written = serde_json::to_string(&with).unwrap();
    assert_eq!(serde_json::from_str::<Contributes>(&written).unwrap(), with);
}

fn block_with_starter(starter: &str) -> String {
    let said = serde_json::json!({"blocks": [{
        "language": "kanban-board:main", "title": "T", "entry": "a.html", "starter": starter
    }]});
    said.to_string()
}

fn starter_of(starter: &str) -> Result<Option<String>, Refusal> {
    read_all(&block_with_starter(starter)).map(|got| got.blocks[0].starter.clone())
}

#[test]
fn a_block_starter_is_kept_with_its_trailing_newlines_trimmed() {
    assert_eq!(
        starter_of("a: 1\n\tb: 2\n\n").unwrap().as_deref(),
        Some("a: 1\n\tb: 2")
    );
    assert_eq!(starter_of("x").unwrap().as_deref(), Some("x"));
}

#[test]
fn a_block_without_a_starter_has_none_and_does_not_write_one() {
    let got = read_all(&block("kanban-board:main")).unwrap();

    assert_eq!(got.blocks[0].starter, None);
    let said = serde_json::to_value(&got.blocks[0]).unwrap();
    assert!(said.get("starter").is_none(), "{said}");
}

#[test]
fn a_block_starter_of_two_thousand_characters_is_fine_and_one_more_is_refused() {
    assert!(starter_of(&"a".repeat(2_000)).is_ok());
    bad_one(read_all(&block_with_starter(&"a".repeat(2_001))), "blocks");
    assert!(starter_of(&"ñ".repeat(2_000)).is_ok());
}

#[test]
fn a_blank_block_starter_is_refused() {
    for starter in ["", " ", "\n\n", " \t\n"] {
        bad_one(read_all(&block_with_starter(starter)), "blocks");
    }
}

#[test]
fn a_block_starter_with_a_line_that_opens_or_closes_a_fence_is_refused() {
    for starter in [
        "a\n```\nb",
        "```",
        "a\n```json",
        "a\n   ```",
        "a\n\t```",
        "a\n~~~",
        "~~~ts",
        "a\n  ~~~\nb",
        "a\n````",
    ] {
        bad_one(read_all(&block_with_starter(starter)), "blocks");
    }
    assert!(starter_of("a ``` b").is_ok());
}

#[test]
fn a_block_starter_with_control_bidi_or_zero_width_characters_is_refused() {
    for odd in [
        '\u{0}', '\u{7}', '\u{1b}', '\r', '\u{7f}', '\u{202e}', '\u{2066}', '\u{200b}', '\u{feff}',
    ] {
        bad_one(read_all(&block_with_starter(&format!("a{odd}b"))), "blocks");
    }
}

#[test]
fn a_block_named_mmd_widget_or_math_is_refused_for_every_plugin() {
    for language in ["mmd", "widget", "math"] {
        bad_one(read_all(&block(language)), "blocks");
    }
}

const BLOCK_BUTTON: &str = r#"{"id":"send","title":"Send","where":"block","command":"send"}"#;

#[test]
fn a_bar_of_a_block_window_needs_a_block_with_a_window() {
    for blocks in [
        "",
        r#","blocks":[{"language":"kanban-board:main","title":"T","entry":"a.html"}]"#,
    ] {
        bad_one(
            read_all(&format!(r#"{{"bars":[{BLOCK_BUTTON}]{blocks}}}"#)),
            "bars",
        );
    }
}

#[test]
fn buttons_of_a_block_window_alone_need_no_main_page() {
    let got = read_all(&format!(
        r#"{{"bars":[{BLOCK_BUTTON}],
        "blocks":[{{"language":"kanban-board:main","title":"T","entry":"a.html","window":"w.html"}}]}}"#
    ))
    .unwrap();

    assert_eq!(
        got.entries().into_iter().collect::<Vec<_>>(),
        ["a.html", "w.html"]
    );
}
