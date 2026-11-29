use super::catalog::{Paste, Shape};

fn quoted(said: &str) -> String {
    serde_json::Value::from(said).to_string()
}

/// The fields ours in a JSON entry, each with whether it is set over what is there.
pub fn fields(shape: Shape, command: &str) -> Vec<(&'static str, String, bool)> {
    let args = ("args", "[\"mcp\"]".to_string(), true);
    let command_alone = ("command", quoted(command), true);
    match shape {
        Shape::Plain => vec![command_alone, args],
        Shape::Stdio => vec![("type", quoted("stdio"), true), command_alone, args],
        Shape::Copilot => vec![
            ("type", quoted("local"), true),
            command_alone,
            args,
            ("tools", "[\"*\"]".to_string(), false),
        ],
        Shape::Opencode => vec![
            ("type", quoted("local"), true),
            ("command", format!("[{}, \"mcp\"]", quoted(command)), true),
            ("enabled", "true".to_string(), false),
        ],
        Shape::Toml | Shape::TomlArray | Shape::Manual | Shape::Patch => Vec::new(),
    }
}

pub fn toml_entry(command: &str) -> String {
    format!(
        "command = {}\nargs = [\"mcp\"]",
        ::toml::Value::from(command)
    )
}

/// What a person pastes by hand: the entry in the shape the assistant reads, under its key.
pub fn snippet(shape: Shape, key: &str, name: &str, command: &str) -> String {
    match shape {
        Shape::Toml => format!("[{key}.{name}]\n{}", toml_entry(command)),
        Shape::TomlArray => format!(
            "[[{key}]]\nname = {}\ntransport = \"stdio\"\n{}",
            ::toml::Value::from(name),
            toml_entry(command)
        ),
        Shape::Manual => by_hand(Paste::default(), key, name, command),
        Shape::Patch => super::patch::pasted(key, name, command),
        _ => {
            let inner: Vec<String> = fields(shape, command)
                .into_iter()
                .map(|(field, value, _)| format!("    \"{field}\": {value}"))
                .collect();
            format!(
                "\"{key}\": {{\n  \"{name}\": {{\n{}\n  }}\n}}",
                inner.join(",\n")
            )
        }
    }
}

pub fn by_hand(paste: Paste, key: &str, name: &str, command: &str) -> String {
    match paste {
        Paste::YamlList => format!(
            "{key}:\n  - name: {name}\n    type: stdio\n    command: {}\n    args: [mcp]",
            quoted(command)
        ),
        Paste::YamlMap => format!(
            "{key}:\n  {name}:\n    type: stdio\n    name: {name}\n    enabled: true\n    cmd: {}\n    args: [mcp]",
            quoted(command)
        ),
        Paste::Shell => format!(
            "{key} add {name} --command {} --args mcp",
            shell_quoted(command)
        ),
        Paste::Json => nested_json(key, name, command),
    }
}

fn shell_quoted(said: &str) -> String {
    format!("'{}'", said.replace('\'', r"'\''"))
}

fn nested_json(key: &str, name: &str, command: &str) -> String {
    let entry = serde_json::json!({ "command": command, "args": ["mcp"] });
    let mut tree = serde_json::Map::from_iter([(name.to_string(), entry)]);
    for step in key.rsplit('.') {
        tree = serde_json::Map::from_iter([(step.to_string(), serde_json::Value::Object(tree))]);
    }
    serde_json::to_string_pretty(&tree).unwrap_or_default()
}

#[cfg(test)]
#[path = "shape_test.rs"]
mod tests;
