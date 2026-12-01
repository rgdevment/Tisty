use std::path::Path;

use super::asking::hashed;
use super::marks::Session;

const IMPORTED: [&str; 2] = ["md", "markdown"];

pub fn behind(session: &Session, reaches: impl Fn(&Path) -> bool) -> Option<String> {
    let named: Vec<String> = session
        .left_files()
        .into_iter()
        .filter(|file| file.is_file())
        .filter(|file| session.claim(&claim(file)))
        .map(|file| listed(&file, reaches(&file)))
        .collect();
    if named.is_empty() {
        return None;
    }
    Some(format!(
        "{}\n{}\n{}",
        crate::mcp::FILES_LEFT_OUTSIDE,
        named.join("\n"),
        crate::mcp::FILES_LEFT_THEN
    ))
}

pub fn brought_in(session: &Session, file: &Path) {
    session.claim(&claim(file));
}

fn listed(file: &Path, reached: bool) -> String {
    let markdown = file
        .extension()
        .is_some_and(|one| IMPORTED.contains(&one.to_string_lossy().to_lowercase().as_str()));
    let how = match reached && markdown {
        true => crate::mcp::BRING_IT_IN,
        false => crate::mcp::WRITE_IT_IN,
    };
    format!("- {}: {how}.", file.display())
}

fn claim(file: &Path) -> String {
    let said = file.to_string_lossy();
    let said = match cfg!(windows) {
        true => said.to_lowercase(),
        false => said.into_owned(),
    };
    format!("left-{}", hashed(&said))
}

#[cfg(test)]
#[path = "left_test.rs"]
mod tests;
