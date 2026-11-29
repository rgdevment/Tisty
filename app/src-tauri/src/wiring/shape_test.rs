use super::*;

#[test]
fn copilot_is_told_its_type_and_every_tool() {
    let named: Vec<&str> = fields(Shape::Copilot, "x")
        .iter()
        .map(|(field, _, _)| *field)
        .collect();
    assert_eq!(named, ["type", "command", "args", "tools"]);
}

#[test]
fn opencode_gets_the_command_as_one_list() {
    let all = fields(Shape::Opencode, "C:\\T\\tisty.exe");
    let command = &all
        .iter()
        .find(|(field, _, _)| *field == "command")
        .unwrap()
        .1;
    let read: serde_json::Value = serde_json::from_str(command).unwrap();
    assert_eq!(read, serde_json::json!(["C:\\T\\tisty.exe", "mcp"]));
}

#[test]
fn a_snippet_by_hand_parses_once_wrapped() {
    let said = snippet(Shape::Stdio, "servers", "tisty", "/usr/bin/tisty");
    let read: serde_json::Value = serde_json::from_str(&format!("{{{said}}}")).unwrap();
    assert_eq!(read["servers"]["tisty"]["type"], "stdio");
}

#[test]
fn the_patch_snippet_shows_the_row_to_paste() {
    let said = snippet(
        Shape::Patch,
        "@deepseek-ai/dsh-mcp-client",
        "tisty",
        "/usr/bin/tisty",
    );
    assert!(said.contains("- id: 'tisty'"));
    assert!(said.contains("name: '@deepseek-ai/dsh-mcp-client'"));
    assert!(said.contains("command: '/usr/bin/tisty'"));
    assert!(said.contains("args: [mcp]"));
}

#[test]
fn the_shell_line_quotes_a_path_with_spaces_and_a_single_quote() {
    let said = by_hand(Paste::Shell, "mcp", "tisty", "/Users/o'neil/My Apps/tisty");
    assert_eq!(
        said,
        "mcp add tisty --command '/Users/o'\\''neil/My Apps/tisty' --args mcp"
    );
    let plain = by_hand(Paste::Shell, "mcp", "tisty", "/usr/bin/tisty");
    assert_eq!(plain, "mcp add tisty --command '/usr/bin/tisty' --args mcp");
}

#[test]
fn the_shell_line_keeps_a_windows_path_as_it_is() {
    let said = by_hand(
        Paste::Shell,
        "mcp",
        "tisty",
        "C:\\Program Files\\Tisty\\tisty.exe",
    );
    assert_eq!(
        said,
        "mcp add tisty --command 'C:\\Program Files\\Tisty\\tisty.exe' --args mcp"
    );
}

#[test]
fn the_json_paste_nests_a_dotted_key_and_parses() {
    let said = by_hand(Paste::Json, "mcp.servers", "tisty", "C:\\T\\tisty.exe");
    let read: serde_json::Value = serde_json::from_str(&said).unwrap();
    assert_eq!(
        read["mcp"]["servers"]["tisty"]["command"],
        "C:\\T\\tisty.exe"
    );
    assert_eq!(
        read["mcp"]["servers"]["tisty"]["args"],
        serde_json::json!(["mcp"])
    );
    assert_eq!(read.as_object().unwrap().len(), 1);
    assert_eq!(read["mcp"].as_object().unwrap().len(), 1);
}

#[test]
fn the_json_paste_of_a_plain_key_is_one_level() {
    let said = by_hand(Paste::Json, "servers", "tisty", "/x");
    let read: serde_json::Value = serde_json::from_str(&said).unwrap();
    assert_eq!(read["servers"]["tisty"]["command"], "/x");
}

#[test]
fn goose_is_pasted_as_a_map_of_extensions() {
    let said = by_hand(Paste::YamlMap, "extensions", "tisty", "/usr/bin/tisty");
    assert_eq!(
        said,
        "extensions:\n  tisty:\n    type: stdio\n    name: tisty\n    enabled: true\n    cmd: \"/usr/bin/tisty\"\n    args: [mcp]"
    );
}

#[test]
fn continue_is_pasted_as_a_list_and_that_is_the_default() {
    let said = by_hand(Paste::YamlList, "mcpServers", "tisty", "/usr/bin/tisty");
    assert_eq!(
        said,
        "mcpServers:\n  - name: tisty\n    type: stdio\n    command: \"/usr/bin/tisty\"\n    args: [mcp]"
    );
    assert_eq!(Paste::default(), Paste::YamlList);
    assert_eq!(
        snippet(Shape::Manual, "mcpServers", "tisty", "/usr/bin/tisty"),
        said
    );
}

#[test]
fn the_toml_array_snippet_shows_one_entry_of_the_array() {
    let said = snippet(Shape::TomlArray, "mcp_servers", "tisty", "/usr/bin/tisty");
    let read: ::toml::Table = said.parse().unwrap();
    let one = &read["mcp_servers"][0];
    assert_eq!(one["name"].as_str(), Some("tisty"));
    assert_eq!(one["transport"].as_str(), Some("stdio"));
    assert_eq!(one["command"].as_str(), Some("/usr/bin/tisty"));
    assert_eq!(one["args"][0].as_str(), Some("mcp"));
}

#[test]
fn the_toml_snippet_shows_a_table_under_the_key() {
    let said = snippet(Shape::Toml, "mcp_servers", "tisty", "C:\\T\\tisty.exe");
    let read: ::toml::Table = said.parse().unwrap();
    assert_eq!(
        read["mcp_servers"]["tisty"]["command"].as_str(),
        Some("C:\\T\\tisty.exe")
    );
}

#[test]
fn the_shapes_that_are_not_json_have_no_fields() {
    for shape in [Shape::Toml, Shape::TomlArray, Shape::Manual, Shape::Patch] {
        assert!(fields(shape, "x").is_empty());
    }
}
