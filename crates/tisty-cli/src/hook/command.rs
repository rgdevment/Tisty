use std::iter::Peekable;
use std::str::Chars;

const SAYING: [&str; 4] = ["cat", "echo", "printf", "write-output"];
const WRITING: [&str; 7] = [
    "out-file",
    "set-content",
    "add-content",
    "new-item",
    "sc",
    "ac",
    "ni",
];
const NAMING: [&str; 4] = ["-path", "-filepath", "-literalpath", "-pspath"];
const MOVING: [&str; 8] = [
    "cd",
    "pushd",
    "chdir",
    "set-location",
    "sl",
    "popd",
    "push-location",
    "pop-location",
];
const HERE_STRING: &str = "@";
const COPYING: [&str; 8] = [
    "cp",
    "mv",
    "copy",
    "move",
    "copy-item",
    "move-item",
    "cpi",
    "mi",
];
const SENT_TO: [&str; 2] = ["-t", "--target-directory"];
const TAKEN_FROM: [&str; 3] = ["-path", "-literalpath", "-lp"];
const VALUED_IN_COPIES: [&str; 4] = ["-filter", "-include", "-exclude", "-credential"];
// Matched in its own case: `cp -s` takes no value.
const SUFFIXED: [&str; 2] = ["-S", "--suffix"];
const POWERSHELL: [&str; 2] = ["powershell", "pwsh"];
const NESTED_AT_MOST: u8 = 2;
const OPENING: [&str; 3] = ["open(", "io.open(", "codecs.open("];
const WRITING_MODES: [char; 4] = ['w', 'a', 'x', '+'];
const DOTNET_WRITES: [&str; 6] = [
    "file]::writealltext",
    "file]::writealllines",
    "file]::appendalltext",
    "file]::appendalllines",
    "file]::createtext",
    "file]::appendtext",
];
const GIT_READS: [&str; 3] = ["commit", "tag", "notes"];
const GIT_GLOBAL_VALUED: [&str; 4] = ["-C", "-c", "--git-dir", "--work-tree"];
const GIT_FILE: [&str; 2] = ["-F", "--file"];
const GH_READS: [&str; 3] = ["pr", "issue", "release"];
const GH_GLOBAL_VALUED: [&str; 2] = ["-R", "--repo"];
const GH_FILE: [&str; 3] = ["-F", "--body-file", "--notes-file"];
const READ_IN: &str = "$(cat ";
#[cfg(tisty_flag = "relay")]
const VALUED: [&str; 6] = ["-C", "-c", "-R", "--repo", "--git-dir", "--work-tree"];

#[derive(Debug, PartialEq, Eq)]
pub struct Written {
    pub path: String,
    /// The command moved somewhere first, so a path that depends on where it runs cannot be placed.
    pub moved: bool,
    pub copied: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Piece {
    Word(String),
    Into,
    Elsewhere,
    End,
    Subshell(bool),
}

/// Where a terminal command writes what it says itself: never what a program it runs would write.
pub fn written(command: &str) -> Vec<Written> {
    written_at(command, 0)
}

fn written_at(command: &str, depth: u8) -> Vec<Written> {
    let pieces = pieces(&without_what_is_written(command));
    let mut all = Vec::new();
    let mut moved = false;
    let mut called = false;
    for one in pieces.split(|piece| *piece == Piece::End) {
        let (words, into) = apart(one);
        // A .NET call puts its path after `(`, which ends the piece.
        if std::mem::take(&mut called)
            && let Some(first) = words.first()
        {
            all.push(Written {
                path: first.split(',').next().unwrap_or_default().to_string(),
                moved,
                copied: None,
            });
        }
        called = words.last().is_some_and(|it| {
            let it = it.to_lowercase();
            DOTNET_WRITES.iter().any(|one| it.ends_with(one))
        });
        let Some(head) = words.first().map(|it| program(it)) else {
            continue;
        };
        moved |= MOVING.contains(&head.as_str());
        if COPYING.contains(&head.as_str()) {
            let in_cmd = head == "copy" || head == "move";
            let landed = copies(&words[1..], in_cmd).into_iter();
            all.extend(landed.map(|(path, copied)| Written {
                path: path.to_string(),
                moved,
                copied,
            }));
        }
        if is_python(&head)
            && let Some(code) = python_code(&words[1..])
        {
            all.extend(opened(code).into_iter().map(|path| Written {
                path,
                moved,
                copied: None,
            }));
        }
        if depth < NESTED_AT_MOST
            && POWERSHELL.contains(&head.as_str())
            && let Some(script) = powershell_script(&words[1..])
        {
            all.extend(
                written_at(&script, depth + 1)
                    .into_iter()
                    .map(|one| Written {
                        moved: moved || one.moved,
                        ..one
                    }),
            );
        }
        let mut named: Vec<&str> = Vec::new();
        if SAYING.contains(&head.as_str()) || head == HERE_STRING {
            named.extend(into);
        }
        if head == "tee" || head == "tee-object" {
            named.extend(words[1..].iter().filter(|it| !it.starts_with('-')));
        }
        if WRITING.contains(&head.as_str()) {
            named.extend(target(&words[1..]));
        }
        all.extend(named.into_iter().map(|path| Written {
            path: path.to_string(),
            moved,
            copied: None,
        }));
    }
    all
}

/// Files a `git` or `gh` command takes a message, body or notes from, as it names them.
pub fn handed_to_git(command: &str) -> Vec<Written> {
    let mut all = Vec::new();
    let mut moved = false;
    for one in pieces(&without_what_is_written(command)).split(|piece| *piece == Piece::End) {
        let (words, _) = apart(one);
        let words: Vec<&str> = words
            .into_iter()
            .skip_while(|word| assigned(word))
            .collect();
        let Some(head) = words.first().map(|it| program(it)) else {
            continue;
        };
        moved |= MOVING.contains(&head.as_str());
        let rest = &words[1..];
        let flags: &[&str] = match head.as_str() {
            "git" if verb(rest, &GIT_GLOBAL_VALUED).is_some_and(|it| GIT_READS.contains(&it)) => {
                &GIT_FILE
            }
            "gh" if verb(rest, &GH_GLOBAL_VALUED).is_some_and(|it| GH_READS.contains(&it)) => {
                &GH_FILE
            }
            _ => continue,
        };
        let moved = moved || (head == "git" && placed_elsewhere(rest));
        let mut named: Vec<String> = Vec::new();
        let mut left = rest.iter().copied();
        while let Some(word) = left.next() {
            if flags.contains(&word) {
                named.extend(left.next().map(str::to_string));
            } else if let Some((flag, value)) = word.split_once('=')
                && flag.starts_with("--")
                && flags.contains(&flag)
            {
                named.push(value.to_string());
            }
            named.extend(read_in(word));
        }
        all.extend(
            named
                .into_iter()
                .filter(|path| !path.is_empty() && path != "-")
                .map(|path| Written {
                    path,
                    moved,
                    copied: None,
                }),
        );
    }
    all
}

fn placed_elsewhere(words: &[&str]) -> bool {
    let mut left = words.iter().copied();
    while let Some(word) = left.next() {
        if word == "-C" {
            return true;
        }
        if GIT_GLOBAL_VALUED.contains(&word) {
            left.next();
        } else if !word.starts_with('-') {
            return false;
        }
    }
    false
}

// The first word that is neither a flag nor a flag's value names what the program is asked to do.
fn verb<'a>(words: &[&'a str], valued: &[&str]) -> Option<&'a str> {
    let mut left = words.iter().copied();
    while let Some(word) = left.next() {
        if valued.contains(&word) {
            left.next();
        } else if !word.starts_with('-') {
            return Some(word);
        }
    }
    None
}

fn read_in(word: &str) -> Vec<String> {
    let mut all = Vec::new();
    let mut rest = word;
    while let Some(at) = rest.find(READ_IN) {
        rest = &rest[at + READ_IN.len()..];
        let inside = rest.split(')').next().unwrap_or_default();
        all.extend(
            inside
                .split_whitespace()
                .filter(|it| !it.starts_with('-'))
                .map(|it| it.trim_matches(['"', '\'']).to_string()),
        );
    }
    all
}

const SKILL_FILE: &str = "SKILL.md";
const SKILLS_FOLDER: &str = "skills";
const READING: [&str; 7] = ["cat", "type", "head", "tail", "sed", "get-content", "gc"];
const SHELLS: [&str; 4] = ["bash", "sh", "zsh", "dash"];

/// The skills a terminal command reads by their `…/skills/<name>/SKILL.md`, each once; a redirect's target is written, never read.
pub fn skills_read(command: &str) -> Vec<String> {
    let mut all = Vec::new();
    if command.contains(SKILL_FILE) {
        skills_read_at(command, 0, &mut all);
    }
    all
}

fn skills_read_at(command: &str, depth: u8, all: &mut Vec<String>) {
    for one in pieces(&without_what_is_written(command)).split(|piece| *piece == Piece::End) {
        let (words, _) = apart(one);
        let words: Vec<&str> = words
            .into_iter()
            .skip_while(|word| assigned(word))
            .collect();
        let Some(head) = words.first().map(|it| program(it)) else {
            continue;
        };
        let rest = &words[1..];
        if depth < NESTED_AT_MOST {
            let script = match head.as_str() {
                shell if POWERSHELL.contains(&shell) => powershell_script(rest),
                shell if SHELLS.contains(&shell) => shell_script(rest).map(str::to_string),
                "cmd" => cmd_script(rest),
                _ => None,
            };
            if let Some(script) = script {
                skills_read_at(&script, depth + 1, all);
            }
        }
        let reads = READING.contains(&head.as_str()) && !(head == "sed" && in_place(rest));
        if !reads {
            continue;
        }
        for name in rest.iter().filter_map(|word| skill_named(word)) {
            if !all.iter().any(|it| it == name) {
                all.push(name.to_string());
            }
        }
    }
}

fn in_place(words: &[&str]) -> bool {
    words.iter().any(|word| {
        word.starts_with("--in-place")
            || word
                .strip_prefix('-')
                .filter(|rest| !rest.starts_with('-'))
                .is_some_and(|rest| {
                    rest.chars()
                        .take_while(char::is_ascii_alphabetic)
                        .any(|one| one == 'i')
                })
    })
}

fn shell_script<'a>(words: &[&'a str]) -> Option<&'a str> {
    let mut left = words.iter().copied();
    while let Some(word) = left.next() {
        if word.starts_with("--") {
            continue;
        }
        let flags = word.strip_prefix('-').or_else(|| word.strip_prefix('+'))?;
        if flags.contains('c') {
            return left.next();
        }
        if flags.ends_with(['o', 'O']) {
            left.next();
        }
    }
    None
}

fn cmd_script(words: &[&str]) -> Option<String> {
    let at = words
        .iter()
        .position(|word| word.eq_ignore_ascii_case("/c") || word.eq_ignore_ascii_case("/k"))?;
    let script = words[at + 1..].join(" ");
    (!script.is_empty()).then_some(script)
}

fn skill_named(word: &str) -> Option<&str> {
    let mut parts = word.rsplit(['/', '\\']);
    let file = parts.next()?;
    let name = parts.next()?;
    let folder = parts.next()?;
    let plain = !matches!(name, "" | "." | "..")
        && name
            .chars()
            .all(|one| one.is_ascii_alphanumeric() || "_-.".contains(one));
    (file == SKILL_FILE && folder == SKILLS_FOLDER && plain).then_some(name)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Happened {
    Pushed,
    Opened,
    Merged,
    // `gh pr merge --auto` only asks: the merge itself is never seen here.
    Armed,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Folder {
    pub moves: Vec<String>,
    pub lost: bool,
}

/// What a command published, as it names it: nothing here is guessed from the folder.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Published {
    pub happened: Happened,
    pub branch: Option<String>,
    pub from: Option<String>,
    pub url: Option<String>,
    pub number: Option<u64>,
    pub repo: Option<String>,
    pub remote: Option<String>,
    pub every: bool,
    pub folder: Folder,
}

impl Published {
    fn new(happened: Happened, folder: &Folder) -> Self {
        Self {
            happened,
            branch: None,
            from: None,
            url: None,
            number: None,
            repo: None,
            remote: None,
            every: false,
            folder: folder.clone(),
        }
    }
}

const PUSH_VALUED: [&str; 5] = ["-o", "--push-option", "--repo", "--receive-pack", "--exec"];
const PUSH_SKIPPED: [&str; 3] = ["--tags", "--dry-run", "--delete"];
const PUSH_EVERY: [&str; 3] = ["--all", "--mirror", "--branches"];
const GH_VALUED: [&str; 26] = [
    "-R",
    "--repo",
    "-B",
    "--base",
    "-b",
    "--body",
    "-F",
    "--body-file",
    "-H",
    "--head",
    "-t",
    "--title",
    "-a",
    "--assignee",
    "-l",
    "--label",
    "-m",
    "--milestone",
    "-p",
    "--project",
    "-r",
    "--reviewer",
    "-T",
    "--template",
    "--recover",
    "--subject",
];
const GH_MERGE_VALUED: [&str; 11] = [
    "-R",
    "--repo",
    "-b",
    "--body",
    "-F",
    "--body-file",
    "-t",
    "--subject",
    "-A",
    "--author-email",
    "--match-head-commit",
];

pub fn published(command: &str) -> Vec<Published> {
    let mut all = Vec::new();
    let mut folder = Folder::default();
    let mut outside: Vec<Folder> = Vec::new();
    for one in pieces(&without_what_is_written(command)).split(|piece| *piece == Piece::End) {
        for piece in one {
            match piece {
                Piece::Subshell(true) => outside.push(folder.clone()),
                Piece::Subshell(false) => folder = outside.pop().unwrap_or_default(),
                _ => {}
            }
        }
        let (words, _) = apart(one);
        let words: Vec<&str> = words
            .into_iter()
            .skip_while(|word| assigned(word))
            .collect();
        let Some(head) = words.first().map(|it| program(it)) else {
            continue;
        };
        match head.as_str() {
            "cd" | "chdir" | "pushd" | "push-location" | "set-location" | "sl" => {
                moved_to(&mut folder, &words[1..]);
            }
            "popd" | "pop-location" => folder.lost = true,
            "git" => all.extend(pushed(&words[1..], &folder)),
            "gh" => all.extend(asked_of_gh(&words[1..], &folder)),
            _ => {}
        }
    }
    all
}

#[cfg(test)]
pub fn publishes(command: &str) -> bool {
    !published(command).is_empty()
}

fn moved_to(folder: &mut Folder, words: &[&str]) {
    let named: Vec<&str> = words
        .iter()
        .copied()
        .filter(|one| !one.starts_with('-') || *one == "-")
        .collect();
    match named.as_slice() {
        [to] if *to != "-" && !to.starts_with(['$', '~', '%']) => folder.moves.push(to.to_string()),
        _ => folder.lost = true,
    }
}

fn pushed(words: &[&str], folder: &Folder) -> Vec<Published> {
    let mut folder = folder.clone();
    let mut left = words.iter().copied();
    let mut verb = None;
    while let Some(word) = left.next() {
        match word {
            "-C" => match left.next() {
                Some(to) => folder.moves.push(to.to_string()),
                None => return Vec::new(),
            },
            "-c" | "--git-dir" | "--work-tree" | "--namespace" => {
                left.next();
            }
            _ if word.starts_with('-') => {}
            _ => {
                verb = Some(word);
                break;
            }
        }
    }
    if verb != Some("push") {
        return Vec::new();
    }
    let mut plain = Vec::new();
    let mut every = false;
    while let Some(word) = left.next() {
        let flag = word.split_once('=').map_or(word, |(name, _)| name);
        if PUSH_SKIPPED.contains(&flag) || short_with(word, &['n', 'd']) {
            return Vec::new();
        }
        if PUSH_EVERY.contains(&flag) {
            every = true;
        } else if PUSH_VALUED.contains(&word) {
            left.next();
        } else if !word.starts_with('-') {
            plain.push(word);
        }
    }
    let mut one = Published::new(Happened::Pushed, &folder);
    one.every = every;
    one.remote = plain.first().map(|it| it.to_string());
    let specs = plain.get(1..).unwrap_or_default();
    if specs.is_empty() || every {
        return vec![one];
    }
    let mut all = Vec::new();
    let mut left = specs.iter();
    while let Some(spec) = left.next() {
        if *spec == "tag" && left.next().is_some() {
            continue;
        }
        if let Some((from, to)) = refspec(spec) {
            let mut each = one.clone();
            each.branch = to;
            each.from = from;
            all.push(each);
        }
    }
    all
}

fn short_with(word: &str, letters: &[char]) -> bool {
    word.strip_prefix('-')
        .filter(|rest| !rest.starts_with('-') && !rest.is_empty())
        .is_some_and(|rest| {
            rest.chars().all(|one| one.is_ascii_alphabetic()) && rest.contains(letters)
        })
}

fn refspec(spec: &str) -> Option<(Option<String>, Option<String>)> {
    let spec = spec.trim_start_matches('+');
    let (from, to) = match spec.split_once(':') {
        Some(("", _)) => return None,
        Some((from, to)) => (from, to),
        None => (spec, spec),
    };
    let elsewhere = |one: &str| one.starts_with("refs/") && !one.starts_with("refs/heads/");
    if elsewhere(from) || elsewhere(to) {
        return None;
    }
    let bare = |one: &str| one.strip_prefix("refs/heads/").unwrap_or(one).to_string();
    let to = (to != "HEAD").then(|| bare(to));
    let from = Some(bare(from)).filter(|one| Some(one) != to.as_ref());
    Some((from, to))
}

fn asked_of_gh(words: &[&str], folder: &Folder) -> Vec<Published> {
    let merging = words.windows(2).any(|pair| pair == ["pr", "merge"]);
    let valued = |flag: &str| match merging {
        true => GH_MERGE_VALUED.contains(&flag),
        false => GH_VALUED.contains(&flag),
    };
    let mut flags: Vec<(&str, Option<&str>)> = Vec::new();
    let mut plain: Vec<&str> = Vec::new();
    let mut left = words.iter().copied();
    while let Some(word) = left.next() {
        if let Some((flag, value)) = word
            .split_once('=')
            .filter(|(one, _)| one.starts_with("--"))
        {
            flags.push((flag, Some(value)));
        } else if word.starts_with('-') && word.len() > 1 {
            let value = valued(word).then(|| left.next()).flatten();
            flags.push((word, value));
        } else {
            plain.push(word);
        }
    }
    let has = |names: &[&str]| flags.iter().any(|(flag, _)| names.contains(flag));
    let value = |names: &[&str]| {
        flags
            .iter()
            .rev()
            .find(|(flag, _)| names.contains(flag))
            .and_then(|(_, value)| *value)
            .map(str::to_string)
    };
    let happened = match plain.as_slice() {
        ["pr", "create", ..] if has(&["-w", "--web", "--dry-run"]) => return Vec::new(),
        ["pr", "create", ..] => Happened::Opened,
        ["pr", "merge", ..] if has(&["--disable-auto"]) => return Vec::new(),
        ["pr", "merge", ..] if has(&["--auto"]) => Happened::Armed,
        ["pr", "merge", ..] => Happened::Merged,
        _ => return Vec::new(),
    };
    let mut one = Published::new(happened, folder);
    one.repo = value(&["-R", "--repo"]);
    match happened {
        Happened::Opened => {
            one.branch = value(&["-H", "--head"]).map(|head| {
                head.rsplit_once(':')
                    .map_or(head.clone(), |(_, it)| it.into())
            });
        }
        _ => match plain.get(2).copied() {
            Some(said) if said.starts_with("https://") || said.starts_with("http://") => {
                one.url = Some(said.to_string());
            }
            Some(said) if said.trim_start_matches('#').parse::<u64>().is_ok() => {
                one.number = said.trim_start_matches('#').parse().ok();
            }
            Some(said) => one.branch = Some(said.to_string()),
            None => {}
        },
    }
    vec![one]
}

#[cfg(tisty_flag = "relay")]
pub fn moves_git(command: &str) -> bool {
    pieces(&without_what_is_written(command))
        .split(|piece| *piece == Piece::End)
        .any(|one| {
            let (words, _) = apart(one);
            let words: Vec<&str> = words
                .into_iter()
                .skip_while(|word| assigned(word))
                .collect();
            let Some(head) = words.first().map(|it| program(it)) else {
                return false;
            };
            let said = bare(&words[1..]);
            match head.as_str() {
                "git" => said.first().is_some_and(|verb| MOVES_GIT.contains(verb)),
                "gh" => matches!(said.as_slice(), ["pr", "merge" | "checkout", ..]),
                _ => false,
            }
        })
}

fn assigned(word: &str) -> bool {
    word.split_once('=').is_some_and(|(name, _)| {
        !name.is_empty()
            && name
                .bytes()
                .all(|one| one.is_ascii_alphanumeric() || one == b'_')
            && !name.as_bytes()[0].is_ascii_digit()
    })
}

#[cfg(tisty_flag = "relay")]
const MOVES_GIT: [&str; 14] = [
    "commit",
    "push",
    "pull",
    "checkout",
    "switch",
    "merge",
    "rebase",
    "reset",
    "stash",
    "cherry-pick",
    "revert",
    "am",
    "restore",
    "add",
];

#[cfg(tisty_flag = "relay")]
fn bare<'a>(words: &[&'a str]) -> Vec<&'a str> {
    let mut kept = Vec::new();
    let mut valued = false;
    for word in words {
        if std::mem::take(&mut valued) {
            continue;
        }
        if word.starts_with('-') {
            valued = VALUED.contains(word);
            continue;
        }
        kept.push(*word);
    }
    kept
}

fn apart(one: &[Piece]) -> (Vec<&str>, Vec<&str>) {
    let mut words = Vec::new();
    let mut into = Vec::new();
    let mut redirect: Option<&Piece> = None;
    for piece in one {
        match (piece, redirect.take()) {
            (Piece::Word(word), Some(Piece::Into)) => into.push(word.as_str()),
            (Piece::Word(_), Some(_)) => {}
            (Piece::Word(word), None) => words.push(word.as_str()),
            (Piece::Subshell(_), _) => {}
            (next, _) => redirect = Some(next),
        }
    }
    (words, into)
}

fn program(word: &str) -> String {
    let name = word.rsplit(['/', '\\']).next().unwrap_or(word);
    name.trim_end_matches(".exe").to_lowercase()
}

fn target<'a>(words: &[&'a str]) -> Option<&'a str> {
    let named = words
        .iter()
        .position(|it| NAMING.contains(&it.to_lowercase().as_str()));
    match named {
        Some(at) => words.get(at + 1).copied(),
        None => {
            let after_value = |at: usize| at > 0 && words[at - 1].eq_ignore_ascii_case("-value");
            let mut plain = words.iter().enumerate();
            plain
                .find(|(at, it)| !it.starts_with('-') && !after_value(*at))
                .map(|(_, it)| *it)
        }
    }
}

fn copies<'a>(words: &[&'a str], in_cmd: bool) -> Vec<(&'a str, Option<String>)> {
    let mut to = None;
    let mut from = Vec::new();
    let mut plain = Vec::new();
    let mut left = words.iter().copied();
    while let Some(word) = left.next() {
        let lower = word.to_lowercase();
        let joined = lower
            .starts_with("-dest")
            .then(|| word.split_once(':'))
            .flatten();
        let taken = lower
            .split_once(':')
            .filter(|(flag, _)| TAKEN_FROM.contains(flag))
            .map(|(flag, _)| &word[flag.len() + 1..])
            .map(|value| match value.is_empty() {
                true => left.next().unwrap_or_default(),
                false => value,
            });
        if let Some(folder) = word.strip_prefix("--target-directory=") {
            to = Some(folder);
        } else if let Some((_, value)) = joined {
            to = Some(value);
        } else if SENT_TO.contains(&word) || lower.starts_with("-dest") {
            to = left.next();
        } else if let Some(value) = taken {
            from.push(value);
        } else if TAKEN_FROM.contains(&lower.as_str()) {
            from.extend(left.next());
        } else if SUFFIXED.contains(&word) || VALUED_IN_COPIES.contains(&lower.as_str()) {
            left.next();
        } else if !word.starts_with('-') && !(in_cmd && switch(word)) {
            plain.push(word);
        }
    }
    let to = match to {
        Some(to) => to,
        None if from.is_empty() && plain.len() < 2 => return Vec::new(),
        None => match plain.pop() {
            Some(last) => last,
            None => return Vec::new(),
        },
    };
    from.extend(plain);
    from.iter()
        .map(|one| (to, one.rsplit(['/', '\\']).next().map(str::to_string)))
        .collect()
}

// `copy a.md b.md /Y` hands cmd a switch where another shell would see a path.
fn switch(word: &str) -> bool {
    word.strip_prefix('/').is_some_and(|rest| {
        (1..=2).contains(&rest.len()) && rest.chars().all(|it| it.is_ascii_alphabetic())
    })
}

fn opened(code: &str) -> Vec<String> {
    let mut all = Vec::new();
    for call in OPENING {
        for (at, _) in code.match_indices(call) {
            let bound = code[..at]
                .chars()
                .next_back()
                .is_none_or(|it| !(it.is_alphanumeric() || it == '_' || it == '.'));
            let Some((path, rest)) = bound.then(|| literal(&code[at + call.len()..])).flatten()
            else {
                continue;
            };
            let Some(rest) = rest.trim_start().strip_prefix(',') else {
                continue;
            };
            if writing_mode(rest) {
                all.push(path);
            }
        }
    }
    for (at, _) in code.match_indices("Path(") {
        let before = code[..at].trim_end_matches(|it: char| it.is_alphanumeric() || it == '_');
        if code[before.len()..at].starts_with("Pure") {
            continue;
        }
        let Some((path, rest)) = literal(&code[at + "Path(".len()..]) else {
            continue;
        };
        let Some(rest) = rest.trim_start().strip_prefix(')') else {
            continue;
        };
        let writes = rest.starts_with(".write_text(")
            || rest.starts_with(".write_bytes(")
            || rest.strip_prefix(".open(").is_some_and(writing_mode);
        if writes {
            all.push(path);
        }
    }
    all
}

fn writing_mode(said: &str) -> bool {
    let said = said.trim_start();
    let said = said
        .strip_prefix("mode")
        .map_or(said, |it| it.trim_start().trim_start_matches('='));
    literal(said).is_some_and(|(mode, _)| mode.contains(WRITING_MODES))
}

fn is_python(head: &str) -> bool {
    head == "py"
        || head
            .strip_prefix("python")
            .is_some_and(|version| version.chars().all(|it| it.is_ascii_digit() || it == '.'))
}

// Python reads its options until `-c`, `-m` or a script; `-c` may close a bundle such as `-Ic`.
fn python_code<'a>(words: &[&'a str]) -> Option<&'a str> {
    let mut left = words.iter().copied();
    while let Some(word) = left.next() {
        let flags = word
            .strip_prefix('-')
            .filter(|it| !it.is_empty() && !it.starts_with('-'))?;
        for (at, flag) in flags.char_indices() {
            let rest = &flags[at + 1..];
            match flag {
                'c' if rest.is_empty() => return left.next(),
                'c' => return Some(rest),
                'm' => return None,
                'W' | 'X' => {
                    if rest.is_empty() {
                        left.next();
                    }
                    break;
                }
                _ => {}
            }
        }
    }
    None
}

fn powershell_script(words: &[&str]) -> Option<String> {
    let at = words
        .iter()
        .map(|word| word.to_lowercase())
        .take_while(|word| !matches!(word.as_str(), "-file" | "-f"))
        .position(|word| word.len() >= 2 && "-command".starts_with(&word))?;
    let script = words[at + 1..].join(" ");
    (!script.is_empty()).then_some(script)
}

fn literal(said: &str) -> Option<(String, &str)> {
    let said = said.trim_start();
    let prefix = said.chars().take_while(|it| "rRbBuU".contains(*it)).count();
    if prefix > 2 {
        return None;
    }
    let raw = said[..prefix].contains(['r', 'R']);
    let said = &said[prefix..];
    let quote = said.chars().next().filter(|it| matches!(it, '\'' | '"'))?;
    let body = &said[1..];
    let mut kept = String::new();
    let mut left = body.char_indices();
    while let Some((at, one)) = left.next() {
        match one {
            '\\' if !raw => match left.next()?.1 {
                '\\' => kept.push('\\'),
                next if next == quote => kept.push(next),
                next => {
                    kept.push('\\');
                    kept.push(next);
                }
            },
            one if one == quote => return Some((kept, &body[at + 1..])),
            one => kept.push(one),
        }
    }
    None
}

// A here-document and a here-string hold what is written, which is never read.
fn without_what_is_written(command: &str) -> String {
    let mut kept = String::new();
    let mut lines = command.lines();
    while let Some(line) = lines.next() {
        match here_string(line) {
            Some((before, shut)) => {
                let after = lines.by_ref().find_map(|it| it.strip_prefix(shut));
                kept.push_str(before);
                kept.push_str(HERE_STRING);
                kept.push_str(after.unwrap_or_default());
            }
            None => {
                kept.push_str(line);
                for word in here_documents(line) {
                    let _ = lines.by_ref().find(|it| it.trim() == word);
                }
            }
        }
        kept.push('\n');
    }
    kept
}

fn here_string(line: &str) -> Option<(&str, &'static str)> {
    let line = line.trim_end();
    let single = line.strip_suffix("@'").map(|before| (before, "'@"));
    single.or_else(|| line.strip_suffix("@\"").map(|before| (before, "\"@")))
}

fn here_documents(line: &str) -> Vec<String> {
    let mut all = Vec::new();
    let mut rest = line;
    while let Some(at) = rest.find("<<") {
        rest = &rest[at + 2..];
        if let Some(past) = rest.strip_prefix('<') {
            rest = past;
            continue;
        }
        let word: String = rest
            .trim_start_matches('-')
            .trim_start()
            .trim_start_matches(['\'', '"', '\\'])
            .chars()
            .take_while(|it| it.is_alphanumeric() || *it == '_')
            .collect();
        if !word.is_empty() {
            all.push(word);
        }
    }
    all
}

fn pieces(said: &str) -> Vec<Piece> {
    let mut all = Vec::new();
    let mut word: Option<String> = None;
    let mut left = said.chars().peekable();
    while let Some(one) = left.next() {
        match one {
            '\'' | '"' => quoted(&mut left, one, word.get_or_insert_default()),
            '$' => substituted(&mut left, word.get_or_insert_default()),
            '\\' | '`' if matches!(left.peek(), Some('\n' | ' ')) => {
                if left.next() == Some(' ') {
                    word.get_or_insert_default().push(' ');
                }
            }
            '#' if word.is_none() => while left.next_if(|it| *it != '\n').is_some() {},
            '&' if left.peek() == Some(&'>') => finish(&mut all, &mut word),
            '\n' | ';' | '|' | '&' | '(' | ')' | '{' | '}' => {
                finish(&mut all, &mut word);
                all.push(Piece::End);
                if matches!(one, '(' | ')') {
                    all.push(Piece::Subshell(one == '('));
                }
            }
            '>' => {
                let stream = word.take_if(|it| it.chars().all(|c| c.is_ascii_digit()));
                finish(&mut all, &mut word);
                while left.next_if(|it| matches!(it, '>' | '|')).is_some() {}
                let copied = left.next_if_eq(&'&').is_some();
                let said = stream.is_none_or(|it| it == "1");
                all.push(match said && !copied {
                    true => Piece::Into,
                    false => Piece::Elsewhere,
                });
            }
            '<' => {
                finish(&mut all, &mut word);
                while left.next_if(|it| matches!(it, '<' | '-')).is_some() {}
                all.push(Piece::Elsewhere);
            }
            one if one.is_whitespace() => finish(&mut all, &mut word),
            one => word.get_or_insert_default().push(one),
        }
    }
    finish(&mut all, &mut word);
    all
}

fn finish(all: &mut Vec<Piece>, word: &mut Option<String>) {
    all.extend(word.take().map(Piece::Word));
}

fn quoted(left: &mut Peekable<Chars>, quote: char, word: &mut String) {
    while let Some(one) = left.next() {
        match one {
            '\\' if quote == '"' && left.peek() == Some(&'"') => {
                left.next();
                word.push('"');
            }
            one if one == quote => return,
            one => word.push(one),
        }
    }
}

fn substituted(left: &mut Peekable<Chars>, word: &mut String) {
    word.push('$');
    let (open, shut) = match left.peek() {
        Some('(') => ('(', ')'),
        Some('{') => ('{', '}'),
        _ => return,
    };
    let mut deep = 0;
    for one in left.by_ref() {
        word.push(one);
        deep += i32::from(one == open) - i32::from(one == shut);
        if deep == 0 {
            return;
        }
    }
}

#[cfg(test)]
#[path = "command_test.rs"]
mod tests;
