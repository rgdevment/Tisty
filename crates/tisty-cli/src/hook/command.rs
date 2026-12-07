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
const MOVING: [&str; 6] = ["cd", "pushd", "chdir", "set-location", "sl", "popd"];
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

pub fn publishes(command: &str) -> bool {
    pieces(&without_what_is_written(command))
        .split(|piece| *piece == Piece::End)
        .any(|one| {
            let (words, _) = apart(one);
            let Some(head) = words.first().map(|it| program(it)) else {
                return false;
            };
            let said = bare(&words[1..]);
            match head.as_str() {
                "git" => said.first() == Some(&"push"),
                "gh" => matches!(said.as_slice(), ["pr", "create" | "merge", ..]),
                _ => false,
            }
        })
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

#[cfg(tisty_flag = "relay")]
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
