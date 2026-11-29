use super::*;

const COMMAND: &str = "C:\\Tisty\\tisty.exe";

fn value(text: &str) -> ::toml::Table {
    text.parse().unwrap()
}

#[test]
fn a_table_lands_at_the_end_of_a_file_that_had_none() {
    let was = "model = \"gpt\"\n\n[windows]\nsandbox = \"elevated\"\n";

    let now = set(was, "mcp_servers", "tisty", COMMAND).unwrap();

    let read = value(&now);
    assert_eq!(
        read["mcp_servers"]["tisty"]["args"][0].as_str(),
        Some("mcp")
    );
    assert_eq!(read["windows"]["sandbox"].as_str(), Some("elevated"));
    assert_eq!(read["model"].as_str(), Some("gpt"));
}

#[test]
fn the_table_already_there_is_repointed_and_the_rest_kept_verbatim() {
    let was = "model = \"gpt\"\n\n[projects.'d:\\code\\thing']\ntrust_level = \"trusted\"\n\n[mcp_servers.tisty]\ncommand = \"C:\\\\Old\\\\tisty.exe\"\nargs = [\"mcp\"]\n";

    let now = set(was, "mcp_servers", "tisty", COMMAND).unwrap();

    assert!(now.contains("[projects.'d:\\code\\thing']"), "{now}");
    assert_eq!(now.match_indices("[mcp_servers.tisty]").count(), 1);
    assert_eq!(
        value(&now)["mcp_servers"]["tisty"]["command"].as_str(),
        Some("C:\\Tisty\\tisty.exe")
    );
}

#[test]
fn a_table_in_the_middle_does_not_swallow_what_follows_it() {
    let was = "[mcp_servers.tisty]\ncommand = \"old\"\n\n[mcp_servers.sereno]\ncommand = \"s\"\n";

    let now = set(was, "mcp_servers", "tisty", COMMAND).unwrap();

    let read = value(&now);
    assert_eq!(read["mcp_servers"]["sereno"]["command"].as_str(), Some("s"));
    assert_eq!(
        read["mcp_servers"]["tisty"]["command"].as_str(),
        Some("C:\\Tisty\\tisty.exe")
    );
}

#[test]
fn a_name_in_quotes_is_the_same_table() {
    let was = "[mcp_servers.\"tisty\"]\ncommand = \"old\"\n";

    let now = set(was, "mcp_servers", "tisty", COMMAND).unwrap();

    assert_eq!(now.match_indices("mcp_servers").count(), 1, "{now}");
}

#[test]
fn an_empty_file_gets_the_table_alone() {
    let now = set("", "mcp_servers", "tisty", COMMAND).unwrap();

    assert_eq!(
        value(&now)["mcp_servers"]["tisty"]["args"][0].as_str(),
        Some("mcp")
    );
}

#[test]
fn a_file_that_does_not_parse_is_left_alone() {
    assert_eq!(set("model = \n[[[", "mcp_servers", "tisty", COMMAND), None);
}

#[test]
fn a_server_written_inline_is_repointed_where_it_is_and_one_beside_it_is_refused() {
    let was = "mcp_servers = { tisty = { command = \"x\" } }\n";
    let now = set(was, "mcp_servers", "tisty", COMMAND).unwrap();
    assert_eq!(now.match_indices("mcp_servers").count(), 1, "{now}");
    assert_eq!(
        reads(&now, "mcp_servers", "tisty").as_deref(),
        Some(COMMAND)
    );

    let other = "mcp_servers = { sereno = { command = \"x\" } }\n";
    assert_eq!(set(other, "mcp_servers", "tisty", COMMAND), None);
}

#[test]
fn the_command_is_read_back() {
    let was = "[mcp_servers.tisty]\ncommand = \"C:\\\\Tisty\\\\tisty.exe\"\nargs = [\"mcp\"]\n";

    assert_eq!(
        reads(was, "mcp_servers", "tisty").unwrap(),
        "C:\\Tisty\\tisty.exe"
    );
    assert_eq!(reads(was, "mcp_servers", "sereno"), None);
}

#[test]
fn taking_it_out_leaves_the_neighbours_alone() {
    let was = "model = \"gpt\"\n\n[mcp_servers.tisty]\ncommand = \"t\"\n\n[mcp_servers.sereno]\ncommand = \"s\"\n";

    let now = unset(was, "mcp_servers", "tisty").unwrap();

    let read = value(&now);
    assert!(read["mcp_servers"].get("tisty").is_none());
    assert_eq!(read["mcp_servers"]["sereno"]["command"].as_str(), Some("s"));
    assert_eq!(read["model"].as_str(), Some("gpt"));
}

#[test]
fn taking_out_what_was_never_there_says_so() {
    assert_eq!(unset("model = \"gpt\"\n", "mcp_servers", "tisty"), None);
}

fn repointed(was: &str) -> String {
    set(was, "mcp_servers", "tisty", COMMAND).unwrap()
}

#[test]
fn a_value_over_several_lines_is_changed_whole_and_the_file_still_reads() {
    let was = "model = \"gpt\"\n\n[mcp_servers.tisty]\ncommand = 'C:\\Old\\tisty.exe'\nargs = [\n  \"mcp\",\n]\nstartup_timeout_sec = 20\n\n[mcp_servers.other]\ncommand = \"x\"\n";

    let now = repointed(was);

    let read = value(&now);
    assert_eq!(
        read["mcp_servers"]["tisty"]["command"].as_str(),
        Some("C:\\Tisty\\tisty.exe")
    );
    assert_eq!(
        read["mcp_servers"]["tisty"]["startup_timeout_sec"].as_integer(),
        Some(20)
    );
    assert_eq!(read["mcp_servers"]["other"]["command"].as_str(), Some("x"));
    assert_eq!(read["model"].as_str(), Some("gpt"));
}

#[test]
fn a_key_in_quotes_is_not_written_twice() {
    let was = "[mcp_servers.tisty]\n\"command\" = 'C:\\Old\\tisty.exe'\nargs = [\"mcp\"]\n";

    let read = value(&repointed(was));

    assert_eq!(
        read["mcp_servers"]["tisty"]["command"].as_str(),
        Some("C:\\Tisty\\tisty.exe")
    );
}

#[test]
fn a_line_inside_a_persons_text_is_not_taken_for_ours() {
    let was = "[mcp_servers.tisty]\ncommand = 'C:\\Old\\tisty.exe'\nargs = [\"mcp\"]\nnote = \"\"\"\nuse\nargs = none\n[mcp_servers.tisty]\n\"\"\"\n";

    let read = value(&repointed(was));

    assert_eq!(
        read["mcp_servers"]["tisty"]["note"].as_str(),
        Some("use\nargs = none\n[mcp_servers.tisty]\n")
    );
}

#[test]
fn every_way_of_writing_the_entry_is_repointed_and_the_rest_kept_to_the_byte() {
    for was in [
        "# mine\r\n[mcp_servers.tisty] # ours\r\ncommand = 'C:\\Old\\tisty.exe' # why\r\nargs = [\"mcp\"]\r\n\r\n[other]\r\na = 1\r\n",
        "mcp_servers.tisty.command = 'C:\\Old\\tisty.exe'\nmcp_servers.tisty.args = [\"mcp\"]\n",
        "[mcp_servers]\ntisty = { command = 'C:\\Old\\tisty.exe', args = [\"mcp\"] }\n",
        "[mcp_servers.\"tisty\"]\ncommand = 'C:\\Old\\tisty.exe'\nargs = [\n  \"mcp\", # only\n]\n",
    ] {
        let now = repoint(was, "mcp_servers", "tisty", "C:\\Tisty\\tisty.exe").unwrap();

        assert_eq!(
            reads(&now, "mcp_servers", "tisty").as_deref(),
            Some("C:\\Tisty\\tisty.exe"),
            "{now}"
        );
        assert_eq!(
            now.replace("\"C:\\\\Tisty\\\\tisty.exe\"", "@")
                .replace("'C:\\Tisty\\tisty.exe'", "@"),
            was.replace("'C:\\Old\\tisty.exe'", "@"),
            "only the program changes"
        );
    }
}

#[test]
fn taking_it_out_never_leaves_a_file_that_does_not_read() {
    let was = "[mcp_servers.tisty]\ncommand = 't'\nargs = [\n  [\"a\"],\n]\nnote = \"\"\"\n[x]\n\"\"\"\n\n[other]\na = 1\n";

    let now = unset(was, "mcp_servers", "tisty").unwrap();

    let read = value(&now);
    assert!(
        read.get("mcp_servers")
            .is_none_or(|it| it.get("tisty").is_none())
    );
    assert_eq!(read["other"]["a"].as_integer(), Some(1));
}

#[test]
fn taking_it_out_leaves_the_comments_around_it() {
    let was =
        "# mine\n[a]\nb = 1\n\n# my servers\n[mcp_servers.tisty]\ncommand = \"t\"\n\n[c]\nd = 2\n";

    let now = unset(was, "mcp_servers", "tisty").unwrap();

    assert_eq!(now, "# mine\n[a]\nb = 1\n\n# my servers\n[c]\nd = 2\n");
}

const KEY: &str = "mcp_servers";

fn entries(text: &str) -> Vec<::toml::Table> {
    value(text)[KEY]
        .as_array()
        .unwrap()
        .iter()
        .map(|one| one.as_table().unwrap().clone())
        .collect()
}

fn ours(text: &str) -> ::toml::Table {
    entries(text)
        .into_iter()
        .find(|one| one["name"].as_str() == Some("tisty"))
        .unwrap()
}

#[test]
fn an_array_entry_lands_in_an_empty_file_whole() {
    let now = set_array("", KEY, "tisty", COMMAND).unwrap();

    let one = ours(&now);
    assert_eq!(one["transport"].as_str(), Some("stdio"));
    assert_eq!(one["command"].as_str(), Some(COMMAND));
    assert_eq!(one["args"].as_array().unwrap().len(), 1);
    assert_eq!(one["args"][0].as_str(), Some("mcp"));
    assert_eq!(entries(&now).len(), 1);
    assert_eq!(reads_array(&now, KEY, "tisty").as_deref(), Some(COMMAND));
    assert!(holds_array(&now, KEY, "tisty"));
}

#[test]
fn an_array_entry_lands_in_a_blank_file_too() {
    let now = set_array("\n  \n", KEY, "tisty", COMMAND).unwrap();
    assert_eq!(entries(&now).len(), 1);
}

#[test]
fn an_array_entry_lands_after_comments_and_a_sibling_and_keeps_both() {
    let was = "# my vibe\nactive_model = \"x\"\n\n# the first\n[[mcp_servers]]\nname = \"other\"\ntransport = \"http\"\nurl = \"https://x\"\n";

    let now = set_array(was, KEY, "tisty", COMMAND).unwrap();

    assert!(now.starts_with(was), "{now}");
    assert!(now.contains("# my vibe") && now.contains("# the first"));
    let all = entries(&now);
    assert_eq!(all.len(), 2);
    assert_eq!(all[0]["name"].as_str(), Some("other"));
    assert_eq!(all[0]["url"].as_str(), Some("https://x"));
    assert_eq!(all[1]["name"].as_str(), Some("tisty"));
    assert_eq!(value(&now)["active_model"].as_str(), Some("x"));
}

#[test]
fn a_file_without_a_final_newline_still_gets_a_clean_entry() {
    let now = set_array("active_model = \"x\"", KEY, "tisty", COMMAND).unwrap();
    assert!(
        now.starts_with("active_model = \"x\"\n\n[[mcp_servers]]"),
        "{now}"
    );
    assert_eq!(ours(&now)["command"].as_str(), Some(COMMAND));
}

#[test]
fn an_entry_already_there_is_repointed_and_a_missing_field_is_filled() {
    let was = "[[mcp_servers]]\nname = \"tisty\"\ncommand = \"/old/tisty\"\n\n[[mcp_servers]]\nname = \"other\"\ncommand = \"o\"\n";

    let now = set_array(was, KEY, "tisty", COMMAND).unwrap();

    let one = ours(&now);
    assert_eq!(one["command"].as_str(), Some(COMMAND));
    assert_eq!(one["transport"].as_str(), Some("stdio"));
    assert_eq!(one["args"][0].as_str(), Some("mcp"));
    assert_eq!(entries(&now).len(), 2);
    assert_eq!(now.matches("name = \"tisty\"").count(), 1);
    assert!(now.contains("name = \"other\"\ncommand = \"o\""));
}

#[test]
fn a_wrong_transport_or_args_are_set_right_and_the_other_fields_kept() {
    let was = "[[mcp_servers]]\nname = \"tisty\"\ntransport = \"http\"\ncommand = \"/old\"\nargs = [\"x\", \"y\"]\nenv = { A = \"1\" }\n";

    let now = set_array(was, KEY, "tisty", COMMAND).unwrap();

    let one = ours(&now);
    assert_eq!(one["transport"].as_str(), Some("stdio"));
    assert_eq!(one["args"].as_array().unwrap().len(), 1);
    assert_eq!(one["args"][0].as_str(), Some("mcp"));
    assert_eq!(one["env"]["A"].as_str(), Some("1"));
}

#[test]
fn setting_the_same_entry_twice_changes_nothing() {
    let once = set_array("# top\n", KEY, "tisty", COMMAND).unwrap();
    let twice = set_array(&once, KEY, "tisty", COMMAND).unwrap();
    assert_eq!(once, twice);
}

#[test]
fn an_array_entry_in_crlf_is_written_and_read_in_crlf() {
    let was = "# mine\r\nactive_model = \"x\"\r\n";

    let now = set_array(was, KEY, "tisty", COMMAND).unwrap();

    assert!(now.starts_with(was));
    assert!(!now[was.len()..].contains("\n\n"), "{now:?}");
    assert_eq!(
        now.matches("\r\n").count(),
        now.matches('\n').count(),
        "{now:?}"
    );
    assert_eq!(ours(&now)["command"].as_str(), Some(COMMAND));
    let off = unset_array(&now, KEY, "tisty").unwrap();
    assert!(off.starts_with(was), "{off:?}");
    assert!(!holds_array(&off, KEY, "tisty"));
}

#[test]
fn a_bom_is_kept_through_set_repoint_and_unset() {
    let was = "\u{feff}# mine\n[[mcp_servers]]\nname = \"other\"\ncommand = \"o\"\n";

    let now = set_array(was, KEY, "tisty", COMMAND).unwrap();
    assert!(now.starts_with('\u{feff}'));
    assert_eq!(reads_array(&now, KEY, "tisty").as_deref(), Some(COMMAND));

    let moved = repoint_array(&now, KEY, "tisty", "/new/tisty").unwrap();
    assert!(moved.starts_with('\u{feff}'));
    assert_eq!(
        reads_array(&moved, KEY, "tisty").as_deref(),
        Some("/new/tisty")
    );
    assert_eq!(entries(&moved[3..]).len(), 2);

    let off = unset_array(&moved, KEY, "tisty").unwrap();
    assert!(off.starts_with('\u{feff}'));
    assert_eq!(off.trim_end(), was.trim_end());
}

#[test]
fn a_bom_alone_in_the_file_counts_as_empty() {
    let now = set_array("\u{feff}", KEY, "tisty", COMMAND).unwrap();
    assert_eq!(
        ours(now.trim_start_matches('\u{feff}'))["command"].as_str(),
        Some(COMMAND)
    );
}

#[test]
fn an_empty_inline_array_gets_our_entry_in_place_and_keeps_the_comment_and_position() {
    let was = "# servers I use
mcp_servers = []
other = 1
";

    let now = set_array(was, KEY, "tisty", COMMAND).unwrap();

    assert!(
        now.starts_with(
            "# servers I use
mcp_servers = [{"
        ),
        "{now}"
    );
    assert!(
        now.ends_with(
            "
other = 1
"
        ),
        "{now}"
    );
    assert_eq!(now.matches("mcp_servers").count(), 1, "{now}");
    assert_eq!(entries(&now).len(), 1);
    assert_eq!(ours(&now)["transport"].as_str(), Some("stdio"));
    assert_eq!(ours(&now)["args"][0].as_str(), Some("mcp"));
    assert_eq!(value(&now)["other"].as_integer(), Some(1));
    assert_eq!(reads_array(&now, KEY, "tisty").as_deref(), Some(COMMAND));
    assert!(holds_array(&now, KEY, "tisty"));
}

#[test]
fn an_empty_inline_array_keeps_a_comment_below_it_too() {
    let was = "mcp_servers = []
# a
other = 1
";

    let now = set_array(was, KEY, "tisty", COMMAND).unwrap();

    assert!(
        now.contains(
            "
# a
other = 1
"
        ),
        "{now}"
    );
    assert_eq!(entries(&now).len(), 1);
}

#[test]
fn setting_then_taking_out_on_an_empty_inline_array_gives_the_file_back() {
    for was in [
        "# servers I use
mcp_servers = []
",
        "# servers I use
mcp_servers = []
other = 1
",
        "model = \"x\"

# servers I use
mcp_servers = []

[tail]
z = 1
",
    ] {
        let on = set_array(was, KEY, "tisty", COMMAND).unwrap();
        let off = unset_array(&on, KEY, "tisty").unwrap();
        assert_eq!(off, was);
    }
}

#[test]
fn an_array_written_inline_is_repointed_where_it_is() {
    let was = "mcp_servers = [{ name = \"other\", command = \"o\" }, { name = \"tisty\", transport = \"stdio\", command = \"/old\", args = [\"mcp\"] }]\n";

    let now = set_array(was, KEY, "tisty", COMMAND).unwrap();

    assert_eq!(now.matches("mcp_servers").count(), 1, "{now}");
    assert_eq!(ours(&now)["command"].as_str(), Some(COMMAND));
    assert_eq!(entries(&now)[0]["command"].as_str(), Some("o"));
    assert_eq!(entries(&now).len(), 2);
    assert_eq!(reads_array(&now, KEY, "tisty").as_deref(), Some(COMMAND));

    let moved = repoint_array(was, KEY, "tisty", "/new").unwrap();
    assert_eq!(reads_array(&moved, KEY, "tisty").as_deref(), Some("/new"));
    assert_eq!(entries(&moved).len(), 2);
}

#[test]
fn an_inline_entry_with_a_missing_field_is_filled() {
    let was = "mcp_servers = [{ name = \"tisty\", command = \"/old\" }]\n";

    let now = set_array(was, KEY, "tisty", COMMAND).unwrap();

    let one = ours(&now);
    assert_eq!(one["transport"].as_str(), Some("stdio"));
    assert_eq!(one["args"][0].as_str(), Some("mcp"));
    assert_eq!(one["command"].as_str(), Some(COMMAND));
}

#[test]
fn an_inline_array_loses_only_our_entry() {
    let was = "# c\nmcp_servers = [{ name = \"other\", command = \"o\" }, { name = \"tisty\", command = \"t\" }]\n";

    let now = unset_array(was, KEY, "tisty").unwrap();

    assert!(now.contains("# c"));
    assert_eq!(entries(&now).len(), 1);
    assert_eq!(entries(&now)[0]["name"].as_str(), Some("other"));
}

#[test]
fn an_inline_array_holding_only_ours_is_left_empty_and_its_comment_stays() {
    let was = "# mine
mcp_servers = [{ name = \"tisty\", transport = \"stdio\", command = \"t\", args = [\"mcp\"] }]
keep = 1
";

    let now = unset_array(was, KEY, "tisty").unwrap();

    assert_eq!(
        now,
        "# mine
mcp_servers = []
keep = 1
"
    );
    assert!(!holds_array(&now, KEY, "tisty"));
    assert!(value(&now)[KEY].as_array().unwrap().is_empty());
}

#[test]
fn an_inline_array_with_another_server_beside_ours_keeps_the_other() {
    for was in [
        "# mine
mcp_servers = [{ name = \"tisty\", command = \"t\" }, { name = \"other\", command = \"o\" }]
",
        "# mine
mcp_servers = [{ name = \"other\", command = \"o\" }, { name = \"tisty\", command = \"t\" }]
",
    ] {
        let now = unset_array(was, KEY, "tisty").unwrap();

        assert!(
            now.starts_with(
                "# mine
mcp_servers = ["
            ),
            "{now}"
        );
        let all = entries(&now);
        assert_eq!(all.len(), 1);
        assert_eq!(all[0]["name"].as_str(), Some("other"));
        assert_eq!(all[0]["command"].as_str(), Some("o"));
        assert!(!now.contains("tisty"));
    }
}

#[test]
fn a_value_that_is_not_an_array_is_refused() {
    for was in [
        "mcp_servers = \"nope\"\n",
        "mcp_servers = 3\n",
        "[mcp_servers]\nx = 1\n",
        "[mcp_servers.tisty]\ncommand = \"t\"\n",
    ] {
        assert!(set_array(was, KEY, "tisty", COMMAND).is_none(), "{was}");
        assert!(repoint_array(was, KEY, "tisty", COMMAND).is_none(), "{was}");
        assert!(unset_array(was, KEY, "tisty").is_none(), "{was}");
        assert!(!holds_array(was, KEY, "tisty"), "{was}");
        assert!(reads_array(was, KEY, "tisty").is_none(), "{was}");
    }
}

#[test]
fn a_file_that_does_not_parse_is_left_alone_by_every_array_edit() {
    let was = "[[mcp_servers\nname = ";
    assert!(set_array(was, KEY, "tisty", COMMAND).is_none());
    assert!(repoint_array(was, KEY, "tisty", COMMAND).is_none());
    assert!(unset_array(was, KEY, "tisty").is_none());
    assert!(reads_array(was, KEY, "tisty").is_none());
    assert!(!sound_array(was, was, KEY, "tisty"));
}

#[test]
fn an_entry_of_another_name_is_never_read_as_ours() {
    let was = "[[mcp_servers]]\nname = \"other\"\ncommand = \"o\"\n";
    assert!(reads_array(was, KEY, "tisty").is_none());
    assert!(!holds_array(was, KEY, "tisty"));
    assert!(repoint_array(was, KEY, "tisty", COMMAND).is_none());
    assert!(unset_array(was, KEY, "tisty").is_none());
}

#[test]
fn an_entry_without_a_command_holds_but_reads_nothing() {
    let was = "[[mcp_servers]]\nname = \"tisty\"\ntransport = \"stdio\"\n";
    assert!(holds_array(was, KEY, "tisty"));
    assert!(reads_array(was, KEY, "tisty").is_none());
    assert!(repoint_array(was, KEY, "tisty", COMMAND).is_none());
    let now = set_array(was, KEY, "tisty", COMMAND).unwrap();
    assert_eq!(reads_array(&now, KEY, "tisty").as_deref(), Some(COMMAND));
}

#[test]
fn repointing_changes_the_command_alone_and_keeps_every_other_byte() {
    let was = "# top\n[[mcp_servers]]\nname = \"other\"\ncommand = \"o\" # mine\n\n# ours\n[[mcp_servers]]\nname = \"tisty\" # n\ntransport = \"stdio\"\ncommand = \"/old\" # c\nargs = [\"mcp\"]\n\n[model]\nx = 1\n";

    let now = repoint_array(was, KEY, "tisty", "/new/tisty").unwrap();

    assert_eq!(now, was.replace("\"/old\"", "\"/new/tisty\""));
}

#[test]
fn repointing_to_a_path_with_backslashes_reads_back_the_same() {
    let was = "[[mcp_servers]]\nname = \"tisty\"\ntransport = \"stdio\"\ncommand = \"/old\"\nargs = [\"mcp\"]\n";
    let now = repoint_array(was, KEY, "tisty", COMMAND).unwrap();
    assert_eq!(reads_array(&now, KEY, "tisty").as_deref(), Some(COMMAND));
}

#[test]
fn taking_ours_out_keeps_the_comments_and_the_siblings() {
    let was = "# top\nmodel = \"x\"\n\n# first\n[[mcp_servers]]\nname = \"a\"\ncommand = \"a\"\n\n# ours\n[[mcp_servers]]\nname = \"tisty\"\ntransport = \"stdio\"\ncommand = \"t\"\nargs = [\"mcp\"]\n\n# last\n[[mcp_servers]]\nname = \"b\"\ncommand = \"b\"\n\n[model_extra]\nz = 1\n";

    let now = unset_array(was, KEY, "tisty").unwrap();

    assert!(now.contains("# top") && now.contains("# first") && now.contains("# last"));
    assert!(!now.contains("tisty"));
    let names: Vec<String> = entries(&now)
        .iter()
        .map(|one| one["name"].as_str().unwrap().to_string())
        .collect();
    assert_eq!(names, ["a", "b"]);
    assert_eq!(value(&now)["model_extra"]["z"].as_integer(), Some(1));
    assert_eq!(value(&now)["model"].as_str(), Some("x"));
}

#[test]
fn taking_out_the_last_entry_leaves_the_rest_of_the_file() {
    let was = "# top\nmodel = \"x\"\n\n[[mcp_servers]]\nname = \"tisty\"\ntransport = \"stdio\"\ncommand = \"t\"\nargs = [\"mcp\"]\n";

    let now = unset_array(was, KEY, "tisty").unwrap();

    assert!(now.contains("# top") && now.contains("model = \"x\""));
    assert!(value(&now).get(KEY).is_none());
    assert!(!now.contains("mcp_servers"));
}

#[test]
fn taking_out_the_only_thing_in_the_file_leaves_it_empty() {
    let now = set_array("", KEY, "tisty", COMMAND).unwrap();
    assert_eq!(unset_array(&now, KEY, "tisty").unwrap(), "");
}

#[test]
fn setting_then_taking_out_gives_the_file_back() {
    for was in [
        "",
        "# top\nmodel = \"x\"\n",
        "# top\nmodel = \"x\"\n\n[[mcp_servers]]\nname = \"a\"\ncommand = \"a\"\n",
        "model = \"x\"\r\n",
    ] {
        let on = set_array(was, KEY, "tisty", COMMAND).unwrap();
        assert_eq!(
            unset_array(&on, KEY, "tisty").unwrap().trim_end(),
            was.trim_end(),
            "{was:?}"
        );
    }
}

#[test]
fn a_subtable_of_ours_goes_with_it_and_a_subtable_of_a_sibling_stays() {
    let was = "[[mcp_servers]]\nname = \"a\"\ncommand = \"a\"\n\n[mcp_servers.env]\nA = \"1\"\n\n[[mcp_servers]]\nname = \"tisty\"\ncommand = \"t\"\n\n[mcp_servers.env]\nB = \"2\"\n";

    let now = unset_array(was, KEY, "tisty").unwrap();

    let all = entries(&now);
    assert_eq!(all.len(), 1);
    assert_eq!(all[0]["name"].as_str(), Some("a"));
    assert_eq!(all[0]["env"]["A"].as_str(), Some("1"));
    assert!(!now.contains("B = "));
}

#[test]
fn a_head_written_with_spaces_and_a_comment_is_still_ours_to_take_out() {
    let was = "[[ mcp_servers ]] # mine\nname = \"tisty\"\ncommand = \"t\"\n\n[other]\nx = 1\n";

    let now = unset_array(was, KEY, "tisty").unwrap();

    assert!(!now.contains("tisty"));
    assert_eq!(value(&now)["other"]["x"].as_integer(), Some(1));
}

#[test]
fn the_array_edit_is_sound_when_only_our_entry_changed() {
    let was = "# a\nmodel = \"x\"\n\n[[mcp_servers]]\nname = \"o\"\ncommand = \"o\"\n";
    let now = set_array(was, KEY, "tisty", COMMAND).unwrap();
    assert!(sound_array(was, &now, KEY, "tisty"));
    assert!(sound_array(&now, was, KEY, "tisty"));
    assert!(sound_array("", "", KEY, "tisty"));
    let moved = repoint_array(&now, KEY, "tisty", "/z").unwrap();
    assert!(sound_array(&now, &moved, KEY, "tisty"));
}

#[test]
fn the_array_edit_is_not_sound_when_anything_else_changed() {
    let was = "model = \"x\"\n\n[[mcp_servers]]\nname = \"o\"\ncommand = \"o\"\n";
    let now = set_array(was, KEY, "tisty", COMMAND).unwrap();

    assert!(!sound_array(
        was,
        &now.replace("model = \"x\"", "model = \"y\""),
        KEY,
        "tisty"
    ));
    assert!(!sound_array(
        was,
        &now.replace("command = \"o\"", "command = \"p\""),
        KEY,
        "tisty"
    ));
    assert!(!sound_array(
        &now,
        &format!(
            "extra = 1
{now}"
        ),
        KEY,
        "tisty"
    ));
    assert!(!sound_array(&now, "not toml [", KEY, "tisty"));
    assert!(!sound_array("not toml [", &now, KEY, "tisty"));
    let without_sibling = "model = \"x\"\n";
    assert!(!sound_array(was, without_sibling, KEY, "tisty"));
}

#[test]
fn the_table_edit_is_sound_when_only_our_table_changed() {
    let was = "model = \"x\"\n\n[mcp_servers.other]\ncommand = \"o\"\n";
    let now = set(was, "mcp_servers", "tisty", COMMAND).unwrap();

    assert!(same_but(was, &now, "mcp_servers", "tisty"));
    assert!(!same_but("", &now, "mcp_servers", "tisty"));
    assert!(same_but("", "", "mcp_servers", "tisty"));
    assert!(!same_but(
        was,
        &now.replace("model = \"x\"", "model = \"y\""),
        "mcp_servers",
        "tisty"
    ));
    assert!(!same_but(
        was,
        &now.replace("command = \"o\"", "command = \"p\""),
        "mcp_servers",
        "tisty"
    ));
    assert!(!same_but(was, "[broken", "mcp_servers", "tisty"));
}
