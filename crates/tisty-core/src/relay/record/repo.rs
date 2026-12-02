use super::format::REPO_LEN;

pub struct Rewrite {
    pub into: String,
    pub from: String,
}

pub fn normalized(url: &str, rewrites: &[Rewrite]) -> Option<String> {
    let url = rewritten(url.trim(), rewrites);
    let (host, path) = match url.split_once("://") {
        Some((scheme, rest)) => {
            if scheme.eq_ignore_ascii_case("file") {
                return None;
            }
            let (authority, path) = rest.split_once('/')?;
            let host = authority
                .rsplit_once('@')
                .map_or(authority, |(_, host)| host);
            let host = without_port(host);
            (host.to_string(), path.to_string())
        }
        None => {
            let (before, path) = url.split_once(':')?;
            if before.contains('/') || before.contains('\\') || before.len() < 2 {
                return None;
            }
            let host = before.rsplit_once('@').map_or(before, |(_, host)| host);
            (host.to_string(), path.to_string())
        }
    };
    let host = host.trim().to_lowercase();
    if host.is_empty()
        || !host
            .bytes()
            .all(|one| one.is_ascii_alphanumeric() || b".-_".contains(&one))
    {
        return None;
    }
    let path = path.trim().to_lowercase();
    let path = path
        .trim_matches('/')
        .trim_end_matches(".git")
        .trim_end_matches('/')
        .to_string();
    if path.is_empty()
        || path.contains("..")
        || path.contains('\\')
        || path.contains(char::is_whitespace)
    {
        return None;
    }
    Some(format!("{host}/{path}"))
}

fn rewritten(url: &str, rewrites: &[Rewrite]) -> String {
    rewrites
        .iter()
        .filter(|one| !one.from.is_empty() && url.starts_with(&one.from))
        .max_by_key(|one| one.from.len())
        .map_or_else(
            || url.to_string(),
            |one| format!("{}{}", one.into, &url[one.from.len()..]),
        )
}

fn without_port(host: &str) -> &str {
    match host.rsplit_once(':') {
        Some((name, port)) if port.bytes().all(|one| one.is_ascii_digit()) => name,
        _ => host,
    }
}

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
