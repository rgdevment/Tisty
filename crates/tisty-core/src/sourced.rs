use crate::agent::{
    SHORTEST_KNOWN, a_key_named, a_link_with_a_password, a_secret_of_a_source, holds_a_secret,
};
use crate::record_link::{decoded, is_web, secret_params, without_params, without_user};
use crate::{State, TaskId};

const TRACKING: [&str; 12] = [
    "notification_referrer_id",
    "ref_src",
    "fbclid",
    "gclid",
    "gbraid",
    "wbraid",
    "msclkid",
    "mc_cid",
    "mc_eid",
    "igshid",
    "echobox",
    "xtor",
];

/// The source as it is kept: GitHub's other spellings as its page, without tracking or secrets.
pub fn kept(source: &str) -> (String, Vec<String>) {
    let one = source.trim();
    let one = github_page(one).unwrap_or_else(|| one.to_string());
    let mut dropped: Vec<String> = secret_params(&one)
        .into_iter()
        .filter(|param| a_secret_of_a_source(param))
        .map(|param| {
            let name = param.split('=').next().unwrap_or_default();
            format!("the `{name}` parameter of `source`")
        })
        .collect();
    if a_link_with_a_password(&one) {
        dropped.push("the password before the host of `source`".into());
    }
    let one = without_params(&without_user(&one), |param| {
        tracking(param) || a_secret_of_a_source(param)
    });
    (one, dropped)
}

/// The web page a source names, as it is kept, or none when it is not one over https. One with a password or a key is
/// none either: without it, it could be another page.
pub fn page(source: &str) -> Option<String> {
    let secure = |one: &str| {
        one.get(..8)
            .is_some_and(|scheme| scheme.eq_ignore_ascii_case("https://"))
    };
    let said = Some(source.trim()).filter(|one| secure(one))?;
    let (page, dropped) = kept(said);
    let whole = is_web(&page) && !page.chars().any(|c| c.is_whitespace() || c.is_control());
    (dropped.is_empty() && !carries_a_key(said) && secure(&page) && whole).then_some(page)
}

// All that follows the host, also in an address inside this one: nothing is taken out here, so it may look too close.
fn carries_a_key(link: &str) -> bool {
    const INSIDE: usize = 3;
    if a_key_named(link).is_some() {
        return true;
    }
    let host = link.find("://").map_or(0, |at| at + 3);
    let Some(at) = link[host..].find(['/', '?', '#']) else {
        return false;
    };
    let mut said = link[host + at..].to_string();
    for _ in 0..=INSIDE {
        if named_as_one(&said) || begins_as_one(&said) || an_address_with_one(&said) {
            return true;
        }
        let plain = decoded(&said);
        if plain == said {
            return false;
        }
        said = plain;
    }
    true
}

// `token=…`, whose name is what follows the last slash: in `/auth/token/list?id=5` nothing is named so.
fn named_as_one(said: &str) -> bool {
    let secret = |one: &str| a_secret_of_a_source(one) || holds_a_secret(one);
    said.split(['?', '&', '#', ';']).any(|piece| {
        let name = piece.split('=').next().unwrap_or_default();
        let starts = name.rfind('/').map_or(0, |at| at + 1);
        secret(&piece[starts..]) || piece.split('/').any(secret)
    })
}

fn begins_as_one(said: &str) -> bool {
    said.split(|one: char| !(one.is_ascii_alphanumeric() || matches!(one, '_' | '-' | '.')))
        .filter(|word| word.len() >= SHORTEST_KNOWN)
        .any(|word| a_key_named(word).is_some_and(|start| !reads_as_a_title(&word[start.len()..])))
}

// `sk-learn-user-guide` and `ASIA-Pacific-report-2026` begin as a key does, and are words with a dash between them.
fn reads_as_a_title(rest: &str) -> bool {
    const SHORT: usize = 8;
    let words: Vec<&str> = rest
        .split(['-', '_', '.'])
        .filter(|one| !one.is_empty())
        .collect();
    let plain = |one: &&str| {
        one.len() < SHORT
            || one.bytes().all(|byte| byte.is_ascii_alphabetic())
            || one.bytes().all(|byte| byte.is_ascii_digit())
    };
    words.len() > 1 && words.iter().all(plain)
}

fn an_address_with_one(said: &str) -> bool {
    said.match_indices("://")
        .any(|(at, _)| a_link_with_a_password(&said[at..]))
        || said
            .match_indices("https://")
            .any(|(at, _)| a_key_named(&said[at..]).is_some())
}

fn tracking(param: &str) -> bool {
    let name = param
        .split('=')
        .next()
        .unwrap_or_default()
        .to_ascii_lowercase();
    name.starts_with("utm_") || TRACKING.contains(&name.as_str())
}

const CLONED: [&str; 2] = ["git@github.com:", "ssh://git@github.com/"];
const API: [&str; 2] = [
    "https://api.github.com/repos/",
    "http://api.github.com/repos/",
];
const BARE: [&str; 5] = [
    "http://github.com/",
    "https://www.github.com/",
    "http://www.github.com/",
    "github.com/",
    "www.github.com/",
];

fn github_page(said: &str) -> Option<String> {
    let lower = said.to_ascii_lowercase();
    let after = |all: &[&str]| {
        all.iter()
            .find(|one| lower.starts_with(**one))
            .map(|one| &said[one.len()..])
    };
    if let Some(rest) = after(&CLONED) {
        return Some(format!("https://github.com/{}", without_git(rest)));
    }
    if let Some(rest) = after(&API) {
        return api_page(rest).map(|page| format!("https://github.com/{page}"));
    }
    if let Some(rest) = after(&BARE) {
        return Some(format!("https://github.com/{rest}"));
    }
    short_page(said)
}

fn without_git(path: &str) -> String {
    let (path, rest) = path.split_at(path.find(['?', '#']).unwrap_or(path.len()));
    let path = path.trim_end_matches('/');
    format!("{}{rest}", path.strip_suffix(".git").unwrap_or(path))
}

fn api_page(path: &str) -> Option<String> {
    let (path, query) = path.split_at(path.find(['?', '#']).unwrap_or(path.len()));
    let parts: Vec<&str> = path.trim_end_matches('/').split('/').collect();
    let [owner, repo, kind, number] = parts.as_slice() else {
        return None;
    };
    let kind = match kind.to_ascii_lowercase().as_str() {
        "pulls" => "pull",
        "issues" => "issues",
        _ => return None,
    };
    number
        .bytes()
        .all(|one| one.is_ascii_digit())
        .then(|| format!("{owner}/{repo}/{kind}/{number}{query}"))
}

fn short_page(said: &str) -> Option<String> {
    let (repo, number) = said.split_once('#')?;
    let (owner, name) = repo.split_once('/')?;
    let plain = |one: &str| {
        !one.is_empty()
            && !one.starts_with('.')
            && one
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || b"._-".contains(&byte))
    };
    let numbered = !number.is_empty() && number.bytes().all(|one| one.is_ascii_digit());
    (plain(owner) && plain(name) && numbered)
        .then(|| format!("https://github.com/{owner}/{name}/issues/{number}"))
}

/// «sereno#1», «sereno: #1» and «Sereno #1» name the same message, and a second filing of one
/// is a duplicate however it was written.
pub fn alike(source: &str) -> String {
    let one = kept(source).0;
    if let Some(page) = web_page(&with_its_host_low(&one)) {
        return page;
    }
    let one = one.to_lowercase();
    let mut out = String::with_capacity(one.len());
    let mut space = false;
    for c in one.chars() {
        match c.is_whitespace() {
            true => space = !out.is_empty(),
            false => {
                if c == '#' {
                    while out.ends_with(':') || out.ends_with(' ') {
                        out.pop();
                    }
                } else if space {
                    out.push(' ');
                }
                space = false;
                out.push(c);
            }
        }
    }
    out
}

// Only a host is the same in any case: past it, one letter can name another page. GitHub tells no case apart.
fn with_its_host_low(link: &str) -> String {
    let start = link.find("://").map_or(0, |at| at + 3);
    let end = link[start..]
        .find(['/', '?', '#'])
        .map_or(link.len(), |at| start + at);
    let low = link[..end].to_ascii_lowercase();
    match low.as_str() {
        "https://github.com" => link.to_lowercase(),
        _ => format!("{low}{}", &link[end..]),
    }
}

// `#gid=2` opens another sheet and `#/a` another view, where `#install` or `#heading=h.1` is only a place in the page.
fn view_of(place: &str) -> Option<&str> {
    match place.contains('/') || place.starts_with('!') {
        true => Some(place),
        false => place.split('&').find(|one| one.starts_with("gid=")),
    }
}

/// A link names one page whatever its anchor or closing slash; its query, or a route or a sheet after `#`, can name
/// another page.
fn web_page(link: &str) -> Option<String> {
    let rest = link
        .strip_prefix("https://")
        .or_else(|| link.strip_prefix("http://"))?;
    let scheme = &link[..link.len() - rest.len()];
    let (rest, place) = rest.split_once('#').unwrap_or((rest, ""));
    // What follows `:~:` only marks words of the page, and a `?` with nothing after it says nothing.
    let place = place.split(":~:").next().unwrap_or_default();
    let place = place.trim_end_matches('?');
    let (path, query) = match rest.split_once('?') {
        Some((path, query)) => (path, Some(query)),
        None => (rest, None),
    };
    let mut page = format!("{scheme}{}", path.trim_end_matches('/'));
    if let Some(query) = query.filter(|one| !one.is_empty()) {
        page.push('?');
        page.push_str(query);
    }
    if let Some(view) = view_of(place) {
        page.push('#');
        page.push_str(view);
    }
    Some(page)
}

// Spellings of one source filed apart before they were read alike: the live one answers for all, and one the person let
// go only when there is no other.
pub fn already(state: &State, source: &str) -> Option<TaskId> {
    let want = one(source);
    let same = |other: &str| one(other) == want;
    let here = state
        .tasks
        .values()
        .filter(|task| task.source.as_deref().is_some_and(same))
        .max_by_key(|task| (task.is_open(), !task.folded(), task.id))
        .map(|task| task.id);
    here.or_else(|| {
        let gone = state.sourced.iter().filter(|(one, _)| same(one));
        gone.map(|(_, id)| *id)
            .max_by_key(|id| (!state.is_erased(*id), *id))
    })
}

/// What every spelling of one source shares.
pub(crate) fn one(source: &str) -> String {
    one_number(&alike(source))
}

// On GitHub a pull request and an issue share their numbers, and `owner/repo#n` names either.
fn one_number(page: &str) -> String {
    let Some(path) = page.strip_prefix("https://github.com/") else {
        return page.to_string();
    };
    match path.split('/').collect::<Vec<_>>().as_slice() {
        [owner, repo, "pull", number] if number.bytes().all(|one| one.is_ascii_digit()) => {
            format!("https://github.com/{owner}/{repo}/issues/{number}")
        }
        _ => page.to_string(),
    }
}

#[cfg(test)]
#[path = "sourced_test.rs"]
mod tests;
