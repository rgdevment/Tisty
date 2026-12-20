use std::ops::Range;

// Past these the block is kept as written but nothing in it is read.
pub const BLOCK_AT_MOST: usize = 4 * 1024;
pub const KEYS_AT_MOST: usize = 32;
pub const VALUE_AT_MOST: usize = 500;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Field {
    pub key: String,
    pub values: Vec<String>,
}

// The rule GitHub and Obsidian follow: `---` first, words right under it, `---` or `...` to close.
pub fn span(text: &str) -> Option<Range<usize>> {
    let skip = text.len() - text.trim_start_matches('\u{feff}').len();
    let mut at = skip;
    let mut lines = text[skip..].split_inclusive('\n');
    let first = lines.next()?;
    if first.trim_end() != "---" {
        return None;
    }
    at += first.len();
    let mut said = false;
    for line in lines {
        let flat = line.trim_end();
        if !said && flat.trim().is_empty() {
            return None;
        }
        at += line.len();
        if said && (flat == "---" || flat == "...") {
            return Some(skip..at);
        }
        said = true;
    }
    None
}

pub fn opens(text: &str) -> bool {
    let mut lines = text.trim_start_matches('\u{feff}').lines();
    lines.next().map(str::trim_end) == Some("---")
        && lines.next().is_some_and(|one| !one.trim().is_empty())
}

pub fn fields(text: &str) -> Vec<Field> {
    let Some(at) = span(text).filter(|at| at.len() <= BLOCK_AT_MOST) else {
        return Vec::new();
    };
    let inner: Vec<&str> = text[at].lines().collect();
    let mut out: Vec<Field> = Vec::new();
    let mut listing = false;
    for line in &inner[1..inner.len().saturating_sub(1)] {
        let flat = line.trim();
        if flat.is_empty() || flat.starts_with('#') {
            continue;
        }
        let nested = line.starts_with([' ', '\t']);
        if let Some(last) = out.last_mut() {
            match flat.strip_prefix("- ") {
                Some(item) if listing => {
                    last.values.push(unquoted(item));
                    continue;
                }
                _ if nested => {
                    last.values.push(flat.to_string());
                    continue;
                }
                _ => {}
            }
        }
        let Some((key, value)) = flat.split_once(':') else {
            continue;
        };
        let values = listed(value.trim());
        listing = values.is_empty();
        out.push(Field {
            key: key.trim().to_string(),
            values,
        });
    }
    let past = out.len() > KEYS_AT_MOST
        || out
            .iter()
            .flat_map(|one| &one.values)
            .any(|one| one.chars().count() > VALUE_AT_MOST);
    match past {
        true => Vec::new(),
        false => out,
    }
}

pub fn title(text: &str) -> Option<String> {
    fields(text)
        .into_iter()
        .find(|one| one.key.eq_ignore_ascii_case("title"))
        .and_then(|one| one.values.into_iter().next())
        .filter(|one| one.chars().any(char::is_alphanumeric))
}

pub fn tagging(key: &str) -> bool {
    key.eq_ignore_ascii_case("tags") || key.eq_ignore_ascii_case("tag")
}

pub fn tags(text: &str) -> Vec<String> {
    fields(text)
        .into_iter()
        .filter(|one| tagging(&one.key))
        .flat_map(|one| words(&one.values))
        .collect()
}

/// The papers a document may ask for, as the window lays them.
pub const PAPERS: [&str; 4] = ["a4", "letter", "folio", "tabloid"];

/// The designs a document may ask for, besides Tisty, which is never written.
pub const DESIGNS: [&str; 4] = ["bosque", "coral", "fiordo", "violeta"];

/// How a document asks to be laid: its paper, whether in sheets and whether lying across, as the window reads it.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Laid {
    pub paper: Option<&'static str>,
    pub sheets: bool,
    pub landscape: bool,
    /// One of the designs by its name, or one of its own, as `own/sheet/heading/ink/font`.
    pub design: Option<String>,
}

fn said_in(all: &[Field], key: &str) -> Option<String> {
    all.iter()
        .find(|one| one.key.eq_ignore_ascii_case(key))
        .and_then(|one| one.values.first())
        .map(|one| one.to_lowercase())
}

/// The key an agent document's card stands under, read by the engine that writes the agent's file.
pub const AGENT: &str = "agent";

pub const AGENT_KINDS: [&str; 4] = ["rule", "skill", "memory", "hook"];
pub const AGENT_FLAGS: [&str; 4] = ["crlf", "as-is", "bom", "open-end"];
/// Opens the flag naming the one computer a card is for: `on-dev_ab12cd34`.
pub const AGENT_ON: &str = "on-";
const AGENT_COMPUTER_AT_MOST: usize = 48;
const AGENT_LEVEL_AT_MOST: usize = 40;
const AGENT_NAME_AT_MOST: usize = 400;

pub fn agent_level(level: &str) -> bool {
    !level.is_empty()
        && level.len() <= AGENT_LEVEL_AT_MOST
        && level
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

pub fn agent_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= AGENT_NAME_AT_MOST
        && !name.chars().any(|one| {
            one.is_control() || matches!(one, '\\' | ':' | ',' | '[' | ']' | '"' | '\'' | '#')
        })
        && name
            .split('/')
            .all(|step| !step.is_empty() && step != "." && step != "..")
        && name.trim() == name
}

pub fn agent_computer(flag: &str) -> Option<&str> {
    flag.strip_prefix(AGENT_ON).filter(|one| {
        !one.is_empty()
            && one.len() <= AGENT_COMPUTER_AT_MOST
            && one
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
    })
}

/// The level, kind and name an agent card's address holds, when the engine could write each.
pub fn agent_address(address: &str) -> Option<(&str, &str, &str)> {
    let mut parts = address.splitn(3, '/');
    let (level, kind, name) = (parts.next()?, parts.next()?, parts.next()?);
    (agent_level(level) && AGENT_KINDS.contains(&kind) && agent_name(name))
        .then_some((level, kind, name))
}

/// A card names a level, a kind and a file, so a stray `agent:` is any other property.
pub fn carded(text: &str) -> bool {
    fields(text)
        .iter()
        .find(|one| one.key.eq_ignore_ascii_case(AGENT))
        .and_then(|one| one.values.split_first())
        .is_some_and(|(address, flags)| {
            agent_address(address).is_some()
                && flags.iter().all(|flag| {
                    AGENT_FLAGS.contains(&flag.as_str()) || agent_computer(flag).is_some()
                })
                && flags
                    .iter()
                    .filter(|flag| agent_computer(flag).is_some())
                    .count()
                    <= 1
        })
}

pub fn noted(text: &str) -> bool {
    said_in(&fields(text), "view").as_deref() == Some("notes")
}

pub fn brainstorm(text: &str) -> bool {
    said_in(&fields(text), "brainstorm").as_deref() == Some("on")
}

pub fn diary(text: &str) -> bool {
    said_in(&fields(text), "diary").as_deref() == Some("on")
}

/// The line that marks a document as one of a plugin's types: `kind: <plugin>/<name>`.
pub const KIND: &str = "kind";

const KIND_PART_AT_MOST: usize = 40;

fn a_plugins(kind: &str) -> bool {
    let part = |one: &str| {
        (1..=KIND_PART_AT_MOST).contains(&one.len())
            && one
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
    };
    kind.split_once('/')
        .is_some_and(|(plugin, name)| part(plugin) && part(name))
}

/// Every type of a plugin a body says it is, each once and in one order, whoever declares them.
pub fn kinds(text: &str) -> Vec<String> {
    let mut said: Vec<String> = fields(text)
        .into_iter()
        .filter(|one| one.key.eq_ignore_ascii_case(KIND))
        .flat_map(|one| one.values)
        .map(|one| one.to_ascii_lowercase())
        .filter(|one| a_plugins(one))
        .collect();
    said.sort();
    said.dedup();
    said
}

/// Whoever draws it reads each name alone, so here they only have to be words.
fn design(asked: String) -> Option<String> {
    if DESIGNS.contains(&asked.as_str()) {
        return Some(asked);
    }
    let mut parts = asked.split('/');
    let own = parts.next() == Some("own")
        && parts.clone().count() <= 4
        && parts.all(|one| one.bytes().all(|b| b.is_ascii_lowercase() || b == b'_'));
    own.then_some(asked)
}

pub fn laid(text: &str) -> Laid {
    let all = fields(text);
    let said = |key: &str| said_in(&all, key);
    let sheets = said("sheets").as_deref() == Some("on");
    Laid {
        paper: said("paper").and_then(|asked| PAPERS.into_iter().find(|one| *one == asked)),
        sheets,
        landscape: sheets && said("orientation").as_deref() == Some("landscape"),
        design: said("design").and_then(design),
    }
}

/// The language the body says it is in, as a tag in its usual case: `es`, `pt-BR`, `zh-Hant`.
pub fn lang(text: &str) -> Option<String> {
    fields(text)
        .into_iter()
        .find(|one| one.key.eq_ignore_ascii_case("lang"))
        .and_then(|one| one.values.into_iter().next())
        .and_then(|one| tagged(&one))
}

// Only language, script and region: what a person picks a language by, and nothing a typo slips through.
pub fn tagged(said: &str) -> Option<String> {
    let mut parts = said.trim().split(['-', '_']);
    let language = parts.next().filter(|one| {
        (2..=3).contains(&one.len()) && one.chars().all(|c| c.is_ascii_alphabetic())
    })?;
    let mut out = language.to_ascii_lowercase();
    let mut script = false;
    let mut region = false;
    for part in parts {
        let letters = part.chars().all(|c| c.is_ascii_alphabetic());
        let digits = part.chars().all(|c| c.is_ascii_digit());
        if part.len() == 4 && letters && !script && !region {
            let (first, rest) = part.split_at(1);
            out.push_str(&format!(
                "-{}{}",
                first.to_ascii_uppercase(),
                rest.to_ascii_lowercase()
            ));
            script = true;
        } else if ((part.len() == 2 && letters) || (part.len() == 3 && digits)) && !region {
            out.push_str(&format!("-{}", part.to_ascii_uppercase()));
            region = true;
        } else {
            return None;
        }
    }
    Some(out)
}

// One value may hold several tags, `a, b` or `#a #b`.
pub fn words(values: &[String]) -> Vec<String> {
    values
        .iter()
        .flat_map(|one| one.split([',', ' ']))
        .map(|word| word.trim_start_matches('#').to_string())
        .filter(|one| !one.is_empty())
        .collect()
}

// Single quotes keep a backslash and a double quote literal, where double quotes read escapes.
pub fn quoted(said: &str) -> String {
    match said.contains(['"', '\\']) {
        true => format!("'{}'", said.replace('\'', "''")),
        false => format!("\"{said}\""),
    }
}

// The `title:` line rewritten whole, so a list or a quote around the old value never lingers.
pub fn titled_as(front: &str, name: &str) -> Option<String> {
    title(front)?;
    let name = quoted(name);
    let mut out = String::with_capacity(front.len() + name.len());
    let mut done = false;
    for line in front.split_inclusive('\n') {
        let keyed = !done
            && !line.starts_with([' ', '\t'])
            && line
                .split_once(':')
                .is_some_and(|(key, _)| key.trim().eq_ignore_ascii_case("title"));
        if !keyed {
            out.push_str(line);
            continue;
        }
        let ending = &line[line.trim_end().len()..];
        out.push_str(&format!("title: {name}{ending}"));
        done = true;
    }
    done.then_some(out)
}

/// The text with one property set where it stands, or added last, in a block made when there is none.
pub fn with_field(text: &str, key: &str, value: &str) -> String {
    let said = format!("{key}: {value}\n");
    let Some(at) = span(text) else {
        let skip = text.len() - text.trim_start_matches('\u{feff}').len();
        return format!("{}---\n{said}---\n{}", &text[..skip], &text[skip..]);
    };
    let lines: Vec<&str> = text[at.clone()].split_inclusive('\n').collect();
    let closing = lines.len() - 1;
    let mut block = String::with_capacity(at.len() + said.len());
    let mut done = false;
    for (n, line) in lines.iter().enumerate() {
        let keyed = n > 0
            && n < closing
            && !line.starts_with([' ', '\t'])
            && line
                .split_once(':')
                .is_some_and(|(named, _)| named.trim().eq_ignore_ascii_case(key));
        if keyed && !done {
            block.push_str(&said);
            done = true;
            continue;
        }
        if n == closing && !done {
            block.push_str(&said);
        }
        block.push_str(line);
    }
    format!("{}{block}{}", &text[..at.start], &text[at.end..])
}

/// The text with one property taken out, and the block with it when nothing else is left in it.
pub fn without_field(text: &str, key: &str) -> String {
    let Some(at) = span(text) else {
        return text.to_string();
    };
    let lines: Vec<&str> = text[at.clone()].split_inclusive('\n').collect();
    let closing = lines.len() - 1;
    // A key's indented lines below it are its values, so they go with it.
    let mut dropping = false;
    let kept: Vec<&str> = lines[1..closing]
        .iter()
        .copied()
        .filter(|line| {
            if line.starts_with([' ', '\t']) && !line.trim().is_empty() {
                return !dropping;
            }
            dropping = line
                .split_once(':')
                .is_some_and(|(named, _)| named.trim().eq_ignore_ascii_case(key));
            !dropping
        })
        .collect();
    let rest = &text[at.end..];
    if kept.iter().all(|line| line.trim().is_empty()) {
        return format!(
            "{}{}",
            &text[..at.start],
            rest.strip_prefix('\n').unwrap_or(rest)
        );
    }
    format!(
        "{}{}{}{}{rest}",
        &text[..at.start],
        lines[0],
        kept.concat(),
        lines[closing]
    )
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mended {
    pub text: String,
    pub quoted: Vec<String>,
    pub unread: Vec<String>,
}

/// The block with each one-line value an assistant's YAML reader would refuse or cut put in single quotes; a value YAML reads as written is never touched.
pub fn yaml_mended(block: &str) -> Mended {
    let lines: Vec<&str> = block.split_inclusive('\n').collect();
    let mut out = Mended {
        text: String::with_capacity(block.len() + 16),
        quoted: Vec::new(),
        unread: Vec::new(),
    };
    let closing = lines.len().saturating_sub(1);
    for (n, line) in lines.iter().enumerate() {
        let body = line.trim_end_matches(['\n', '\r']);
        let ending = &line[body.len()..];
        let inside = n > 0 && n < closing;
        let skipped = body.trim().is_empty()
            || body.starts_with([' ', '\t', '#'])
            || body == "-"
            || body.starts_with("- ");
        if !inside || skipped {
            out.text.push_str(line);
            continue;
        }
        let Some((key, value, spaced)) = yaml_keyed(body) else {
            out.unread.push(body.to_string());
            out.text.push_str(line);
            continue;
        };
        let value = value.trim();
        let goes_on = n + 1 < closing
            && lines[n + 1].starts_with([' ', '\t'])
            && !lines[n + 1].trim().is_empty();
        let prose = key.trim().eq_ignore_ascii_case("description");
        if value.is_empty() || goes_on || (spaced && !yaml_breaks(value, prose)) {
            out.text.push_str(line);
            continue;
        }
        let key = key.trim_end();
        out.text
            .push_str(&format!("{key}: '{}'{ending}", value.replace('\'', "''")));
        out.quoted.push(key.to_string());
    }
    out
}

fn yaml_keyed(line: &str) -> Option<(&str, &str, bool)> {
    let spaced = line
        .match_indices(':')
        .map(|(at, _)| at)
        .find(|at| line[at + 1..].is_empty() || line[at + 1..].starts_with([' ', '\t']));
    let at = spaced.or_else(|| line.find(':'))?;
    let key = &line[..at];
    let worded = !line[at + 1..].starts_with('/')
        && key
            .chars()
            .all(|one| one.is_alphanumeric() || matches!(one, '_' | '-' | '.'));
    (!key.trim().is_empty() && (spaced.is_some() || worded))
        .then(|| (key, &line[at + 1..], spaced.is_some()))
}

fn yaml_breaks(value: &str, prose: bool) -> bool {
    let mut chars = value.chars();
    let first = chars.next();
    let spaced = chars.next().is_none_or(|next| next == ' ' || next == '\t');
    match first {
        Some(quote @ ('"' | '\'')) => !yaml_quoted_whole(value, quote),
        // Flow lists, block marks, anchors, aliases and tags are YAML meant as such, never a slip.
        Some('[' | '{' | '|' | '>' | '&' | '*' | '!') => false,
        Some('#') => prose,
        Some('`' | '@' | '%' | ',') => true,
        Some('-' | '?' | ':') if spaced => true,
        _ => {
            value.contains(": ")
                || value.contains(":\t")
                || value.ends_with(':')
                || (prose && (value.contains(" #") || value.contains("\t#")))
        }
    }
}

fn yaml_quoted_whole(value: &str, quote: char) -> bool {
    let mut chars = value.char_indices().skip(1).peekable();
    while let Some((at, one)) = chars.next() {
        if quote == '"' && one == '\\' {
            chars.next();
            continue;
        }
        if one != quote {
            continue;
        }
        if quote == '\'' && chars.peek().is_some_and(|(_, next)| *next == '\'') {
            chars.next();
            continue;
        }
        let after = &value[at + 1..];
        let rest = after.trim_start();
        return rest.is_empty() || (rest.starts_with('#') && after.starts_with([' ', '\t']));
    }
    false
}

fn listed(value: &str) -> Vec<String> {
    if value.is_empty() {
        return Vec::new();
    }
    match value
        .strip_prefix('[')
        .and_then(|rest| rest.strip_suffix(']'))
    {
        Some(inner) => inner
            .split(',')
            .map(unquoted)
            .filter(|one| !one.is_empty())
            .collect(),
        None => vec![unquoted(value)],
    }
}

fn unquoted(said: &str) -> String {
    let flat = said.trim();
    for quote in ['"', '\''] {
        if let Some(inner) = flat
            .strip_prefix(quote)
            .and_then(|rest| rest.strip_suffix(quote))
        {
            return match quote {
                '\'' => inner.replace("''", "'"),
                _ => inner.to_string(),
            };
        }
    }
    flat.to_string()
}
