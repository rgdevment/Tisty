use crate::model::{RecordId, Task, TaskId};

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

/// Past this a link is no link a person would read, and the log carries it to every computer.
pub const LINK_AT_MOST: usize = 2_000;

/// What is kept of a record's link reaches every computer as it was written, so it holds no name
/// or key before its host, no space and nothing that is not printed.
pub fn keepable(url: &str) -> bool {
    let url = url.trim();
    is_web(url)
        && !names_someone(url)
        && url.chars().count() <= LINK_AT_MOST
        && !url
            .chars()
            .any(|one| one.is_control() || one.is_whitespace())
}

/// A user, a password or a token written before the host, such as `https://me:key@host/...`.
pub fn names_someone(url: &str) -> bool {
    let Some((_, rest)) = url.trim().split_once("://") else {
        return false;
    };
    let rest = rest.split(['?', '#']).next().unwrap_or_default();
    rest.split('/').next().unwrap_or_default().contains('@')
}

/// The link with what stands before its host taken out, cut at the host's own `@`.
pub fn without_someone(url: &str) -> String {
    let url = url.trim();
    let Some((scheme, rest)) = url.split_once("://") else {
        return url.to_string();
    };
    let ends = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    let (authority, after) = rest.split_at(ends);
    let host = authority
        .rsplit_once('@')
        .map_or(authority, |(_, host)| host);
    format!("{scheme}://{host}{after}")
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

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct LinkedPr {
    pub url: String,
    pub repo: String,
    pub number: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
}

// Notes written before records existed only link their pull requests; they read apart, with no stage.
pub fn linked_prs(task: &Task) -> Vec<LinkedPr> {
    let recorded: Vec<RecordId> = task
        .records
        .iter()
        .flat_map(|one| {
            [
                Some(one.id),
                one.url.as_deref().map(|url| record_id(task.id, url)),
            ]
        })
        .flatten()
        .collect();
    let mut seen: Vec<RecordId> = Vec::new();
    let mut all: Vec<LinkedPr> = task
        .references()
        .into_iter()
        .filter_map(|one| {
            let url = without_someone(&one.target);
            if !keepable(&url) {
                return None;
            }
            let Link {
                repo: Some(repo),
                number: Some(number),
                pulled: true,
            } = read(&url)?
            else {
                return None;
            };
            let id = record_id(task.id, &url);
            if recorded.contains(&id) || seen.contains(&id) {
                return None;
            }
            seen.push(id);
            Some(LinkedPr {
                url,
                repo,
                number,
                label: one.label.filter(|said| !said.trim().is_empty()),
            })
        })
        .collect();
    all.sort_by(|a, b| (&a.repo, a.number).cmp(&(&b.repo, b.number)));
    all
}

// A part's own record of the same pull request already tells it, under the part.
pub fn linked_prs_beside_parts(state: &crate::state::State, task: &Task) -> Vec<LinkedPr> {
    let held: Vec<(String, u64)> = state
        .parts_of(task.id)
        .flat_map(|part| part.records.iter())
        .filter_map(|one| read(one.url.as_deref()?))
        .filter_map(|link| Some((link.repo?, link.number?)))
        .collect();
    linked_prs(task)
        .into_iter()
        .filter(|one| !held.contains(&(one.repo.clone(), one.number)))
        .collect()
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
