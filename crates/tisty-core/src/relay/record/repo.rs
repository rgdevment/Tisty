use super::format::REPO_LEN;

pub use crate::local_git::{Rewrite, normalized};

pub fn key(store: &str, origin: &str) -> Option<String> {
    use hmac::{KeyInit, Mac};
    let mut mac = hmac::Hmac::<sha2::Sha256>::new_from_slice(store.as_bytes()).ok()?;
    mac.update(origin.as_bytes());
    Some(
        mac.finalize()
            .into_bytes()
            .iter()
            .take(REPO_LEN / 2)
            .map(|one| format!("{one:02x}"))
            .collect(),
    )
}

pub fn matches_rule(origin: &str, rule: &str) -> bool {
    let rule = rule.trim().trim_matches('/').to_lowercase();
    !rule.is_empty() && (origin == rule || origin.starts_with(&format!("{rule}/")))
}

#[cfg(test)]
#[path = "repo_test.rs"]
mod tests;
