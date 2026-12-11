#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Doc,
    Link,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize)]
pub struct Ref {
    pub kind: Kind,
    pub target: String,
    pub label: Option<String>,
}

pub const DOC: &str = "tisty:doc/";
pub const TASK: &str = "tisty:task/";

const DOC_ADDRESS: &str = "tisty://doc";
const TASK_ADDRESS: &str = "tisty://task";

// Only the id is read: the names before `?id=` are words for a reader, and go stale.
pub fn addressed(said: &str) -> Option<(bool, &str)> {
    let headed = |scheme: &str| {
        said.get(..scheme.len())
            .is_some_and(|head| head.eq_ignore_ascii_case(scheme))
    };
    let (task, rest) = match () {
        _ if headed(DOC_ADDRESS) => (false, &said[DOC_ADDRESS.len()..]),
        _ if headed(TASK_ADDRESS) => (true, &said[TASK_ADDRESS.len()..]),
        _ => return None,
    };
    let (words, id) = rest.split_once("?id=")?;
    let plain = words.is_empty() || (words.starts_with('/') && !words.contains(['?', '#']));
    let whole = !id.is_empty()
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-'));
    (plain && whole).then_some((task, id))
}

pub fn aimed_at(text: &str, at: usize) -> Option<std::ops::Range<usize>> {
    if text.as_bytes().get(at) != Some(&b'[') {
        return None;
    }
    let shut = shuts(&text[at + 1..])?;
    let open = at + 1 + shut + 1;
    if text.as_bytes().get(open) != Some(&b'(') {
        return None;
    }
    let from = open + 1;
    let tail = &text[from..];
    if tail.trim_start().starts_with('<') {
        let opened = tail.find('<')?;
        let shut = opened + tail[opened..].find('>')?;
        return Some(from + opened + 1..from + shut);
    }
    let close = tail.find(')')?;
    let inside = &tail[..close];
    let lead = inside.len() - inside.trim_start().len();
    let target = inside[lead..].split_whitespace().next()?;
    Some(from + lead..from + lead + target.len())
}

pub fn card(file: &str, title: &str) -> String {
    format!("![{}]({DOC}{file})", labelled(title))
}

/// Words fit to stand between a link's brackets.
pub fn labelled(title: &str) -> String {
    title
        .chars()
        .flat_map(|c| {
            let slash = matches!(c, '[' | ']' | '\\').then_some('\\');
            slash.into_iter().chain(std::iter::once(c))
        })
        .collect()
}

pub fn papers(text: &str) -> Vec<String> {
    let mut found: Vec<String> = Vec::new();
    for (_, one) in papered(text) {
        if !found.contains(&one) {
            found.push(one);
        }
    }
    found
}

// Read with the walk that decides the reading order, so the two never disagree about code.
pub fn paper_lines(text: &str) -> Vec<(String, usize)> {
    let line_of = lines_of(text);
    papered(text)
        .into_iter()
        .map(|(at, file)| (file, line_of(at)))
        .collect()
}

/// Every link outside code, each time it is written, with the byte it starts at.
pub fn link_spots(text: &str) -> Vec<(Link, usize)> {
    let code = crate::fences::fenced_spans(text);
    let bytes = text.as_bytes();
    marked_past(text, &code)
        .into_iter()
        .filter(|(_, one)| one.kind == Kind::Link)
        .map(|(at, one)| {
            let card = at > 0 && bytes[at - 1] == b'!';
            let link = Link {
                target: one.target,
                card,
            };
            (link, at)
        })
        .collect()
}

/// Every picture outside code with the words in its brackets, empty when it has none.
pub fn pictures(text: &str) -> Vec<(String, String)> {
    let code = crate::fences::fenced_spans(text);
    let bytes = text.as_bytes();
    marked_past(text, &code)
        .into_iter()
        .filter(|(at, one)| one.kind == Kind::Link && *at > 0 && bytes[at - 1] == b'!')
        .map(|(_, one)| {
            (
                one.target,
                one.label.as_deref().map(unescaped).unwrap_or_default(),
            )
        })
        .collect()
}

/// A link to a document, split into the document's name and the heading it lands on, if any.
pub fn doc_aimed(target: &str) -> Option<(&str, Option<&str>)> {
    let named = target.strip_prefix(DOC)?;
    Some(match named.split_once('#') {
        Some((file, heading)) => (
            file.trim(),
            Some(heading.trim()).filter(|one| !one.is_empty()),
        ),
        None => (named.trim(), None),
    })
}

fn lines_of(text: &str) -> impl Fn(usize) -> usize {
    let mut lines: Vec<usize> = vec![0];
    for (at, one) in text.char_indices() {
        if one == '\n' {
            lines.push(at + 1);
        }
    }
    move |at: usize| match lines.binary_search(&at) {
        Ok(one) => one,
        Err(one) => one - 1,
    }
}

// Only a card places a page: a plain link is a mention, and a card inside code is an example.
fn papered(text: &str) -> Vec<(usize, String)> {
    carded(text)
        .into_iter()
        .filter_map(|(at, one)| {
            one.target
                .strip_prefix(DOC)
                .map(|file| (at, file.to_string()))
        })
        .collect()
}

fn carded(text: &str) -> Vec<(usize, Ref)> {
    let code = crate::fences::fenced_spans(text);
    let bytes = text.as_bytes();
    marked_past(text, &code)
        .into_iter()
        .filter(|(at, _)| *at > 0 && bytes[at - 1] == b'!')
        .filter(|(_, one)| one.target.starts_with(DOC))
        .collect()
}

/// Each page card with its words, written once: a page renamed since keeps its old name there.
pub fn paper_labels(text: &str) -> Vec<(String, String)> {
    let mut found: Vec<(String, String)> = Vec::new();
    for (_, one) in carded(text) {
        let (Some(file), Some(label)) = (one.target.strip_prefix(DOC), one.label) else {
            continue;
        };
        if !found.iter().any(|(had, _)| had == file) {
            found.push((file.to_string(), unescaped(&label)));
        }
    }
    found
}

fn unescaped(label: &str) -> String {
    let mut said = String::with_capacity(label.len());
    let mut chars = label.chars().peekable();
    while let Some(c) = chars.next() {
        match chars.next_if(|next| c == '\\' && matches!(next, '[' | ']' | '\\')) {
            Some(kept) => said.push(kept),
            None => said.push(c),
        }
    }
    said
}

pub fn extract(text: &str) -> Vec<Ref> {
    let mut found: Vec<Ref> = Vec::new();
    for (_, one) in marked_past(text, &[]) {
        if !found
            .iter()
            .any(|held| held.target == one.target && held.kind == one.kind)
        {
            found.push(one);
        }
    }
    found
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Link {
    pub target: String,
    pub card: bool,
}

pub fn links(text: &str) -> Vec<Link> {
    let code = crate::fences::fenced_spans(text);
    let bytes = text.as_bytes();
    let mut found: Vec<Link> = Vec::new();
    let mut seen: std::collections::BTreeSet<(String, bool)> = Default::default();
    for (at, one) in marked_past(text, &code) {
        if one.kind != Kind::Link {
            continue;
        }
        let card = at > 0 && bytes[at - 1] == b'!';
        if seen.insert((one.target.clone(), card)) {
            found.push(Link {
                target: one.target,
                card,
            });
        }
    }
    found
}

fn marked_past(text: &str, code: &[(usize, usize)]) -> Vec<(usize, Ref)> {
    let mut found: Vec<(usize, Ref)> = Vec::new();
    let where_at = std::cell::Cell::new(0usize);
    let mut keep = |one: Ref| found.push((where_at.get(), one));

    let mut past = 0;
    let bytes = text.as_bytes();
    let mut at = 0;
    while at < bytes.len() {
        while code.get(past).is_some_and(|(_, to)| *to <= at) {
            past += 1;
        }
        if let Some((from, to)) = code.get(past)
            && at >= *from
        {
            at = *to;
            continue;
        }
        let rest = &text[at..];
        where_at.set(at);
        at = match bytes[at] {
            b'`' => past_code(text, at),
            b'[' if rest.starts_with("[[") => named(rest, at, &mut keep),
            b'[' => linked(text, at, &mut keep),
            b'<' => tagged(rest, at, &mut keep),
            b'h' if rest.starts_with("http://") || rest.starts_with("https://") => {
                bare(rest, at, &mut keep)
            }
            _ => at + next_char(bytes, at),
        };
    }
    found
}

pub(crate) fn next_char(bytes: &[u8], at: usize) -> usize {
    let mut step = 1;
    while at + step < bytes.len() && bytes[at + step] & 0xC0 == 0x80 {
        step += 1;
    }
    step
}

pub(crate) fn past_code(text: &str, at: usize) -> usize {
    let fence = text[at..].bytes().take_while(|b| *b == b'`').count();
    let mut from = at + fence;
    while let Some(next) = text[from..].find('`') {
        let start = from + next;
        let run = text[start..].bytes().take_while(|b| *b == b'`').count();
        if run == fence {
            return start + run;
        }
        from = start + run;
    }
    at + fence
}

fn named(rest: &str, at: usize, keep: &mut impl FnMut(Ref)) -> usize {
    let Some((end, name)) = wiki(rest) else {
        return at + 2;
    };
    if let Some(name) = name {
        keep(Ref {
            kind: Kind::Doc,
            target: name.to_string(),
            label: None,
        });
    }
    at + end + 2
}

/// Where a `[[name]]` opening `rest` ends, and its name when it names something.
pub(crate) fn wiki(rest: &str) -> Option<(usize, Option<&str>)> {
    let end = rest.find("]]")?;
    let name = rest[2..end].trim();
    Some((
        end,
        (!name.is_empty() && !name.contains(['\n', '['])).then_some(name),
    ))
}

pub fn shuts(rest: &str) -> Option<usize> {
    let mut escaped = false;
    let mut any = None;
    for (at, c) in rest.char_indices() {
        if escaped {
            escaped = false;
            if c == ']' && any.is_none() {
                any = Some(at);
            }
            continue;
        }
        match c {
            '\\' => escaped = true,
            ']' => return Some(at),
            '[' | '\n' => return None,
            _ => {}
        }
    }
    any
}

pub(crate) fn linked(text: &str, at: usize, keep: &mut impl FnMut(Ref)) -> usize {
    let rest = &text[at + 1..];
    let Some(shut) = shuts(rest) else {
        return at + 1;
    };
    let label = &rest[..shut];

    let after = at + 1 + shut + 1;
    if text.as_bytes().get(after) == Some(&b':') && !label.starts_with('^') && leads(text, at) {
        return defined(text, after + 1, keep);
    }
    if text.as_bytes().get(after) != Some(&b'(') {
        return at + 1;
    }
    let tail = &text[after + 1..];

    let (target, close) = match tail.trim_start().strip_prefix('<') {
        Some(_) => {
            let opened = tail.find('<').unwrap_or(0);
            let Some(shut) = tail[opened..].find('>').map(|n| opened + n) else {
                return at + 1;
            };
            match tail[shut..].find(')') {
                Some(paren) => (&tail[opened + 1..shut], shut + paren),
                None => return at + 1,
            }
        }
        None => {
            let Some(close) = tail.find(')') else {
                return at + 1;
            };
            (tail[..close].split_whitespace().next().unwrap_or(""), close)
        }
    };
    if !target.is_empty() {
        let label = label.trim();
        keep(Ref {
            kind: Kind::Link,
            target: target.to_string(),
            label: (!label.is_empty()).then(|| label.to_string()),
        });
    }
    after + 1 + close + 1
}

fn leads(text: &str, at: usize) -> bool {
    let line = text[..at].rfind('\n').map_or(0, |n| n + 1);
    text[line..at].chars().all(|c| c == ' ' || c == '>')
}

// A picture written as `![p][1]` is named only by the line that defines `[1]`.
fn defined(text: &str, from: usize, keep: &mut impl FnMut(Ref)) -> usize {
    let line = text[from..].find('\n').map_or(text.len(), |n| from + n);
    let said = text[from..line].trim();
    let target = match said.strip_prefix('<') {
        Some(wrapped) => wrapped.split('>').next().unwrap_or(""),
        None => said.split_whitespace().next().unwrap_or(""),
    };
    if !target.is_empty() {
        keep(Ref {
            kind: Kind::Link,
            target: target.to_string(),
            label: None,
        });
    }
    line
}

// An aligned paragraph is html, and a file named only there would read as loose and be swept.
pub(crate) fn tagged(rest: &str, at: usize, keep: &mut impl FnMut(Ref)) -> usize {
    let opens = rest[1..]
        .chars()
        .next()
        .is_some_and(|c| c.is_ascii_alphabetic() || c == '/');
    // A tag ends before a blank line, or one stray angle would swallow every reference after it.
    let shut = rest.find("\n\n").unwrap_or(rest.len());
    let Some(end) = opens.then(|| rest[..shut].find('>')).flatten() else {
        return at + 1;
    };
    let tag = &rest[..end];
    // A real tag holds no other tag nor a Markdown link; one that does began at a stray angle.
    if !tag.contains('=') || tag[1..].contains('<') || tag.contains("](") {
        return at + 1;
    }
    for name in ["href", "src"] {
        let Some(target) = valued(tag, name).map(str::trim) else {
            continue;
        };
        if !target.is_empty() {
            keep(Ref {
                kind: Kind::Link,
                target: target
                    .replace("&lt;", "<")
                    .replace("&gt;", ">")
                    .replace("&amp;", "&"),
                label: None,
            });
        }
    }
    at + end + 1
}

fn valued<'a>(tag: &'a str, name: &str) -> Option<&'a str> {
    let lower = tag.to_ascii_lowercase();
    let mut from = 0;
    while let Some(found) = lower[from..].find(name).map(|n| from + n) {
        from = found + name.len();
        if !lower[..found].ends_with(char::is_whitespace) {
            continue;
        }
        let Some(value) = tag[from..].trim_start().strip_prefix('=') else {
            continue;
        };
        let value = value.trim_start();
        return match value.chars().next() {
            Some(quote @ ('"' | '\'')) => value[1..].find(quote).map(|n| &value[1..1 + n]),
            _ => {
                let word = value.split_whitespace().next().unwrap_or("");
                let closes = word.len() == value.len();
                Some(if closes {
                    word.strip_suffix('/').unwrap_or(word)
                } else {
                    word
                })
            }
        };
    }
    None
}

pub(crate) fn bare(rest: &str, at: usize, keep: &mut impl FnMut(Ref)) -> usize {
    let end = rest
        .find(|c: char| c.is_whitespace() || c == '<' || c == '>')
        .unwrap_or(rest.len());
    let url = unpunctuated(&rest[..end]);

    if url.len() > url.find("//").map_or(0, |n| n + 2) {
        keep(Ref {
            kind: Kind::Link,
            target: url.to_string(),
            label: None,
        });
    }
    at + end
}

pub(crate) fn unpunctuated(url: &str) -> &str {
    let mut end = url.len();
    while let Some(last) = url[..end].chars().next_back() {
        let prose = match last {
            '.' | ',' | ';' | ':' | '!' | '?' | '\'' | '"' | ']' | '}' => true,
            ')' => url[..end].matches(')').count() > url[..end].matches('(').count(),
            _ => false,
        };
        if !prose {
            break;
        }
        end -= last.len_utf8();
    }
    &url[..end]
}

pub fn alerted(said: &str) -> Option<&str> {
    let rest = said.strip_prefix("[!")?;
    let (kind, after) = rest.split_once(']')?;
    let known = ["note", "tip", "important", "warning", "caution"]
        .iter()
        .any(|one| kind.eq_ignore_ascii_case(one));
    let alone = after.is_empty() || after.starts_with(char::is_whitespace);
    (known && alone).then(|| after.trim_start())
}

#[cfg(test)]
#[path = "refs_test.rs"]
mod tests;
