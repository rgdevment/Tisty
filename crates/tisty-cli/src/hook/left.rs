use std::path::Path;

use super::asking::keyed;
use super::marks::Session;
use super::outside::is_handed_over;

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
    let how = match (is_handed_over(file), reached && markdown) {
        (true, _) => crate::mcp::HAND_IT_OVER,
        (false, true) => crate::mcp::BRING_IT_IN,
        (false, false) => crate::mcp::WRITE_IT_IN,
    };
    format!("- {}: {how}.", file.display())
}

fn claim(file: &Path) -> String {
    format!("left-{}", keyed(file))
}

#[cfg(test)]
#[path = "left_test.rs"]
mod tests;
