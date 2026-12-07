use crate::model::{RecordId, TaskId};

const PULLS: [&str; 4] = ["pull", "pulls", "merge_requests", "pull-requests"];
const ISSUES: &str = "issues";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Link {
    pub repo: Option<String>,
    pub number: Option<u64>,
    pulled: bool,
}

// Never a local path: it names a folder and its owner on one computer, and the log reaches all of them.
pub fn read(url: &str) -> Option<Link> {
    let (scheme, rest) = url.trim().split_once("://")?;
    if !scheme.eq_ignore_ascii_case("https") && !scheme.eq_ignore_ascii_case("http") {
        return None;
    }
    let rest = rest.split(['?', '#']).next().unwrap_or_default();
    let (authority, path) = rest.split_once('/').unwrap_or((rest, ""));
    let host = authority
        .rsplit_once('@')
        .map_or(authority, |(_, host)| host);
    let host = without_port(host).to_ascii_lowercase();
    if host.is_empty()
        || !host
            .bytes()
            .all(|one| one.is_ascii_alphanumeric() || b".-_".contains(&one))
    {
        return None;
    }
    let parts: Vec<String> = path
        .split('/')
        .filter(|one| !one.is_empty())
        .map(str::to_ascii_lowercase)
        .collect();
    let at = parts
        .iter()
        .position(|one| PULLS.contains(&one.as_str()) || one == ISSUES);
    let Some(at) = at else {
        return Some(Link {
            repo: None,
            number: None,
            pulled: false,
        });
    };
    let owned: Vec<&str> = parts[..at]
        .iter()
        .map(String::as_str)
        .filter(|one| *one != "-")
        .collect();
    let plain = owned.iter().all(|one| {
        !one.contains("..") && !one.contains('\\') && !one.contains(char::is_whitespace)
    });
    Some(Link {
        repo: (owned.len() >= 2 && plain).then(|| format!("{host}/{}", owned.join("/"))),
        number: parts.get(at + 1).and_then(|one| one.parse().ok()),
        pulled: parts[at] != ISSUES,
    })
}

pub fn is_web(url: &str) -> bool {
    read(url).is_some()
}

pub fn repo_of(url: &str) -> Option<String> {
    read(url)?.repo
}

// Two sessions that note the same pull request on a task meet in one record.
pub fn record_id(task: TaskId, url: &str) -> RecordId {
    let said = match read(url) {
        Some(Link {
            repo: Some(repo),
            number: Some(number),
            pulled,
        }) => format!(
            "{} {task} {repo} {number}",
            if pulled { "pull" } else { ISSUES }
        ),
        _ => format!("link {task} {}", url.trim().trim_end_matches('/')),
    };
    printed_id(&said)
}

// A branch noted before its pull request opened meets the same branch noted by another session.
pub fn branch_record_id(task: TaskId, repo: &str, branch: &str) -> RecordId {
    printed_id(&format!("branch {task} {repo} {branch}"))
}

fn printed_id(said: &str) -> RecordId {
    let printed = crate::attach::printed(said.as_bytes());
    ulid::Ulid::from(u128::from_str_radix(&printed[..32], 16).unwrap_or_default())
}

pub fn repo_named(said: &str) -> Option<String> {
    let said = said.trim().to_ascii_lowercase();
    let bare = ["https://", "http://"]
        .iter()
        .find_map(|scheme| said.strip_prefix(scheme))
        .unwrap_or(&said);
    let bare = bare.trim_end_matches('/').trim_end_matches(".git");
    let parts: Vec<&str> = bare.split('/').collect();
    let host = parts.first().copied().unwrap_or_default();
    let host_fits = host.contains('.')
        && host
            .bytes()
            .all(|one| one.is_ascii_alphanumeric() || b".-_".contains(&one));
    let path_fits = parts[1..].iter().all(|one| {
        !one.bytes().all(|byte| byte == b'.')
            && one
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || b".-_".contains(&byte))
    });
    (parts.len() >= 3 && host_fits && path_fits).then(|| parts.join("/"))
}

pub fn is_full_commit(said: &str) -> bool {
    matches!(said.len(), 40 | 64) && said.bytes().all(|one| one.is_ascii_hexdigit())
}

fn without_port(host: &str) -> &str {
    match host.rsplit_once(':') {
        Some((name, port)) if !port.is_empty() && port.bytes().all(|one| one.is_ascii_digit()) => {
            name
        }
        _ => host,
    }
}

#[cfg(test)]
#[path = "record_link_test.rs"]
mod tests;
