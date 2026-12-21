use crate::agent::{
    A_CREDENTIAL, KNOWN_STARTS, SHORTEST_KNOWN, a_key_named, a_link_with_a_password,
    holds_a_secret, links_in, opens_a_private_key, secrets_in, written_with,
};
use crate::record_link::{secret_params, without_params};

pub const REMOVED: &str = "[secret removed]";
const KEY_REMOVED: &str = "[private key removed]";

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Cut {
    pub text: String,
    /// Named only, never with its value.
    pub dropped: Vec<String>,
}

/// A document keeps its own words and its warning; only a link's secret goes.
pub fn links_cut(text: &str) -> Cut {
    let mut dropped = Vec::new();
    let text = text
        .split_inclusive('\n')
        .map(|line| links_of(line, false, &mut dropped))
        .collect();
    Cut { text, dropped }
}

pub fn all_cut(text: &str) -> Cut {
    let credentials: Vec<usize> = secrets_in(text.as_bytes())
        .into_iter()
        .filter(|one| one.why == A_CREDENTIAL)
        .map(|one| one.line)
        .collect();
    let mut dropped = Vec::new();
    let mut out = String::with_capacity(text.len());
    let lines: Vec<&str> = text.split_inclusive('\n').collect();
    let mut in_a_key = false;
    let mut of_an_open_key = 0;
    for (at, line) in lines.iter().enumerate() {
        let (body, end) = ended(line);
        if of_an_open_key > 0 {
            of_an_open_key -= 1;
            continue;
        }
        if in_a_key {
            in_a_key = !body.contains("-----END");
            continue;
        }
        let closed = lines[at..].iter().any(|one| one.contains("-----END"));
        if opens_a_private_key(body) && closed {
            note(&mut dropped, "a private key".into());
            out.push_str(KEY_REMOVED);
            out.push_str(end);
            in_a_key = !body.contains("-----END");
            continue;
        }
        if opens_a_private_key(body) && !closed {
            let after = key_lines(&lines[at + 1..]);
            if after > 0 || key_beside(body) {
                note(&mut dropped, "a private key".into());
                out.push_str(KEY_REMOVED);
                out.push_str(end);
                of_an_open_key = after;
                continue;
            }
        }
        let body = match credentials.contains(&(at + 1)) {
            true => credential_cut(body, &mut dropped),
            false => body.to_string(),
        };
        let body = links_of(&body, true, &mut dropped);
        out.push_str(&keys_cut(&body, &mut dropped));
        out.push_str(end);
    }
    Cut { text: out, dropped }
}

// A key is written in lines of 64 or more; a word or a path a person leaves alone on a line is shorter than this.
const SHORTEST_KEY_LINE: usize = 40;

fn of_a_key(one: char) -> bool {
    one.is_ascii_alphanumeric() || matches!(one, '+' | '/' | '=')
}

// What a quote, a table or a line of code puts around each line of a key.
fn bare(line: &str) -> &str {
    let around = |one: char| {
        one.is_whitespace() || matches!(one, '>' | '|' | '"' | '\'' | '`' | ',' | ';' | '\\')
    };
    let line = line.trim();
    // A plus sign belongs to a key too, so only one that joins two quoted pieces goes.
    let joined = line.strip_suffix('+').map(str::trim_end);
    let line = joined
        .filter(|piece| piece.ends_with(['"', '\'']))
        .unwrap_or(line);
    let line = line.trim_matches(around);
    line.strip_suffix("\\n").unwrap_or(line).trim_end()
}

// A key pasted short has no last line to say where it ends: only what reads as one goes, and the words after it stay.
fn key_lines(after: &[&str]) -> usize {
    let mut whole = 0;
    for (at, line) in after.iter().enumerate() {
        let line = bare(line);
        let begun = whole > 0;
        let key = !line.is_empty() && line.chars().all(of_a_key);
        let header = line.starts_with("Proc-Type:") || line.starts_with("DEK-Info:");
        // Its last line may be short, but only right under another of its own.
        if key && (line.len() >= SHORTEST_KEY_LINE || (begun && whole == at)) {
            whole = at + 1;
        } else if !line.is_empty() && (begun || !header) {
            break;
        }
    }
    whole
}

// One written in a single line, with spaces or spelled out line ends where its own were.
fn key_beside(line: &str) -> bool {
    line.rsplit("PRIVATE KEY-----")
        .next()
        .unwrap_or_default()
        .replace("\\n", " ")
        .split(|one| !of_a_key(one))
        .any(|run| run.len() >= SHORTEST_KEY_LINE)
}

fn ended(line: &str) -> (&str, &str) {
    let body = line.trim_end_matches(['\n', '\r']);
    (body, &line[body.len()..])
}

fn note(dropped: &mut Vec<String>, what: String) {
    if !dropped.contains(&what) {
        dropped.push(what);
    }
}

fn credential_cut(line: &str, dropped: &mut Vec<String>) -> String {
    let Some((_, name, why, value)) = written_with(line, '=').or_else(|| written_with(line, ':'))
    else {
        return line.to_string();
    };
    if why != A_CREDENTIAL || value.is_empty() {
        return line.to_string();
    }
    let from = value.as_ptr() as usize - line.as_ptr() as usize;
    note(dropped, format!("the value of `{name}`"));
    format!("{}{REMOVED}{}", &line[..from], &line[from + value.len()..])
}

fn links_of(line: &str, hooks: bool, dropped: &mut Vec<String>) -> String {
    let mut out = line.to_string();
    for (from, to) in links_in(line).into_iter().rev() {
        let kept = link_cut(&line[from..to], hooks, dropped);
        out.replace_range(from..to, &kept);
    }
    out
}

fn link_cut(link: &str, hooks: bool, dropped: &mut Vec<String>) -> String {
    if hooks
        && let Some(hook) = KNOWN_STARTS
            .iter()
            .find(|one| one.contains("://") && link.starts_with(**one))
        && link.len() >= SHORTEST_KNOWN.max(hook.len() + 1)
    {
        note(dropped, format!("the key of a `{hook}` link"));
        return format!("{hook}{REMOVED}");
    }
    let mut out = link.to_string();
    if a_link_with_a_password(&out)
        && let Some((scheme, rest)) = out.split_once("://")
    {
        let ends = rest.find(['/', '?', '#']).unwrap_or(rest.len());
        let (authority, after) = rest.split_at(ends);
        let host = authority
            .rsplit_once('@')
            .map_or(authority, |(_, host)| host);
        out = format!("{scheme}://{host}{after}");
        note(dropped, "the password of a link".into());
    }
    let names: Vec<String> = secret_params(&out)
        .into_iter()
        .filter(|one| holds_a_secret(one))
        .map(|one| one.split('=').next().unwrap_or_default().to_string())
        .collect();
    if names.is_empty() {
        return out;
    }
    for name in names {
        note(dropped, format!("the `{name}` parameter of a link"));
    }
    without_params(&out, holds_a_secret)
}

fn keys_cut(line: &str, dropped: &mut Vec<String>) -> String {
    let mut out = String::with_capacity(line.len());
    let mut at = 0;
    while let Some(one) = line[at..].chars().next() {
        let rest = &line[at..];
        let bounded = line[..at]
            .chars()
            .next_back()
            .is_none_or(|before| !before.is_alphanumeric());
        if bounded {
            let runs = rest
                .find(|one: char| !(one.is_ascii_alphanumeric() || matches!(one, '_' | '-' | '.')))
                .unwrap_or(rest.len());
            let word = rest[..runs].trim_end_matches(['.', '-']);
            if word.len() >= SHORTEST_KNOWN
                && let Some(named) = a_key_named(word).filter(|one| !one.contains("://"))
            {
                note(dropped, format!("a `{named}` key"));
                out.push_str(REMOVED);
                at += word.len();
                continue;
            }
        }
        out.push(one);
        at += one.len_utf8();
    }
    out
}

#[cfg(test)]
#[path = "secrets_out_test.rs"]
mod tests;
