//! Which of the languages the system can check a document is read in, chosen without asking the system.

fn primary(tag: &str) -> &str {
    tag.split(['-', '_']).next().unwrap_or(tag)
}

pub(crate) fn tongue_chosen(
    supported: &[String],
    asked: Option<&str>,
    own: Option<&str>,
) -> Option<String> {
    let same = |a: &str, b: &str| a.eq_ignore_ascii_case(b);
    let kin = |a: &str, b: &str| same(primary(a), primary(b));
    let exact = |tag: &str| supported.iter().find(|one| same(one, tag)).cloned();
    let family = |tag: &str| supported.iter().find(|one| kin(one, tag)).cloned();
    let own = own.filter(|tag| !tag.is_empty());
    // Words read in a language they are not in would all be wrong, so no kin of theirs means no speller.
    let asked = asked.filter(|tag| !tag.is_empty()).or(own)?;
    exact(asked)
        .or_else(|| own.filter(|o| kin(asked, o)).and_then(exact))
        .or_else(|| family(asked))
}

#[cfg(test)]
#[path = "spelling_test.rs"]
mod tests;
