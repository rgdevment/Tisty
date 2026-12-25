use super::*;

fn root(name: &str) -> PathBuf {
    std::env::temp_dir().join("tisty-targets").join(name)
}

fn said(list: &[&str]) -> Vec<String> {
    list.iter().map(|one| (*one).to_owned()).collect()
}

fn reached(patterns: &[&str], at: &Path, case: Case) -> bool {
    let home = root("home");
    let wsl = vec![root("wsl-a"), root("wsl-b")];
    let codex = root("codex");
    let env = |name: &str| match name {
        "CODEX_HOME" => Some(codex.clone()),
        "COPILOT_HOME" => Some(PathBuf::from("relative/dir")),
        _ => None,
    };
    let bases = Bases {
        home: Some(&home),
        wsl: &wsl,
        env: &env,
        own: &|_| false,
        case,
    };
    allows(&said(patterns), at, &bases)
}

fn reached_with(patterns: &[&str], at: &Path, home: &Path, vars: &[(&str, PathBuf)]) -> bool {
    let env = |name: &str| {
        vars.iter()
            .find(|(one, _)| *one == name)
            .map(|(_, value)| value.clone())
    };
    let bases = Bases {
        home: Some(home),
        wsl: &[],
        env: &env,
        own: &|_| false,
        case: Case::Kept,
    };
    allows(&said(patterns), at, &bases)
}

fn at_home(patterns: &[&str], rest: &str) -> bool {
    reached(patterns, &root("home").join(rest), Case::Kept)
}

#[test]
fn a_pattern_under_home_with_a_wildcard_parses() {
    let pattern = parse("{home}/.claude/skills/**").unwrap();

    assert_eq!(pattern.base, Base::Home);
}

#[test]
fn a_pattern_under_wsl_parses() {
    assert_eq!(parse("{wsl}/.codex/skills/*").unwrap().base, Base::Wsl);
}

#[test]
fn a_pattern_under_an_environment_folder_parses_with_one_literal() {
    let pattern = parse("{env:CODEX_HOME}/skills/**").unwrap();

    assert_eq!(pattern.base, Base::Env("CODEX_HOME".to_owned()));
    assert!(parse("{env:CODEX_HOME}/*/x").is_none());
    assert!(parse("{env:CODEX_HOME}/skills/**").is_some());
}

#[test]
fn a_literal_file_without_wildcards_parses() {
    assert!(parse("{home}/.claude/CLAUDE.md").is_some());
}

#[test]
fn a_whole_home_folder_is_never_a_target() {
    assert!(parse("{home}/.claude/**").is_none());
    assert!(parse("{home}/*/x").is_none());
    assert!(parse("{home}/**").is_none());
    assert!(parse("{wsl}/.claude/**").is_none());
}

#[test]
fn a_pattern_without_steps_is_refused() {
    assert!(parse("{home}").is_none());
    assert!(parse("{wsl}").is_none());
    assert!(parse("{env:CODEX_HOME}").is_none());
}

#[test]
fn a_pattern_that_does_not_start_with_a_base_is_refused() {
    assert!(parse("/home/ana/.claude/skills/x.md").is_none());
    assert!(parse("~/.claude/skills/x.md").is_none());
    assert!(parse("C:/Users/ana/x/y.md").is_none());
    assert!(parse("").is_none());
    assert!(parse("{HOME}/.claude/skills/x.md").is_none());
}

#[test]
fn an_environment_name_outside_tistys_table_is_refused_whatever_its_shape() {
    for name in [
        "USERPROFILE",
        "HOME",
        "APPDATA",
        "codex_home",
        "Codex_Home",
        "1CODEX",
        "CODEX-HOME",
        "CODEX_HOME2",
        "",
        &"A".repeat(65),
    ] {
        assert!(
            parse(&format!("{{env:{name}}}/skills/x.md")).is_none(),
            "{name}"
        );
    }
}

#[test]
fn every_environment_name_in_the_table_parses_with_its_literals() {
    for (name, literals) in APP_HOMES {
        let steps = vec!["a"; *literals].join("/");

        assert!(
            parse(&format!("{{env:{name}}}/{steps}/**")).is_some(),
            "{name}"
        );
    }
}

#[test]
fn the_gemini_folder_needs_two_literals_before_a_wildcard() {
    assert!(parse("{env:GEMINI_CLI_HOME}/.gemini/skills/**").is_some());
    assert!(parse("{env:GEMINI_CLI_HOME}/.gemini/*/x").is_none());
    assert!(parse("{env:GEMINI_CLI_HOME}/.gemini/**").is_none());
    assert!(parse("{env:GEMINI_CLI_HOME}/skills/**").is_none());
    assert!(parse("{env:GEMINI_CLI_HOME}/.gemini/GEMINI.md").is_some());
}

#[test]
fn a_double_wildcard_is_only_allowed_last() {
    assert!(parse("{home}/.claude/skills/**/x.md").is_none());
    assert!(parse("{home}/.claude/skills/**").is_some());
    assert!(parse("{home}/.claude/skills/*/SKILL.md").is_some());
}

#[test]
fn a_segment_that_is_not_a_plain_name_is_refused() {
    for bad in [
        "{home}/.claude//skills",
        "{home}/.claude/./skills",
        "{home}/.claude/../skills",
        "{home}/.claude/skills.",
        "{home}/.claude/skills ",
        "{home}/.claude/a\\b",
        "{home}/.claude/c:",
        "{home}/.claude/~x",
        "{home}/.claude/a*b",
        "{home}/.claude/a?b",
        "{home}/.claude/a\"b",
        "{home}/.claude/a<b",
        "{home}/.claude/a>b",
        "{home}/.claude/a|b",
        "{home}/.claude/{x}",
        "{home}/.claude/skills/",
    ] {
        assert!(parse(bad).is_none(), "{bad}");
    }
}

#[test]
fn a_pattern_with_control_or_hidden_characters_is_refused() {
    assert!(parse("{home}/.claude/skills/a\nb").is_none());
    assert!(parse("{home}/.claude/skills/a\u{0}b").is_none());
    assert!(parse("{home}/.claude/skills/a\u{200b}b").is_none());
    assert!(parse("{home}/.claude/skills/a\u{202e}b").is_none());
}

#[test]
fn a_pattern_over_two_hundred_forty_characters_is_refused() {
    let room = 240 - "{home}/.claude/".len();
    let longest = format!("{{home}}/.claude/{}", "a".repeat(room));
    let too_long = format!("{{home}}/.claude/{}", "a".repeat(room + 1));

    assert_eq!(longest.chars().count(), 240);
    assert!(parse(&longest).is_some());
    assert!(parse(&too_long).is_none());
}

#[test]
fn a_pattern_ending_in_a_denied_file_is_refused() {
    for name in [
        ".netrc",
        ".git-credentials",
        ".npmrc",
        ".pypirc",
        "id_rsa",
        "id_dsa",
        "id_ecdsa",
        "id_ed25519",
        "ID_RSA",
        "settings.json",
        "SETTINGS.JSON",
        "mcp.json",
        ".bashrc",
        ".Zshrc",
        ".env",
        "credentials",
    ] {
        assert!(
            parse(&format!("{{home}}/.claude/{name}")).is_none(),
            "{name}"
        );
    }
    assert!(parse("{home}/.claude/settings.json/x").is_some());
    assert!(parse("{home}/.claude/notes.json").is_some());
}

#[test]
fn denied_follows_the_case_it_is_given() {
    assert!(denied("settings.json", Case::Kept));
    assert!(!denied("Settings.json", Case::Kept));
    assert!(denied("Settings.json", Case::Folded));
    assert!(!denied("notes.md", Case::Folded));
}

#[test]
fn reading_keeps_every_good_pattern_in_order() {
    let list = said(&["{home}/.claude/skills/**", "{wsl}/.codex/skills/*"]);

    assert_eq!(read(&list).unwrap(), list);
}

#[test]
fn reading_nothing_gives_nothing() {
    assert_eq!(read(&[]).unwrap(), Vec::<String>::new());
}

#[test]
fn reading_refuses_a_bad_pattern_naming_it() {
    let list = said(&["{home}/.claude/skills/**", "{home}/.claude/**"]);

    assert_eq!(
        read(&list),
        Err(Refusal::BadTarget("{home}/.claude/**".to_owned()))
    );
}

#[test]
fn reading_refuses_a_repeat_even_when_only_the_case_differs() {
    let list = said(&["{home}/.claude/skills/**", "{HOME}/.claude/skills/**"]);

    assert!(read(&list).is_err());
    let list = said(&["{home}/.claude/skills/**", "{home}/.Claude/Skills/**"]);
    assert_eq!(
        read(&list),
        Err(Refusal::BadTarget("{home}/.Claude/Skills/**".to_owned()))
    );
}

#[test]
fn reading_takes_the_most_and_refuses_one_more() {
    let many = |count: usize| {
        (0..count)
            .map(|n| format!("{{home}}/.claude/skills/n{n}"))
            .collect::<Vec<_>>()
    };

    assert_eq!(read(&many(MOST)).unwrap().len(), MOST);
    assert_eq!(read(&many(MOST + 1)), Err(Refusal::TooManyTargets(MOST)));
}

#[test]
fn a_file_under_a_wildcard_of_home_is_allowed() {
    assert!(at_home(
        &["{home}/.claude/skills/**"],
        ".claude/skills/a/SKILL.md"
    ));
    assert!(at_home(
        &["{home}/.claude/skills/**"],
        ".claude/skills/a.md"
    ));
}

#[test]
fn a_double_wildcard_needs_at_least_one_more_segment() {
    assert!(!at_home(&["{home}/.claude/skills/**"], ".claude/skills"));
}

#[test]
fn a_single_wildcard_is_exactly_one_segment() {
    let patterns = ["{home}/.claude/skills/*/SKILL.md"];

    assert!(at_home(&patterns, ".claude/skills/a/SKILL.md"));
    assert!(!at_home(&patterns, ".claude/skills/SKILL.md"));
    assert!(!at_home(&patterns, ".claude/skills/a/b/SKILL.md"));
}

#[test]
fn a_literal_pattern_matches_only_that_file() {
    let patterns = ["{home}/.claude/CLAUDE.md"];

    assert!(at_home(&patterns, ".claude/CLAUDE.md"));
    assert!(!at_home(&patterns, ".claude/OTHER.md"));
    assert!(!at_home(&patterns, ".claude/CLAUDE.md/x"));
}

#[test]
fn a_path_outside_every_root_is_not_allowed() {
    let patterns = ["{home}/.claude/skills/**"];

    assert!(!reached(
        &patterns,
        &root("elsewhere").join(".claude/skills/a.md"),
        Case::Kept
    ));
    assert!(!reached(
        &patterns,
        &root("home-other").join(".claude/skills/a.md"),
        Case::Kept
    ));
}

#[test]
fn a_denied_file_is_not_allowed_even_under_a_double_wildcard() {
    let patterns = ["{home}/.claude/skills/**"];

    assert!(!at_home(&patterns, ".claude/skills/settings.json"));
    assert!(!at_home(&patterns, ".claude/skills/a/.env"));
    assert!(!at_home(&patterns, ".claude/skills/a/SETTINGS.JSON"));
    assert!(!at_home(&patterns, ".claude/skills/a/.Bashrc"));
}

#[test]
fn a_relative_path_is_not_allowed() {
    let patterns = ["{home}/.claude/skills/**"];

    assert!(!reached(
        &patterns,
        Path::new(".claude/skills/a.md"),
        Case::Kept
    ));
    assert!(!reached(&patterns, Path::new("a.md"), Case::Folded));
}

#[test]
fn a_path_without_a_file_name_is_not_allowed() {
    let patterns = ["{home}/.claude/skills/**"];

    assert!(!reached(&patterns, Path::new(""), Case::Kept));
    assert!(!reached(
        &patterns,
        &root("home").join(".claude/skills/.."),
        Case::Kept
    ));
}

#[test]
fn a_parent_step_never_matches() {
    let patterns = ["{home}/.claude/skills/**"];

    assert!(!at_home(&patterns, ".claude/skills/../../other/a.md"));
    assert!(!at_home(&patterns, ".claude/skills/a/../b.md"));
}

#[test]
fn a_current_folder_step_does_not_help() {
    let patterns = ["{home}/.claude/skills/*/SKILL.md"];

    assert!(at_home(&patterns, ".claude/skills/./a/SKILL.md"));
    assert!(!at_home(&patterns, ".claude/skills/../skills/SKILL.md"));
}

#[test]
fn kept_case_compares_exactly_and_folded_case_does_not() {
    let patterns = ["{home}/.claude/skills/**"];
    let loud = root("home").join(".CLAUDE/Skills/a.md");

    assert!(!reached(&patterns, &loud, Case::Kept));
    assert!(reached(&patterns, &loud, Case::Folded));
}

#[test]
fn folded_case_folds_the_root_too() {
    let patterns = ["{home}/.claude/skills/**"];
    let shouted =
        PathBuf::from(root("home").to_string_lossy().to_uppercase()).join(".claude/skills/a.md");

    assert!(reached(&patterns, &shouted, Case::Folded));
    assert!(!reached(&patterns, &shouted, Case::Kept));
}

#[test]
fn every_wsl_root_is_tried() {
    let patterns = ["{wsl}/.codex/skills/**"];

    assert!(reached(
        &patterns,
        &root("wsl-a").join(".codex/skills/x.md"),
        Case::Kept
    ));
    assert!(reached(
        &patterns,
        &root("wsl-b").join(".codex/skills/x.md"),
        Case::Kept
    ));
    assert!(!reached(
        &patterns,
        &root("wsl-c").join(".codex/skills/x.md"),
        Case::Kept
    ));
    assert!(!reached(
        &patterns,
        &root("home").join(".codex/skills/x.md"),
        Case::Kept
    ));
}

#[test]
fn an_environment_folder_is_read_from_the_variable() {
    let patterns = ["{env:CODEX_HOME}/skills/**"];

    assert!(reached(
        &patterns,
        &root("codex").join("skills/a/SKILL.md"),
        Case::Kept
    ));
    assert!(!reached(
        &patterns,
        &root("home").join("skills/a/SKILL.md"),
        Case::Kept
    ));
}

#[test]
fn an_environment_variable_that_is_unset_or_relative_reaches_nothing() {
    assert!(!reached(
        &["{env:DSH_HOME}/skills/**"],
        &root("codex").join("skills/a.md"),
        Case::Kept
    ));
    assert!(!reached(
        &["{env:COPILOT_HOME}/skills/**"],
        Path::new("relative/dir/skills/a.md"),
        Case::Kept
    ));
}

#[test]
fn without_a_home_a_home_pattern_reaches_nothing() {
    let env = |_: &str| None;
    let bases = Bases {
        home: None,
        wsl: &[],
        env: &env,
        own: &|_| false,
        case: Case::Kept,
    };
    let at = root("home").join(".claude/skills/a.md");

    assert!(!allows(&said(&["{home}/.claude/skills/**"]), &at, &bases));
}

#[test]
fn a_pattern_that_does_not_parse_reaches_nothing() {
    assert!(!at_home(&["{home}/.claude/**"], ".claude/anything.md"));
}

#[test]
fn any_one_matching_pattern_is_enough() {
    let patterns = ["{home}/.claude/skills/**", "{home}/.codex/prompts/*"];

    assert!(at_home(&patterns, ".codex/prompts/a.md"));
    assert!(!at_home(&patterns, ".codex/prompts/a/b.md"));
}

#[test]
fn a_new_denied_file_is_not_allowed_even_under_a_double_wildcard() {
    let patterns = ["{home}/.claude/skills/**"];

    for name in [
        ".netrc",
        ".git-credentials",
        ".npmrc",
        ".pypirc",
        "id_rsa",
        "ID_ED25519",
    ] {
        assert!(
            !at_home(&patterns, &format!(".claude/skills/a/{name}")),
            "{name}"
        );
    }
}

#[test]
fn a_pattern_naming_a_denied_folder_is_refused() {
    for folder in DENIED_FOLDERS {
        assert!(
            parse(&format!("{{home}}/.claude/{folder}/x.md")).is_none(),
            "{folder}"
        );
        assert!(
            parse(&format!("{{home}}/.claude/{folder}/*")).is_none(),
            "{folder}"
        );
    }
    assert!(parse("{home}/.claude/.SSH/x.md").is_none());
    assert!(parse("{home}/.claude/skills/GCloud/x.md").is_none());
    assert!(parse("{env:CODEX_HOME}/.aws/x.md").is_none());
    assert!(parse("{home}/.claude/ssh/x.md").is_some());
}

#[test]
fn a_denied_folder_is_not_reached_under_a_wildcard() {
    let deep = ["{home}/.claude/skills/**"];
    let one = ["{home}/.claude/skills/*/a"];

    assert!(at_home(&deep, ".claude/skills/x/ok/a"));
    assert!(!at_home(&deep, ".claude/skills/x/.ssh/a"));
    assert!(!at_home(&deep, ".claude/skills/.aws/a"));
    assert!(!at_home(&deep, ".claude/skills/x/.GnuPG/a/b"));
    assert!(!at_home(&one, ".claude/skills/.kube/a"));
    assert!(!at_home(&one, ".claude/skills/gcloud/a"));
    assert!(at_home(&one, ".claude/skills/other/a"));
}

#[test]
fn an_environment_folder_below_home_is_read_from_the_variable() {
    let home = root("home");
    let app = home.join(".claude");
    let at = app.join("skills/a.md");

    assert!(reached_with(
        &["{env:CLAUDE_CONFIG_DIR}/skills/**"],
        &at,
        &home,
        &[("CLAUDE_CONFIG_DIR", app)]
    ));
}

#[test]
fn a_one_literal_variable_naming_the_home_folder_reaches_nothing() {
    let home = root("home");

    assert!(!reached_with(
        &["{env:CLAUDE_CONFIG_DIR}/skills/**"],
        &home.join("skills/a.md"),
        &home,
        &[("CLAUDE_CONFIG_DIR", home.clone())]
    ));
}

#[test]
fn a_one_literal_variable_naming_the_parent_of_home_reaches_nothing() {
    let home = root("home");
    let above = home.parent().unwrap().to_path_buf();

    assert!(!reached_with(
        &["{env:CLAUDE_CONFIG_DIR}/skills/**"],
        &above.join("skills/a.md"),
        &home,
        &[("CLAUDE_CONFIG_DIR", above)]
    ));
}

#[test]
fn a_one_literal_variable_naming_a_filesystem_root_reaches_nothing() {
    let home = root("home");
    let top = std::env::temp_dir()
        .ancestors()
        .last()
        .unwrap()
        .to_path_buf();

    assert!(!reached_with(
        &["{env:CLAUDE_CONFIG_DIR}/skills/**"],
        &top.join("skills/a.md"),
        &home,
        &[("CLAUDE_CONFIG_DIR", top)]
    ));
}

#[test]
fn a_variable_naming_a_folder_beside_home_still_works() {
    let home = root("home");
    let beside = root("beside");

    assert!(reached_with(
        &["{env:CODEX_HOME}/skills/**"],
        &beside.join("skills/a.md"),
        &home,
        &[("CODEX_HOME", beside)]
    ));
}

#[test]
fn the_gemini_variable_equal_to_home_still_works() {
    let home = root("home");

    assert!(reached_with(
        &["{env:GEMINI_CLI_HOME}/.gemini/skills/**"],
        &home.join(".gemini/skills/a.md"),
        &home,
        &[("GEMINI_CLI_HOME", home.clone())]
    ));
    assert!(!reached_with(
        &["{env:GEMINI_CLI_HOME}/.gemini/skills/**"],
        &home.join(".gemini/other/a.md"),
        &home,
        &[("GEMINI_CLI_HOME", home.clone())]
    ));
}

fn with_bases<T>(wsl: &[PathBuf], run: impl FnOnce(&Bases<'_>) -> T) -> T {
    let home = root("home");
    let claude = root("claude");
    let env = |name: &str| (name == "CLAUDE_CONFIG_DIR").then(|| claude.clone());
    run(&Bases {
        home: Some(&home),
        wsl,
        env: &env,
        own: &|_| false,
        case: Case::Kept,
    })
}

#[test]
fn a_walk_starts_at_the_names_before_the_first_wildcard() {
    let starts = with_bases(&[], |bases| {
        starts(&said(&["{home}/.claude/skills/**"]), bases)
    });

    assert_eq!(
        starts,
        vec![(root("home"), root("home").join(".claude").join("skills"))]
    );
}

#[test]
fn a_walk_for_a_literal_file_starts_at_the_file() {
    let starts = with_bases(&[], |bases| {
        starts(&said(&["{home}/.claude/CLAUDE.md"]), bases)
    });

    assert_eq!(
        starts,
        vec![(root("home"), root("home").join(".claude").join("CLAUDE.md"))]
    );
}

#[test]
fn a_walk_starts_once_per_root_of_a_wsl_pattern() {
    let wsl = vec![root("wsl-a"), root("wsl-b")];
    let starts = with_bases(&wsl, |bases| {
        starts(&said(&["{wsl}/.codex/skills/*"]), bases)
    });

    assert_eq!(starts.len(), 2);
    assert_eq!(starts[1].0, root("wsl-b"));
    assert_eq!(starts[1].1, root("wsl-b").join(".codex").join("skills"));
}

#[test]
fn a_walk_skips_a_pattern_that_does_not_parse() {
    let starts = with_bases(&[], |bases| starts(&said(&["{home}/**", "nope"]), bases));

    assert!(starts.is_empty());
}

#[test]
fn a_file_is_spelled_from_the_home_base_with_slashes() {
    let at = root("home").join(".claude").join("skills").join("a.md");

    let spelled = with_bases(&[], |bases| {
        spelled(&said(&["{home}/.claude/skills/**"]), &at, bases)
    });

    assert_eq!(spelled.as_deref(), Some("{home}/.claude/skills/a.md"));
}

#[test]
fn a_file_under_an_environment_folder_is_spelled_with_its_variable() {
    let at = root("claude").join("skills").join("a.md");

    let spelled = with_bases(&[], |bases| {
        spelled(&said(&["{env:CLAUDE_CONFIG_DIR}/skills/**"]), &at, bases)
    });

    assert_eq!(
        spelled.as_deref(),
        Some("{env:CLAUDE_CONFIG_DIR}/skills/a.md")
    );
}

#[test]
fn a_file_is_spelled_from_the_first_pattern_that_reaches_it() {
    let at = root("home").join(".claude").join("skills").join("a.md");

    let spelled = with_bases(&[], |bases| {
        spelled(
            &said(&["{home}/.codex/skills/**", "{home}/.claude/skills/*"]),
            &at,
            bases,
        )
    });

    assert_eq!(spelled.as_deref(), Some("{home}/.claude/skills/a.md"));
}

#[test]
fn a_denied_file_is_never_spelled() {
    let at = root("home")
        .join(".claude")
        .join("skills")
        .join("auth.json");

    let spelled = with_bases(&[], |bases| {
        spelled(&said(&["{home}/.claude/skills/**"]), &at, bases)
    });

    assert!(spelled.is_none());
}

#[test]
fn a_file_outside_the_patterns_is_never_spelled() {
    let at = root("home").join(".claude").join("agents").join("a.md");

    let spelled = with_bases(&[], |bases| {
        spelled(&said(&["{home}/.claude/skills/**"]), &at, bases)
    });

    assert!(spelled.is_none());
}

#[test]
fn a_concrete_name_goes_back_to_one_file_beside_its_root() {
    let said = "{home}/.claude/skills/a.md";

    let back = with_bases(&[], |bases| unspelled(said, bases));

    assert_eq!(
        back,
        Some((
            root("home"),
            root("home").join(".claude").join("skills").join("a.md")
        ))
    );
}

#[test]
fn a_name_with_a_wildcard_is_not_taken_back() {
    for said in [
        "{home}/.claude/skills/*",
        "{home}/.claude/skills/**",
        "{home}/.claude/*/a.md",
    ] {
        assert!(with_bases(&[], |bases| unspelled(said, bases)).is_none());
    }
}

#[test]
fn a_name_with_parent_steps_is_not_taken_back() {
    for said in [
        "{home}/.claude/skills/../../.ssh/a.md",
        "{home}/.claude/skills/..",
    ] {
        assert!(with_bases(&[], |bases| unspelled(said, bases)).is_none());
    }
}

#[test]
fn a_denied_name_is_not_taken_back() {
    assert!(
        with_bases(&[], |bases| unspelled(
            "{home}/.claude/skills/auth.json",
            bases
        ))
        .is_none()
    );
}

#[test]
fn a_name_from_an_unknown_base_is_not_taken_back() {
    for said in [
        "{env:PATH}/skills/a.md",
        "{env:CODEX_HOME}/skills/a.md",
        "/home/ana/.claude/skills/a.md",
    ] {
        assert!(with_bases(&[], |bases| unspelled(said, bases)).is_none());
    }
}

#[test]
fn a_wsl_name_without_roots_is_not_taken_back() {
    assert!(with_bases(&[], |bases| unspelled("{wsl}/.codex/skills/a.md", bases)).is_none());
}

#[test]
fn a_wsl_name_with_several_roots_is_not_taken_back() {
    let wsl = vec![root("wsl-a"), root("wsl-b")];

    assert!(with_bases(&wsl, |bases| unspelled("{wsl}/.codex/skills/a.md", bases)).is_none());
}

#[test]
fn a_wsl_name_with_one_root_is_taken_back() {
    let wsl = vec![root("wsl-a")];

    let back = with_bases(&wsl, |bases| unspelled("{wsl}/.codex/skills/a.md", bases));

    assert_eq!(back.unwrap().0, root("wsl-a"));
}

#[test]
fn a_spelled_file_goes_back_to_the_same_path() {
    let patterns = said(&[
        "{home}/.claude/skills/**",
        "{env:CLAUDE_CONFIG_DIR}/skills/**",
    ]);
    for at in [
        root("home").join(".claude").join("skills").join("a.md"),
        root("home").join(".claude/skills/deep/b.md"),
        root("claude").join("skills").join("c.md"),
    ] {
        let back = with_bases(&[], |bases| {
            let name = spelled(&patterns, &at, bases).unwrap();
            unspelled(&name, bases).unwrap().1
        });

        assert_eq!(back, at);
    }
}

fn holds(patterns: &[&str], rest: &str) -> bool {
    with_bases(&[], |bases| {
        may_hold(&said(patterns), &root("home").join(rest), bases)
    })
}

const MEMORY: &str = "{home}/.claude/projects/*/memory/**";

#[test]
fn a_folder_on_the_way_to_a_pattern_may_hold_its_files() {
    assert!(holds(&[MEMORY], ".claude"));
    assert!(holds(&[MEMORY], ".claude/projects"));
    assert!(holds(&[MEMORY], ".claude/projects/p1"));
    assert!(holds(&[MEMORY], ".claude/projects/p1/memory"));
    assert!(holds(&[MEMORY], ".claude/projects/p1/memory/deep/er"));
}

#[test]
fn a_folder_off_the_way_of_a_pattern_may_not_hold_its_files() {
    assert!(!holds(&[MEMORY], ".claude/projects/p1/subagents"));
    assert!(!holds(&[MEMORY], ".claude/agents"));
}

#[test]
fn a_literal_pattern_holds_its_folder_and_nothing_below_it() {
    assert!(holds(&["{home}/.claude/CLAUDE.md"], ".claude"));
    assert!(!holds(&["{home}/.claude/CLAUDE.md"], ".claude/x"));
}

#[test]
fn a_folder_outside_every_root_or_under_a_denied_one_holds_nothing() {
    assert!(!holds(&[MEMORY], "other"));
    assert!(!holds(&[MEMORY], ".ssh"));
    assert!(!holds(&["{home}/.claude/skills/**"], ".claude/skills/.ssh"));
    let away = std::env::temp_dir().join("tisty-elsewhere");
    let outside = with_bases(&[], |bases| may_hold(&said(&[MEMORY]), &away, bases));
    assert!(!outside);
}

#[test]
fn a_folder_holds_nothing_when_no_pattern_is_approved() {
    assert!(!holds(&[], ".claude"));
}

fn shown_with(pattern: &str, wsl: &[PathBuf], vars: &[(&str, PathBuf)]) -> Option<PathBuf> {
    let home = root("home");
    let env = |name: &str| {
        vars.iter()
            .find(|(one, _)| *one == name)
            .map(|(_, value)| value.clone())
    };
    shown(
        pattern,
        &Bases {
            home: Some(&home),
            wsl,
            env: &env,
            own: &|_| false,
            case: Case::Kept,
        },
    )
}

#[test]
fn a_literal_file_is_shown_at_its_place_under_home() {
    let at = shown_with("{home}/.claude/CLAUDE.md", &[], &[]);

    assert_eq!(at, Some(root("home").join(".claude").join("CLAUDE.md")));
}

#[test]
fn a_wildcard_in_the_middle_is_shown_as_written() {
    let at = shown_with("{home}/.claude/projects/*/memory/MEMORY.md", &[], &[]);

    let expected = root("home")
        .join(".claude")
        .join("projects")
        .join("*")
        .join("memory")
        .join("MEMORY.md");
    assert_eq!(at, Some(expected));
}

#[test]
fn a_wildcard_at_the_end_is_shown_as_written() {
    let at = shown_with("{home}/.claude/skills/**", &[], &[]);

    assert_eq!(
        at,
        Some(root("home").join(".claude").join("skills").join("**"))
    );
}

#[test]
fn an_environment_folder_that_is_set_is_shown_at_its_place() {
    let claude = root("claude");

    let at = shown_with(
        "{env:CLAUDE_CONFIG_DIR}/skills/**",
        &[],
        &[("CLAUDE_CONFIG_DIR", claude.clone())],
    );

    assert_eq!(at, Some(claude.join("skills").join("**")));
}

#[test]
fn an_environment_folder_that_is_not_set_is_shown_nowhere() {
    assert_eq!(
        shown_with("{env:CLAUDE_CONFIG_DIR}/skills/**", &[], &[]),
        None
    );
}

#[test]
fn an_environment_folder_naming_the_home_folder_itself_is_shown_nowhere() {
    let at = shown_with(
        "{env:CLAUDE_CONFIG_DIR}/skills/**",
        &[],
        &[("CLAUDE_CONFIG_DIR", root("home"))],
    );

    assert_eq!(at, None);
}

#[test]
fn a_wsl_pattern_without_a_distribution_is_shown_nowhere() {
    assert_eq!(shown_with("{wsl}/.codex/skills/*", &[], &[]), None);
}

#[test]
fn a_wsl_pattern_with_one_distribution_is_shown_at_its_place() {
    let wsl = vec![root("wsl-a")];

    let at = shown_with("{wsl}/.codex/skills/*", &wsl, &[]);

    assert_eq!(
        at,
        Some(root("wsl-a").join(".codex").join("skills").join("*"))
    );
}

#[test]
fn a_wsl_pattern_with_several_distributions_is_shown_nowhere() {
    let wsl = vec![root("wsl-a"), root("wsl-b")];

    assert_eq!(shown_with("{wsl}/.codex/skills/*", &wsl, &[]), None);
}

#[test]
fn a_malformed_pattern_is_shown_nowhere() {
    assert_eq!(shown_with("nope", &[], &[]), None);
    assert_eq!(shown_with("{home}/**", &[], &[]), None);
    assert_eq!(shown_with("{home}/.claude/settings.json", &[], &[]), None);
}

#[test]
fn a_pattern_covers_what_every_file_of_the_other_would_also_fit() {
    for (one, other, covered) in [
        ("{home}/.a/z/**", "{home}/.a/z/b/c.md", true),
        ("{home}/.a/z/**", "{home}/.a/z/b/*", true),
        ("{home}/.a/z/**", "{home}/.a/z/b/**", true),
        ("{home}/.a/z/**", "{home}/.a/z/**", true),
        ("{home}/.a/z/*", "{home}/.a/z/b.md", true),
        ("{home}/.a/z/*", "{home}/.a/z/b/c.md", false),
        ("{home}/.a/z/*", "{home}/.a/z/**", false),
        ("{home}/.a/z/b.md", "{home}/.a/z/*", false),
        ("{home}/.a/z/b/**", "{home}/.a/z/c/d.md", false),
        ("{home}/.codex/z/**", "{env:CODEX_HOME}/z/b.md", false),
    ] {
        assert_eq!(covers(one, other, Case::Kept), covered, "{one} {other}");
    }
}

#[test]
fn a_pattern_covers_another_spelling_only_where_names_fold() {
    let (one, other) = ("{home}/.a/z/Skills/**", "{home}/.a/z/skills/b.md");

    assert!(covers(one, other, Case::Folded));
    assert!(!covers(one, other, Case::Kept));
}

const RUNS: [&str; 22] = [
    ".claude/hooks/x.md",
    ".claude/skills/one/x.sh",
    ".claude/skills/one/scripts/make.py",
    ".claude/skills/one/RUN.PS1",
    ".claude/skills/one/notes.txt.cmd",
    "bin/any/file.md",
    ".local/bin/tool",
    "work/repo/.git/hooks/pre-commit",
    "work/repo/.git/config",
    "work/repo/.vscode/tasks.json",
    "work/repo/package.json",
    "work/repo/Makefile",
    ".config/git/config",
    ".config/autostart/x.desktop",
    ".config/fish/conf.d/x.txt",
    ".vimrc",
    ".inputrc",
    ".cshrc",
    ".tcshrc",
    ".cargo/env",
    "Library/LaunchAgents/x.plist",
    "AppData/Roaming/app/x.lnk",
];

#[test]
fn nothing_that_runs_is_a_target_by_name() {
    for at in RUNS {
        let said = format!("{{home}}/{at}");
        assert_eq!(parse(&said), None, "{said}");
        assert!(read(&[said]).is_err(), "{at}");
    }
}

#[test]
fn nothing_that_runs_is_reached_under_a_wildcard() {
    let wide = [
        "{home}/.claude/skills/**",
        "{home}/.claude/projects/**",
        "{home}/work/repo/**",
        "{home}/.config/git/*",
        "{home}/.config/fish/**",
        "{home}/AppData/Roaming/**",
    ];
    for at in RUNS {
        assert!(!at_home(&wide, at), "{at}");
    }
    assert!(!at_home(&wide, ".claude/projects/x/hooks/note.md"));
    assert!(!at_home(&wide, ".claude/skills/one/Run.Bat"));
}

// Every file an assistant reads as words, where Agents keeps them.
#[test]
fn the_rules_skills_and_memories_of_every_assistant_stay_targets() {
    for at in [
        ".claude/CLAUDE.md",
        ".claude/rules/voice.md",
        ".claude/skills/one/SKILL.md",
        ".claude/skills/one/reference/api.json",
        ".claude/projects/some-project/memory/MEMORY.md",
        ".codex/AGENTS.md",
        ".codex/AGENTS.override.md",
        ".agents/skills/one/SKILL.md",
        ".copilot/copilot-instructions.md",
        ".copilot/instructions/voice.instructions.md",
        ".gemini/GEMINI.md",
        ".gemini/tisty-rules.md",
        ".gemini/tisty-memory.md",
        ".dsh/AGENTS.md",
        ".cursor/skills/one/SKILL.md",
    ] {
        let said = format!("{{home}}/{at}");
        assert!(parse(&said).is_some(), "{said}");
        assert!(at_home(&[&said], at), "{at}");
    }
}

#[test]
fn the_names_that_run_are_kept_in_lower_case_and_once() {
    for list in [DENIED, DENIED_FOLDERS, DENIED_ENDINGS] {
        let once: BTreeSet<&str> = list.iter().copied().collect();
        assert_eq!(once.len(), list.len());
        assert!(
            list.iter().all(|one| *one == one.to_lowercase()),
            "{list:?}"
        );
    }
}

fn with_tisty_in<T>(folder: &Path, run: impl FnOnce(&Bases<'_>) -> T) -> T {
    let home = root("home");
    run(&Bases {
        home: Some(&home),
        wsl: &[],
        env: &|_| None,
        own: &|at| inside(folder, at),
        case: Case::Kept,
    })
}

#[test]
fn no_pattern_reaches_tistys_own_folders_however_it_is_written() {
    let home = root("home");
    let tisty = home.join("apps").join("tisty");
    let file = tisty.join("data").join("docs").join("a.md");
    with_tisty_in(&tisty, |bases| {
        for pattern in [
            "{home}/apps/tisty/**",
            "{home}/apps/tisty/data/docs/a.md",
            "{home}/apps/tisty/data/docs/*",
        ] {
            assert!(!allows(&said(&[pattern]), &file, bases), "{pattern}");
            assert_eq!(spelled(&said(&[pattern]), &file, bases), None);
        }
        let wide = said(&["{home}/apps/tisty/**"]);
        assert!(!may_hold(&wide, &tisty, bases));
        assert!(!may_hold(&wide, &tisty.join("data"), bases));
    });
}

#[test]
fn what_stands_beside_tistys_folders_is_still_reached() {
    let home = root("home");
    let tisty = home.join("apps").join("more").join("tisty");
    let wide = said(&["{home}/apps/more/**"]);
    with_tisty_in(&tisty, |bases| {
        let more = home.join("apps").join("more");
        assert!(allows(&wide, &more.join("a.md"), bases));
        assert!(allows(&wide, &more.join("tisty-notes").join("a.md"), bases));
        assert!(may_hold(&wide, &more, bases));
        assert!(!allows(&wide, &tisty.join("a.md"), bases));
    });
}

#[test]
fn a_pattern_is_only_tistys_when_it_names_nothing_else() {
    let tisty = root("home").join("apps").join("tisty");
    with_tisty_in(&tisty, |bases| {
        assert!(only_own("{home}/apps/tisty/**", bases));
        assert!(only_own("{home}/apps/tisty/data/*/a.md", bases));
        assert!(only_own("{home}/Apps/Tisty/data/a.md", bases));
        assert!(!only_own("{home}/apps/other/**", bases));
        assert!(!only_own("{env:CODEX_HOME}/skills/**", bases));
        assert!(!only_own("not a pattern", bases));
    });
}

#[test]
fn what_other_programs_run_or_reach_the_network_with_is_never_reached() {
    for name in [
        "config.yaml",
        "Config.YML",
        "desktop.ini",
        "a.scf",
        "a.sct",
        "a.msc",
        "a.theme",
        "a.website",
        "a.library-ms",
        "a.searchConnector-ms",
        "a.SettingContent-ms",
        "a.code-workspace",
    ] {
        assert!(
            parse(&format!("{{home}}/.claude/skills/{name}")).is_none(),
            "{name}"
        );
        assert!(
            !at_home(
                &["{home}/.claude/skills/**"],
                &format!(".claude/skills/{name}")
            ),
            "{name}"
        );
    }
    assert!(parse("{home}/.claude/skills/notes.yaml").is_some());
}

#[test]
fn a_letter_a_system_takes_for_another_does_not_open_what_is_kept_out() {
    for name in ["\u{17f}ettings.json", "a.p\u{17f}1", "to\u{212a}en.json"] {
        assert!(denied(name, Case::Folded), "{name}");
        assert!(
            parse(&format!("{{home}}/.claude/{name}")).is_none(),
            "{name}"
        );
    }
    assert!(folder_denied(".\u{17f}sh", Case::Folded));
    assert!(parse("{home}/.\u{17f}sh/known").is_none());
    assert!(inside(
        &root("home").join(".tisty"),
        &root("home").join(".ti\u{17f}ty").join("data")
    ));
}

#[test]
fn a_letter_a_system_takes_for_another_lets_nothing_more_in() {
    let pattern = ["{home}/.claude/skills/notes.md"];

    assert!(!reached(
        &pattern,
        &root("home").join(".claude/skills/note\u{17f}.md"),
        Case::Folded
    ));
}
