//! The one plain text a bug is reported with: a summary, what went wrong grouped by its shape,
//! the routine only counted, and the last lines that are not routine. Read from the log alone,
//! and hidden before it is shaped, so nothing the person wrote and no real path reaches it.

use std::collections::BTreeMap;

use jiff::{Timestamp, ZonedDateTime as Zoned};

pub const FORMAT: &str = "Tisty report, format 1";

/// GitHub takes an issue body of 65 536 code points; the form's other fields need room too.
pub const MOST_BYTES: usize = 56_000;

const TAIL: usize = 150;
const GROUPS: usize = 80;
const ROUTINES: usize = 20;
const CLIENTS: usize = 8;
const SAMPLE: usize = 300;
const LINE: usize = 400;
/// A panic carries its frames, each one needed to read it: it is cut only far past them.
const PANIC_LINE: usize = 1_000;
const DAY_SECS: i64 = 24 * 60 * 60;
const CROCKFORD: &str = "0123456789abcdefghjkmnpqrstvwxyz";

/// What the log says, as the report reads it. A message renamed elsewhere leaves its count at zero.
pub mod said {
    pub const WINDOW_OPENED: &str = "the window opened";
    pub const WITHOUT_GOODBYE: &str = "the window before this one ended without saying goodbye";
    pub const PANICKED: &str = crate::witness::PANICKED;
    pub const CARRY: &str = "a carry finished";
    pub const CARRY_LEFT: &str = "a carry finished, and left work behind";
    pub const HANDED_ON: &str = "a history this machine was holding for another was handed on";
    pub const DOOR_OPENED: &str = "the assistant's door opened";
    pub const DOOR_CLOSED: &str = "the assistant's door closed";
    pub const INTRODUCED: &str = "a client introduced itself";
    pub const TURNED_AWAY: &str = "the door turned a tool away";
    pub const HOOK_NOT_RUN: &str = "a hook of the person's did not run as written";
    /// What a library said before witness listened by a list, kept from any crate.
    pub const TOOLKIT_REFUSED: &str = "the toolkit refused";
    pub const TOOLKIT_COMPLAINED: &str = "the toolkit complained";
}

/// Said so often it would bury everything else; counted, never listed.
const ROUTINE: [&str; 6] = [
    said::CARRY,
    said::HANDED_ON,
    said::INTRODUCED,
    said::DOOR_OPENED,
    said::DOOR_CLOSED,
    said::TURNED_AWAY,
];

/// What the window knows of itself, one line each, already free of names and paths.
#[derive(Debug, Clone, Default)]
pub struct Head {
    pub app: String,
    pub system: String,
    pub runtime: String,
    /// How long this window has been open, when the record of runs knows.
    pub up: Option<String>,
    pub last_update: String,
    pub data: String,
    /// How this machine syncs, by kind alone: never a folder, an account or an address.
    pub sync: String,
    pub settings: String,
}

/// What stands for a place or a person in the report.
#[derive(Debug, Clone, Default)]
pub struct Hidden {
    roots: Vec<(String, &'static str)>,
    user: Option<String>,
    machines: Vec<String>,
}

impl Hidden {
    /// A folder, written as `with` wherever it turns up, in any of the ways a log writes it.
    pub fn root(mut self, at: &str, with: &'static str) -> Self {
        let at = at.trim_end_matches(['\\', '/']);
        let at = at.strip_prefix(r"\\?\").unwrap_or(at);
        if at.chars().count() < 3 {
            return self;
        }
        self.roots.push((at.to_string(), with));
        self
    }

    pub fn user(mut self, name: Option<String>) -> Self {
        self.user = name.filter(|one| one.chars().count() >= 3);
        self
    }

    /// A machine's id, written as `<machine>` with or without its `dev_`.
    pub fn machine(mut self, id: &str) -> Self {
        let bare = id.strip_prefix("dev_").unwrap_or(id);
        if bare.len() >= 6 && !self.machines.iter().any(|one| one == bare) {
            self.machines.push(bare.to_string());
        }
        self
    }

    fn spellings(&self) -> Vec<(String, &'static str)> {
        let mut all: Vec<(String, &'static str)> = Vec::new();
        for (at, with) in &self.roots {
            let mut forms = vec![at.clone(), at.replace('\\', "/"), at.replace('\\', r"\\")];
            if let Some(user) = &self.user {
                let more: Vec<String> = forms
                    .iter()
                    .map(|one| swap(one, user, "···", false))
                    .collect();
                forms.extend(more);
            }
            for one in forms {
                if !all.iter().any(|(was, _)| *was == one) {
                    all.push((one, with));
                }
            }
        }
        // The longest first, so a folder inside the home is named before the home swallows it.
        all.sort_by_key(|(one, _)| std::cmp::Reverse(one.len()));
        all
    }

    /// Any text of the report, with every place and person it knows of hidden.
    pub fn text(&self, text: &str) -> String {
        let mut out = text
            .replace(r"\\?\UNC\", r"\\")
            .replace(r"\\\\?\\UNC\\", r"\\\\")
            .replace(r"\\?\", "")
            .replace(r"\\\\?\\", "");
        for (one, with) in self.spellings() {
            out = swap_ended(&out, &one, with);
        }
        if let Some(user) = &self.user {
            // Only where it names a folder: as a word it could be any word of the report.
            for sep in ["\\", "/"] {
                out = swap_ended(&out, &format!("{sep}{user}"), &format!("{sep}<user>"));
            }
        }
        out = out.replace("···", "<user>");
        out = machines_hidden(&out, &self.machines);
        out = mail_hidden(&out);
        out = clouds_hidden(&out);
        out = homes_hidden(&out);
        paths_hidden(&out)
    }
}

/// One line of the log, as `witness` writes it.
#[derive(Debug, Clone)]
struct Line {
    when: Timestamp,
    stamp: String,
    mark: char,
    gravity: &'static str,
    channel: String,
    said: String,
    facts: Vec<(String, String)>,
}

const GRAVITIES: [&str; 5] = ["TRACE", "NOTE", "WARN", "ERROR", "FATAL"];

fn parsed(raw: &str) -> Option<Line> {
    let (time, rest) = raw.split_once("  ")?;
    let when: Timestamp = time.trim().parse().ok()?;
    let mut words = rest.split(' ').filter(|one| !one.is_empty());
    let mut next = words.next()?;
    let mut mark = '?';
    if next.chars().count() == 1 {
        mark = next.chars().next()?;
        next = words.next()?;
    }
    if next.chars().all(|one| one.is_ascii_digit()) {
        next = words.next()?;
    }
    let gravity = *GRAVITIES.iter().find(|one| **one == next)?;
    let channel = words.next()?.to_string();
    // What follows the channel is the message, then each fact after two spaces.
    let after = rest
        .find(&format!(" {channel} "))
        .map(|at| at + channel.len() + 2)?;
    let (said, facts, _) = said_and_facts(rest[after..].trim_start());
    Some(Line {
        when,
        stamp: time.get(..19).unwrap_or(time).to_string(),
        mark,
        gravity,
        channel,
        said,
        facts,
    })
}

/// The message, then each fact after two spaces. A quoted value is read to its closing quote, so
/// two spaces inside what a reason said do not start a fact of their own. The last part says
/// whether all of it was read.
fn said_and_facts(text: &str) -> (String, Vec<(String, String)>, bool) {
    let (said, mut rest) = text.split_once("  ").unwrap_or((text, ""));
    let mut facts = Vec::new();
    loop {
        rest = rest.trim_start_matches(' ');
        if rest.is_empty() {
            break;
        }
        let Some((name, after)) = rest.split_once('=') else {
            return (said.trim().to_string(), facts, false);
        };
        let ends = match after.starts_with('"') {
            true => quote_end(after),
            false => after.find("  ").unwrap_or(after.len()),
        };
        facts.push((name.trim().to_string(), after[..ends].to_string()));
        rest = &after[ends..];
    }
    (said.trim().to_string(), facts, true)
}

/// Where a value written as Rust quotes it ends, its closing quote included.
fn quote_end(text: &str) -> usize {
    let mut escaped = false;
    for (at, one) in text.char_indices().skip(1) {
        match (escaped, one) {
            (true, _) => escaped = false,
            (false, '\\') => escaped = true,
            (false, '"') => return at + 1,
            _ => {}
        }
    }
    text.find("  ").unwrap_or(text.len())
}

impl Line {
    fn fact(&self, name: &str) -> Option<&str> {
        self.facts
            .iter()
            .find(|(one, _)| one == name)
            .map(|(_, value)| unquoted(value))
    }

    fn facts_said(&self) -> String {
        self.facts
            .iter()
            .map(|(name, value)| format!("{name}={value}"))
            .collect::<Vec<_>>()
            .join("  ")
    }

    fn routine(&self) -> bool {
        matches!(self.gravity, "NOTE" | "TRACE") && ROUTINE.contains(&self.said.as_str())
    }

    fn rank(&self) -> u8 {
        match self.gravity {
            "FATAL" => 0,
            "ERROR" => 1,
            _ => 2,
        }
    }

    fn grave(&self) -> bool {
        matches!(self.gravity, "WARN" | "ERROR" | "FATAL")
    }

    fn shape(&self) -> String {
        format!(
            "{} {} {} {}",
            self.gravity,
            self.channel,
            self.said,
            numberless(&self.facts_said())
        )
    }

    fn told(&self) -> String {
        let stamp = self.stamp.get(5..).unwrap_or(&self.stamp);
        let facts = self.facts_said();
        let line = format!(
            "{stamp} {} {:<5} {:<8} {}{}{}",
            self.mark,
            self.gravity,
            self.channel,
            self.said,
            if facts.is_empty() { "" } else { "  " },
            facts
        );
        cut(line.trim_end(), self.most(LINE))
    }

    fn panicked(&self) -> bool {
        self.gravity == "FATAL" && self.said == said::PANICKED
    }

    /// How far a line is shown before it is cut: a panic, past its frames.
    fn most(&self, usual: usize) -> usize {
        match self.panicked() {
            true => PANIC_LINE,
            false => usual,
        }
    }
}

fn unquoted(value: &str) -> &str {
    value
        .strip_prefix('"')
        .and_then(|one| one.strip_suffix('"'))
        .unwrap_or(value)
}

/// A line's facts, each kept only as far as it cannot carry the person's own words.
fn facts_kept(line: &mut Line, hidden: &Hidden) {
    withheld(&line.said, &mut line.facts, true);
    for (_, value) in line.facts.iter_mut() {
        *value = hidden.text(value);
    }
    line.said = hidden.text(&line.said);
}

/// The rules for the report. On disk only what no version writes any more is taken out
/// (`everything` false): the names of tools and clients still help whoever reads the log here.
fn withheld(said: &str, facts: &mut [(String, String)], everything: bool) -> bool {
    let toolkit = said == said::TOOLKIT_REFUSED || said == said::TOOLKIT_COMPLAINED;
    let heard = facts
        .iter()
        .find(|(name, _)| name == "from")
        .is_some_and(|(_, from)| crate::witness::heard_from(unquoted(from)));
    // A hook named by its name, not its print, was written by 1.55, whose error repeats that name.
    let hook_named = said == said::HOOK_NOT_RUN && facts.iter().any(|(name, _)| name == "hook");
    let door = said.starts_with("the door ");
    let mut changed = false;
    for (name, value) in facts.iter_mut() {
        let kept = match name.as_str() {
            "said" if !engine_said(unquoted(value)) => "<withheld>",
            "why" if toolkit && !heard => "<withheld>",
            "method" if door && method_named(unquoted(value)) != unquoted(value) => "other",
            "error" if hook_named => "<withheld>",
            // Hooks are named by a print since; the name an older version wrote is the person's.
            "hook" => "<hook>",
            "tool" if everything && !tool_named(unquoted(value)) => "<tool>",
            "as" if everything && !client_named(unquoted(value)) => "<client>",
            "distro" if everything => "<distro>",
            _ => continue,
        };
        if unquoted(value) != kept {
            *value = kept.to_string();
            changed = true;
        }
    }
    changed
}

/// A line of the log as it would be written today: what older versions kept and the report
/// would withhold is taken out of the file too, so it cannot leave by any other way.
pub fn scrubbed(raw: &str) -> Option<String> {
    let (time, rest) = raw.split_once("  ")?;
    time.trim().parse::<Timestamp>().ok()?;
    let mut words = rest.split(' ').filter(|one| !one.is_empty());
    let mut next = words.next()?;
    if next.chars().count() == 1 {
        next = words.next()?;
    }
    if next.chars().all(|one| one.is_ascii_digit()) {
        next = words.next()?;
    }
    GRAVITIES.iter().find(|one| **one == next)?;
    let channel = words.next()?;
    let after = rest
        .find(&format!(" {channel} "))
        .map(|at| at + channel.len() + 2)?;
    let body = rest[after..].trim_start();
    let (said, mut facts, whole) = said_and_facts(body);
    if !whole || !withheld(&said, &mut facts, false) {
        return None;
    }
    let head = &raw[..raw.len() - body.len()];
    let mut line = format!("{head}{said}");
    for (name, value) in facts {
        line.push_str(&format!("  {name}={value}"));
    }
    Some(line)
}

/// Every log kept on this machine, rewritten only where a line changes. Lines other processes add
/// while it runs are kept: a file that grew is read again, and one that would not move is left.
pub fn scrub_logs(paths: &crate::paths::Paths) {
    let live = crate::witness::file(paths);
    let gate = std::fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(live.with_extension("log.lock"));
    let Ok(gate) = gate else {
        return;
    };
    if gate.try_lock().is_err() {
        return;
    }
    for at in crate::witness::kept_files(paths) {
        scrub_file(&at);
    }
    let _ = gate.unlock();
}

fn scrub_file(at: &std::path::Path) {
    let Ok(bytes) = std::fs::read(at) else {
        return;
    };
    // A file that is not whole text is left as it is, rather than have every line rewritten.
    let Ok(text) = std::str::from_utf8(&bytes) else {
        return;
    };
    let mut changed = false;
    let mut out = String::with_capacity(text.len());
    for raw in text.split_inclusive('\n') {
        let bare = raw.trim_end_matches(['\n', '\r']);
        match scrubbed(bare) {
            Some(clean) => {
                changed = true;
                out.push_str(&clean);
                out.push_str(&raw[bare.len()..]);
            }
            None => out.push_str(raw),
        }
    }
    if !changed {
        return;
    }
    // What was added since the read goes on after the cleaned lines; those lines are new, so clean.
    let Ok(now) = std::fs::read(at) else {
        return;
    };
    if !now.starts_with(&bytes) {
        return;
    }
    let Ok(added) = std::str::from_utf8(&now[bytes.len()..]) else {
        return;
    };
    out.push_str(added);
    let beside = crate::witness::scrubbing(at);
    if std::fs::write(&beside, out.as_bytes()).is_err() {
        let _ = std::fs::remove_file(&beside);
        return;
    }
    let _ = crate::paths::ours_alone(&beside);
    // A line added while the copy was written would be lost: the file is left for the next start.
    let grew = std::fs::metadata(at).map_or(true, |meta| meta.len() != now.len() as u64);
    if grew || std::fs::rename(&beside, at).is_err() {
        let _ = std::fs::remove_file(&beside);
    }
}

const METHODS: [&str; 12] = [
    "completion/complete",
    "logging/setLevel",
    "resources/subscribe",
    "resources/unsubscribe",
    "sampling/createMessage",
    "tasks/get",
    "tasks/list",
    "tasks/cancel",
    "tasks/result",
    "prompts/get",
    "resources/list",
    "resources/read",
];

/// A method is named in the log only when it is one the protocol defines.
pub fn method_named(method: &str) -> &'static str {
    METHODS
        .iter()
        .find(|known| **known == method)
        .copied()
        .unwrap_or("other")
}

/// The tools a door offers are all named this way; anything else came from a client's own words.
fn tool_named(name: &str) -> bool {
    name.len() <= 40
        && name.split('_').count() >= 2
        && name
            .split('_')
            .all(|part| !part.is_empty() && part.bytes().all(|one| one.is_ascii_lowercase()))
}

fn client_named(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 40
        && name
            .bytes()
            .all(|one| one.is_ascii_alphanumeric() || b"._-".contains(&one))
}

/// What a window error says is kept only when it is one the engine words itself, naming code and
/// never data: a parse error repeats what it was given, and an error of ours may carry a title.
pub fn engine_said(said: &str) -> bool {
    let named = |name: &str| {
        !name.is_empty()
            && name.len() <= 60
            && name
                .chars()
                .all(|one| one.is_ascii_alphanumeric() || "_$.".contains(one))
    };
    let quoted_name = |text: &str| {
        text.strip_prefix('\'')
            .and_then(|one| one.strip_suffix('\''))
            .is_some_and(named)
    };
    let address =
        |text: &str| !text.is_empty() && text.len() <= 200 && !text.contains(char::is_whitespace);
    if said.is_empty() || said == "Maximum call stack size exceeded" {
        return true;
    }
    for ending in [
        " is not defined",
        " is not a function",
        " is not iterable",
        " is not a constructor",
    ] {
        if let Some(name) = said.strip_suffix(ending) {
            return named(name);
        }
    }
    for (begins, ends) in [
        ("Cannot read properties of null (reading ", ")"),
        ("Cannot read properties of undefined (reading ", ")"),
        ("Cannot set properties of null (setting ", ")"),
        ("Cannot set properties of undefined (setting ", ")"),
        ("Cannot access ", " before initialization"),
    ] {
        if let Some(name) = said
            .strip_prefix(begins)
            .and_then(|one| one.strip_suffix(ends))
        {
            return quoted_name(name);
        }
    }
    if let Some(at) = said.strip_prefix("Failed to fetch dynamically imported module: ") {
        return address(at);
    }
    if let Some(rest) = said.strip_prefix("The requested module ")
        && let Some((module, name)) = rest.split_once(" does not provide an export named ")
    {
        return module
            .strip_prefix('\'')
            .and_then(|one| one.strip_suffix('\''))
            .is_some_and(address)
            && quoted_name(name);
    }
    if let Some(rest) = said.strip_prefix("Minified React error #") {
        return rest
            .split_once(';')
            .is_some_and(|(number, _)| number.bytes().all(|one| one.is_ascii_digit()))
            && rest.len() <= 200
            && rest.contains("https://react.dev/");
    }
    false
}

struct Group {
    sample: Line,
    count: usize,
    lately: usize,
}

struct Tally {
    window_starts: usize,
    without_goodbye: usize,
    panics: usize,
    errors: usize,
    warnings: usize,
    library_errors: usize,
    library_warnings: usize,
    last_panic: Option<Line>,
    last_carry: Option<String>,
    carries: usize,
    left_behind: usize,
    doors: usize,
    turned_away: usize,
    clients: BTreeMap<String, usize>,
}

/// The report, from the logs read oldest first. The same text is shown, copied and saved.
pub fn composed(head: &Head, logs: &str, now: &Zoned, hidden: &Hidden) -> String {
    let mut hidden = hidden.clone();
    for id in machine_ids(logs) {
        hidden = hidden.machine(&id);
    }
    let since = now.timestamp().as_second() - DAY_SECS;
    let mut unread = 0;
    let mut lines: Vec<Line> = Vec::new();
    for raw in logs.lines() {
        if raw.trim().is_empty() {
            continue;
        }
        match parsed(raw) {
            Some(mut line) => {
                facts_kept(&mut line, &hidden);
                lines.push(line);
            }
            None => unread += 1,
        }
    }
    let lately = |line: &Line| line.when.as_second() >= since;

    let mut tally = Tally {
        window_starts: 0,
        without_goodbye: 0,
        panics: 0,
        errors: 0,
        warnings: 0,
        library_errors: 0,
        library_warnings: 0,
        last_panic: None,
        last_carry: None,
        carries: 0,
        left_behind: 0,
        doors: 0,
        turned_away: 0,
        clients: BTreeMap::new(),
    };
    let mut groups: Vec<Group> = Vec::new();
    let mut shapes: std::collections::HashMap<String, usize> = Default::default();
    let mut routine: BTreeMap<(String, String), usize> = BTreeMap::new();
    for line in &lines {
        let recent = lately(line);
        let panic = line.panicked();
        if panic {
            tally.last_panic = Some(line.clone());
        }
        if line.said == said::CARRY || line.said == said::CARRY_LEFT {
            tally.last_carry = Some(line.stamp.get(..16).unwrap_or(&line.stamp).to_string());
        }
        if line.grave() {
            let at = *shapes.entry(line.shape()).or_insert_with(|| {
                groups.push(Group {
                    sample: line.clone(),
                    count: 0,
                    lately: 0,
                });
                groups.len() - 1
            });
            let group = &mut groups[at];
            group.count += 1;
            group.lately += usize::from(recent);
            group.sample = line.clone();
        }
        if !recent {
            continue;
        }
        match line.gravity {
            "ERROR" => tally.errors += 1,
            "WARN" => tally.warnings += 1,
            _ => {}
        }
        tally.panics += usize::from(panic);
        let said = line.said.as_str();
        if said.starts_with(crate::witness::LIBRARY_FAILED) {
            tally.library_errors += 1;
        }
        if said.starts_with(crate::witness::LIBRARY_WARNED) {
            tally.library_warnings += 1;
        }
        if line.mark == 'w' && said == said::WINDOW_OPENED {
            tally.window_starts += 1;
        }
        if said == said::WITHOUT_GOODBYE {
            tally.without_goodbye += 1;
        }
        if said == said::CARRY || said == said::CARRY_LEFT {
            tally.carries += 1;
        }
        if said == said::CARRY_LEFT {
            tally.left_behind += 1;
        }
        if said == said::DOOR_OPENED {
            tally.doors += 1;
        }
        if said == said::TURNED_AWAY {
            tally.turned_away += 1;
        }
        if said == said::INTRODUCED {
            let client = line.fact("as").unwrap_or("?").to_string();
            *tally.clients.entry(client).or_default() += 1;
        }
        if matches!(line.gravity, "NOTE" | "TRACE") {
            *routine
                .entry((line.channel.clone(), line.said.clone()))
                .or_default() += 1;
        }
    }

    let mut out: Vec<String> = summary(head, now, &tally)
        .lines()
        .map(|one| match one.split_once(": ") {
            Some((key, value)) => format!("{key}: {}", hidden.text(value)),
            None => one.to_string(),
        })
        .collect();

    groups.sort_by(|one, other| {
        (one.sample.rank(), std::cmp::Reverse(one.sample.when))
            .cmp(&(other.sample.rank(), std::cmp::Reverse(other.sample.when)))
    });
    let mut wrong: Vec<Vec<String>> = groups
        .iter()
        .take(GROUPS)
        .map(|group| {
            let line = &group.sample;
            let mut rows = vec![format!(
                "{:<5} {:<8} {} ×{} (24 h: {}) · last {}",
                line.gravity,
                line.channel,
                line.said,
                group.count,
                group.lately,
                line.stamp.get(..16).unwrap_or(&line.stamp)
            )];
            let facts = line.facts_said();
            if !facts.is_empty() {
                rows.push(format!("        {}", cut(&facts, line.most(SAMPLE))));
            }
            rows
        })
        .collect();
    let mut wrong_left = groups.len().saturating_sub(GROUPS);

    let mut counted: Vec<((String, String), usize)> = routine.into_iter().collect();
    counted.sort_by(|one, other| other.1.cmp(&one.1).then(one.0.cmp(&other.0)));
    let routine_rows: Vec<String> = counted
        .iter()
        .take(ROUTINES)
        .map(|((channel, said), count)| format!("{count:>6}  {channel:<8} {said}"))
        .collect();

    let shown: Vec<&Line> = lines.iter().filter(|one| !one.routine()).collect();
    let mut tail = folded(&shown);
    let mut tail_left = 0;
    if tail.len() > TAIL {
        tail_left = tail.len() - TAIL;
        tail.drain(..tail_left);
    }

    let begun = lines
        .first()
        .map(|one| one.stamp.get(..10).unwrap_or(&one.stamp).to_string());
    loop {
        let text = laid_out(
            &out,
            &wrong,
            wrong_left,
            unread,
            begun.as_deref(),
            &routine_rows,
            &tail,
            tail_left,
        );
        if text.len() <= MOST_BYTES {
            return text;
        }
        if tail.len() > 10 {
            let drop = (tail.len() / 4).max(1);
            tail.drain(..drop);
            tail_left += drop;
        } else if !wrong.is_empty() {
            wrong.pop();
            wrong_left += 1;
        } else if !tail.is_empty() {
            tail.remove(0);
            tail_left += 1;
        } else {
            out.truncate(out.len().saturating_sub(1));
            if out.is_empty() {
                return format!("{FORMAT}\n");
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn laid_out(
    summary: &[String],
    wrong: &[Vec<String>],
    wrong_left: usize,
    unread: usize,
    begun: Option<&str>,
    routine: &[String],
    tail: &[String],
    tail_left: usize,
) -> String {
    let mut text = summary.join("\n");
    text.push_str("\n\n== what went wrong (warnings and errors, grouped by shape");
    if let Some(begun) = begun {
        text.push_str(&format!("; logs since {begun}"));
    }
    text.push_str(") ==\n");
    if wrong.is_empty() {
        text.push_str("nothing\n");
    }
    for rows in wrong {
        for row in rows {
            text.push_str(row);
            text.push('\n');
        }
    }
    if wrong_left > 0 {
        text.push_str(&format!(
            "({wrong_left} more kinds left out to fit an issue)\n"
        ));
    }
    if unread > 0 {
        text.push_str(&format!(
            "({unread} lines of the logs could not be read and are left out)\n"
        ));
    }
    text.push_str("\n== routine in the last 24 h (counted, not listed) ==\n");
    if routine.is_empty() {
        text.push_str("nothing\n");
    }
    for row in routine {
        text.push_str(row);
        text.push('\n');
    }
    text.push_str(&format!(
        "\n== last {} lines that are not routine ==\n",
        tail.len()
    ));
    if tail_left > 0 {
        text.push_str(&format!("({tail_left} older lines left out)\n"));
    }
    for row in tail {
        text.push_str(row);
        text.push('\n');
    }
    text
}

fn summary(head: &Head, now: &Zoned, tally: &Tally) -> String {
    let up = format!(
        "{} · {} window starts in 24 h",
        head.up
            .as_deref()
            .map_or_else(|| "unknown".to_string(), |up| format!("window {up}")),
        tally.window_starts
    );
    let sync = format!(
        "{} · last carry {} · {} carries in 24 h, {} left work behind",
        head.sync,
        tally.last_carry.as_deref().unwrap_or("none"),
        tally.carries,
        tally.left_behind
    );
    let mut clients: Vec<(&String, &usize)> = tally.clients.iter().collect();
    clients.sort_by(|one, other| other.1.cmp(one.1).then(one.0.cmp(other.0)));
    let clients = match clients.is_empty() {
        true => "none".to_string(),
        false => clients
            .iter()
            .take(CLIENTS)
            .map(|(name, count)| format!("{name} {count}"))
            .collect::<Vec<_>>()
            .join(", "),
    };
    let agents = format!(
        "{} MCP doors opened in 24 h · tools turned away {} · clients: {clients}",
        tally.doors, tally.turned_away
    );
    let day = format!(
        "panics {} · window ended without goodbye {} · errors {} · warnings {} · library errors {} · library warnings {}",
        tally.panics,
        tally.without_goodbye,
        tally.errors,
        tally.warnings,
        tally.library_errors,
        tally.library_warnings
    );
    let panic = tally.last_panic.as_ref().map_or_else(
        || "none".to_string(),
        |line| {
            let facts = line.facts_said();
            cut(
                &format!(
                    "{} {}{}{}",
                    line.stamp.get(..16).unwrap_or(&line.stamp),
                    line.channel,
                    if facts.is_empty() { "" } else { "  " },
                    facts
                ),
                PANIC_LINE,
            )
        },
    );
    [
        FORMAT.to_string(),
        format!("app: {}", head.app),
        format!("system: {}", head.system),
        format!("runtime: {}", head.runtime),
        format!("written: {}", now.strftime("%Y-%m-%d %H:%M:%S %:z")),
        format!("up: {up}"),
        format!("last update: {}", head.last_update),
        format!("data: {}", head.data),
        format!("sync: {sync}"),
        format!("agents: {agents}"),
        format!("last 24 h: {day}"),
        format!("last panic: {panic}"),
        format!("settings: {}", head.settings),
    ]
    .join("\n")
}

fn folded(lines: &[&Line]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut before: Option<(String, String)> = None;
    let mut again = 0;
    let mut alike = true;
    let close = |out: &mut Vec<String>, again: usize, alike: bool| {
        if again > 0 {
            out.push(repeated(again, alike));
        }
    };
    for line in lines {
        let shape = line.shape();
        let whole = format!("{} {}", line.said, line.facts_said());
        if let Some((was, was_shape)) = &before
            && *was_shape == shape
        {
            again += 1;
            alike &= *was == whole;
            continue;
        }
        close(&mut out, again, alike);
        again = 0;
        alike = true;
        out.push(line.told());
        before = Some((whole, shape));
    }
    close(&mut out, again, alike);
    out
}

fn repeated(again: usize, alike: bool) -> String {
    match (again, alike) {
        (1, true) => "  (the line above, once more)".into(),
        (_, true) => format!("  (the line above, {again} more times)"),
        (1, false) => "  (one more like the line above, with other numbers)".into(),
        (_, false) => format!("  ({again} more like the line above, with other numbers)"),
    }
}

/// A number, an id or a hash reads as `#`, so lines that differ only in which one are alike.
fn numberless(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut word = String::new();
    let close = |word: &mut String, out: &mut String| {
        match word.chars().any(|one| one.is_ascii_digit()) {
            true => out.push('#'),
            false => out.push_str(word),
        }
        word.clear();
    };
    for one in text.chars() {
        if one.is_ascii_alphanumeric() {
            word.push(one);
        } else {
            close(&mut word, &mut out);
            out.push(one);
        }
    }
    close(&mut word, &mut out);
    out
}

fn cut(text: &str, most: usize) -> String {
    match text.char_indices().nth(most) {
        Some((at, _)) => format!("{}…", &text[..at]),
        None => text.to_string(),
    }
}

/// How long something lasted, as a person reads it.
pub fn span(secs: u64) -> String {
    let (days, hours, minutes) = (secs / 86_400, secs % 86_400 / 3_600, secs % 3_600 / 60);
    if days > 0 {
        return format!("{days} d {hours} h {minutes} min");
    }
    if hours > 0 {
        return format!("{hours} h {minutes} min");
    }
    format!("{minutes} min")
}

fn word_letter(one: char) -> bool {
    one.is_ascii_alphanumeric() || one == '_'
}

fn machine_ids(text: &str) -> Vec<String> {
    let mut found: Vec<String> = Vec::new();
    for (at, _) in text.match_indices("dev_") {
        if text[..at].chars().next_back().is_some_and(word_letter) {
            continue;
        }
        let id: String = text[at + 4..]
            .chars()
            .take_while(|one| one.is_ascii_alphanumeric())
            .collect();
        if machine_id(&id) && !found.contains(&id) {
            found.push(id);
        }
    }
    found
}

// A device id ends in the last 8 letters of a lowercased ULID: `dev_server` names no machine.
fn machine_id(id: &str) -> bool {
    id.len() == 8 && id.chars().all(|one| CROCKFORD.contains(one))
}

fn machines_hidden(text: &str, machines: &[String]) -> String {
    let mut out = text.to_string();
    for id in machines {
        out = swap(&out, &format!("dev_{id}"), "<machine>", true);
        out = swap(&out, id, "<machine>", true);
    }
    out
}

fn mail_hidden(text: &str) -> String {
    let local = |one: char| one.is_ascii_alphanumeric() || "._%+-".contains(one);
    let domain = |one: char| one.is_ascii_alphanumeric() || ".-".contains(one);
    let mut out = String::with_capacity(text.len());
    let mut kept = 0;
    for (at, _) in text.match_indices('@') {
        if at < kept {
            continue;
        }
        let begins = text[..at]
            .char_indices()
            .rev()
            .take_while(|(_, one)| local(*one))
            .last()
            .map(|(start, _)| start);
        let ends = at
            + 1
            + text[at + 1..]
                .char_indices()
                .take_while(|(_, one)| domain(*one))
                .last()
                .map_or(0, |(end, one)| end + one.len_utf8());
        let host = text[at + 1..ends].trim_end_matches('.');
        if let Some(begins) = begins
            && begins >= kept
            && host.contains('.')
        {
            out.push_str(&text[kept..begins]);
            out.push_str("<mail>");
            kept = at + 1 + host.len();
        }
    }
    out.push_str(&text[kept..]);
    out
}

/// The folder a cloud is cached in is named after its account.
fn clouds_hidden(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    loop {
        let found = ["cloud\\\\", "cloud\\", "cloud/"]
            .iter()
            .filter_map(|one| {
                rest.match_indices(one)
                    .find(|(at, _)| {
                        rest[..*at]
                            .chars()
                            .next_back()
                            .is_some_and(|before| before == '\\' || before == '/')
                    })
                    .map(|(at, said)| (at, said.len()))
            })
            .min_by_key(|(at, long)| (*at, std::cmp::Reverse(*long)));
        let Some((at, long)) = found else {
            break;
        };
        let begins = at + long;
        out.push_str(&rest[..begins]);
        let after = &rest[begins..];
        let ends = after
            .find(|one: char| "\\/\"' ".contains(one))
            .unwrap_or(after.len());
        if !after[..ends].starts_with('<') {
            out.push_str("<cloud>");
        } else {
            out.push_str(&after[..ends]);
        }
        rest = &after[ends..];
    }
    out.push_str(rest);
    out
}

/// An absolute path no known folder answered for is nobody's business; only a library's own
/// source, named in a panic, keeps its place.
fn paths_hidden(text: &str) -> String {
    let chars: Vec<(usize, char)> = text.char_indices().collect();
    let mut out = String::with_capacity(text.len());
    let mut kept = 0;
    let mut index = 0;
    while index < chars.len() {
        let (at, one) = chars[index];
        if at < kept {
            index += 1;
            continue;
        }
        let before = text[..at].chars().next_back();
        let opens = before.is_none_or(|was| !was.is_alphanumeric() && was != '_' && was != '<');
        let drive = one.is_ascii_alphabetic()
            && opens
            && text[at + 1..].starts_with(':')
            && text[at + 2..].starts_with(['\\', '/']);
        let rooted = one == '/'
            && before.is_none_or(|was| "\"'= (".contains(was))
            && text[at + 1..].starts_with(|next: char| next.is_ascii_alphabetic());
        let shared = one == '\\'
            && before.is_none_or(|was| "\"'= (".contains(was))
            && (text[at..].starts_with(r"\\") || text[at..].starts_with(r"\\\\"))
            && text[at..]
                .trim_start_matches('\\')
                .starts_with(|next: char| next.is_ascii_alphabetic());
        if !(drive || rooted || shared) {
            index += 1;
            continue;
        }
        let quoted = before == Some('"');
        let rest = &text[at..];
        let ends = path_end(rest, quoted);
        let path = &rest[..ends];
        out.push_str(&text[kept..at]);
        out.push_str(&path_kept(path));
        kept = at + ends;
        index += 1;
    }
    out.push_str(&text[kept..]);
    out
}

/// Where a path ends. Unquoted, it runs on past single spaces, since a folder may have them,
/// and gives up some words after it rather than leave a name half shown.
fn path_end(rest: &str, quoted: bool) -> usize {
    if quoted {
        return rest.find(['"', '\n']).unwrap_or(rest.len());
    }
    let mut end = 0;
    for (at, one) in rest.char_indices() {
        let closes = "\"\n\t".contains(one)
            || rest[at..].starts_with("  ")
            || ("'),;|".contains(one) && !goes_on(&rest[at..]));
        if closes {
            return at;
        }
        end = at + one.len_utf8();
    }
    end
}

// `D:\Clients (2026)\Acme`, `Acme, Inc\plan.md` and `O'Brien\x` go on past the mark: a folder
// follows it before the fact ends, or a letter right after an apostrophe.
fn goes_on(from: &str) -> bool {
    let mut chars = from.chars();
    let mark = chars.next();
    let rest = chars.as_str();
    if mark == Some('\'') && rest.starts_with(char::is_alphanumeric) {
        return true;
    }
    let fact = rest.find(['"', '\n', '\t']).unwrap_or(rest.len());
    let fact = &rest[..fact];
    let fact = fact.find("  ").map_or(fact, |two| &fact[..two]);
    fact.contains(['\\', '/'])
}

fn homes_hidden(text: &str) -> String {
    // Tisty's own places under the home; any other folder there may be the person's own.
    const APP_PLACES: [&str; 9] = [
        ".tisty",
        ".agents",
        "appdata/roaming/tisty",
        "appdata/local/tisty",
        "appdata/local/programs/tisty",
        ".config/tisty",
        ".local/share/tisty",
        ".local/bin/tisty",
        "library/application support/tisty",
    ];
    let mut out = String::with_capacity(text.len());
    let mut kept = 0;
    for (at, _) in text.match_indices('~') {
        if at < kept || text[..at].chars().next_back().is_some_and(word_letter) {
            continue;
        }
        let after = &text[at + 1..];
        let separators = after.len() - after.trim_start_matches(['\\', '/']).len();
        if separators == 0 {
            continue;
        }
        let inside = &after[separators..];
        let mut plain = inside.to_lowercase().replace('\\', "/");
        while plain.contains("//") {
            plain = plain.replace("//", "/");
        }
        let ours = APP_PLACES.iter().any(|place| {
            plain
                .strip_prefix(place)
                .is_some_and(|after| after.is_empty() || after.starts_with(['/', '"', ' ']))
        });
        if inside.is_empty() || ours || inside.starts_with('<') {
            continue;
        }
        let quoted = text[..at].ends_with('"');
        let ends = at + 1 + separators + path_end(inside, quoted);
        out.push_str(&text[kept..at]);
        out.push_str("<path>");
        kept = ends;
    }
    out.push_str(&text[kept..]);
    out
}

fn path_kept(path: &str) -> String {
    if path.starts_with("/rustc/") {
        return path.to_string();
    }
    for registry in ["registry\\\\src\\\\", "registry\\src\\", "registry/src/"] {
        if let Some((_, after)) = path.split_once(registry) {
            let sep = if registry.ends_with('/') { "/" } else { "\\" };
            if let Some((_, inside)) = after.split_once(sep) {
                return format!("<cargo>{sep}{}", inside.trim_start_matches('\\'));
            }
        }
    }
    "<path>".to_string()
}

/// Case-blind, letter by letter, optionally only where the needle stands as a word of its own.
fn swap(text: &str, needle: &str, with: &str, whole_word: bool) -> String {
    match whole_word {
        true => swap_where(text, needle, with, |before, after| {
            bounded(before) && bounded(after)
        }),
        false => swap_where(text, needle, with, |_, _| true),
    }
}

/// A folder named only where it ends: `C:\Users\Admin` is no part of `C:\Users\Administrator`.
/// A sibling it begins is hidden there as a path to its end, never half named after a swap.
fn swap_ended(text: &str, needle: &str, with: &str) -> String {
    if needle.is_empty() || !text.to_lowercase().contains(&needle.to_lowercase()) {
        return text.to_string();
    }
    let mut out = String::with_capacity(text.len());
    let mut kept = 0;
    for (start, _) in text.char_indices() {
        if start < kept {
            continue;
        }
        let Some(end) = found_at(text, start, needle) else {
            continue;
        };
        out.push_str(&text[kept..start]);
        let quoted = text[..start].ends_with('"');
        match folder_ends(text[end..].chars().next()) {
            true => {
                out.push_str(with);
                kept = end;
            }
            false => {
                out.push_str("<path>");
                kept = end + path_end(&text[end..], quoted);
            }
        }
    }
    out.push_str(&text[kept..]);
    out
}

fn folder_ends(next: Option<char>) -> bool {
    next.is_none_or(|it| "\\/\"'),;|:".contains(it) || it.is_control())
}

fn swap_where(
    text: &str,
    needle: &str,
    with: &str,
    fits: impl Fn(Option<char>, Option<char>) -> bool,
) -> String {
    if needle.is_empty() || !text.to_lowercase().contains(&needle.to_lowercase()) {
        return text.to_string();
    }
    let mut out = String::with_capacity(text.len());
    let mut kept = 0;
    for (start, _) in text.char_indices() {
        if start < kept {
            continue;
        }
        let Some(end) = found_at(text, start, needle) else {
            continue;
        };
        if !fits(
            text[..start].chars().next_back(),
            text[end..].chars().next(),
        ) {
            continue;
        }
        out.push_str(&text[kept..start]);
        out.push_str(with);
        kept = end;
    }
    out.push_str(&text[kept..]);
    out
}

fn found_at(text: &str, start: usize, needle: &str) -> Option<usize> {
    let mut there = text[start..].char_indices();
    let mut end = start;
    for wanted in needle.chars() {
        let (at, got) = there.next()?;
        if got != wanted && !got.to_lowercase().eq(wanted.to_lowercase()) {
            return None;
        }
        end = start + at + got.len_utf8();
    }
    Some(end)
}

fn bounded(next: Option<char>) -> bool {
    next.is_none_or(|it| !it.is_alphanumeric() && it != '_')
}

#[cfg(test)]
#[path = "bug_report_test.rs"]
mod tests;
