use std::cell::Cell;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, Once, OnceLock};

use crate::text::one_line;
use tisty_platform::{Current, Identity};
// Only for its `log` feature, which hands what a library says through `tracing` to the listener.
use tracing as _;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Gravity {
    Trace,
    Note,
    Warn,
    Error,
    Fatal,
}

impl Gravity {
    fn worded(self) -> &'static str {
        match self {
            Gravity::Trace => "TRACE",
            Gravity::Note => "NOTE",
            Gravity::Warn => "WARN",
            Gravity::Error => "ERROR",
            Gravity::Fatal => "FATAL",
        }
    }
}

#[derive(Debug, Clone)]
pub enum Fact {
    Count(usize),
    Bytes(u64),
    Id(String),
    Code(&'static str),
    Path(PathBuf),
    Why(String),
    Word(&'static str),
    /// Words of the code itself, such as a source place or a thread's name: kept whole.
    Plain(String),
}

impl Fact {
    fn shown(&self) -> String {
        match self {
            Fact::Count(n) => n.to_string(),
            Fact::Bytes(n) => n.to_string(),
            Fact::Id(id) => one_line(&kept_short(Path::new(id))),
            Fact::Code(code) => (*code).to_string(),
            Fact::Path(at) => format!("\"{}\"", quoted(&hidden(&one_line(&kept_short(at))))),
            Fact::Why(why) => format!(
                "{:?}",
                hidden(&unnamed(&crate::masked::masked(&one_line(why))))
            ),
            Fact::Word(word) => (*word).to_string(),
            Fact::Plain(said) => hidden(&one_line(said)),
        }
    }
}

pub mod channel {
    pub const STORE: &str = "store";
    pub const CACHE: &str = "cache";
    pub const BRAIN: &str = "brain";
    pub const SYNC: &str = "sync";
    pub const ATTACH: &str = "attach";
    pub const CONFIG: &str = "config";
    pub const HERALD: &str = "herald";
    pub const WINDOW: &str = "window";
    pub const TERMINAL: &str = "terminal";
    pub const DOOR: &str = "door";
    pub const UPDATE: &str = "update";
    pub const AGENT: &str = "agent";
    pub const BACKUP: &str = "backup";
    pub const CLOUD: &str = "cloud";
    pub const HOOK: &str = "hook";
}

pub const LIBRARY_WARNED: &str = "a library warned";
pub const LIBRARY_FAILED: &str = "a library failed";
pub const LIBRARIES_TOO_MUCH: &str =
    "the libraries said too much, so the rest of this run is not written down";
pub const PANICKED: &str = "panicked";
/// What a panic said when it was put together while running, since then it may carry data.
pub const WITHHELD: &str = "its message was put together while running, so it is left out";

const HEARD_AT_MOST: usize = 200;
const SAID_AT_MOST: usize = 300;
const FRAMES: usize = 48;
/// A frame further than this from the start of the binary belongs to another.
const IMAGE_AT_MOST: usize = 0x1000_0000;

/// The libraries whose warnings and errors are written down, by the root of their target. Left
/// out on purpose: what parses the person's own text (html5ever, markup5ever, selectors), what
/// holds account names (keyring-core and its stores), and what carries notifications or the
/// clipboard (notify-rust, mac-notification-sys, arboard).
pub const HEARD_FROM: [&str; 24] = [
    "tauri",
    "tauri_runtime",
    "tauri_runtime_wry",
    "tauri_utils",
    "tao",
    "wry",
    "softbuffer",
    "tauri_plugin_clipboard_manager",
    "tauri_plugin_dialog",
    "tauri_plugin_fs",
    "tauri_plugin_global_shortcut",
    "tauri_plugin_notification",
    "tauri_plugin_single_instance",
    "tauri_plugin_updater",
    "rfd",
    "reqwest",
    "rustls_platform_verifier",
    "hyper_util",
    "h2",
    "quinn",
    "quinn_proto",
    "quinn_udp",
    "zbus",
    "jiff",
];

struct Kept {
    at: PathBuf,
    mark: char,
}

static KEPT: OnceLock<Mutex<Option<Kept>>> = OnceLock::new();
static ALL: AtomicBool = AtomicBool::new(false);
static HOOKED: Once = Once::new();

thread_local! {
    static INSIDE: Cell<bool> = const { Cell::new(false) };
}

/// A replay made only to read the past again has nothing new to tell.
pub(crate) fn hushed<T>(work: impl FnOnce() -> T) -> T {
    let was = INSIDE.with(|inside| inside.replace(true));
    let out = work();
    INSIDE.with(|inside| inside.set(was));
    out
}

fn held() -> &'static Mutex<Option<Kept>> {
    KEPT.get_or_init(|| Mutex::new(None))
}

pub const ROLLS_AT: u64 = 1024 * 1024;

#[cfg(test)]
pub(crate) static ALONE: Mutex<()> = Mutex::new(());

pub fn file(paths: &crate::paths::Paths) -> PathBuf {
    paths.private().join("tisty.log")
}

fn rolled(at: &Path) -> PathBuf {
    at.with_extension("log.1")
}

fn oldest(at: &Path) -> PathBuf {
    at.with_extension("log.2")
}

/// Where a log is rewritten before it takes the place of the one it cleans.
pub fn scrubbing(at: &Path) -> PathBuf {
    let mut name = at.as_os_str().to_owned();
    name.push(".scrub");
    PathBuf::from(name)
}

pub fn kept_files(paths: &crate::paths::Paths) -> Vec<PathBuf> {
    let at = file(paths);
    vec![oldest(&at), rolled(&at), at]
}

#[cfg(test)]
pub(crate) fn stops() {
    *held().lock().unwrap_or_else(|e| e.into_inner()) = None;
    ALL.store(false, Ordering::Relaxed);
}

pub mod mark {
    pub const WINDOW: char = 'w';
    pub const DOOR: char = 'd';
    pub const HOOK: char = 'h';
}

pub fn opens(paths: &crate::paths::Paths, mark: char) {
    kept(file(paths), wants_all(paths), mark);
}

pub fn keeps(at: PathBuf, all: bool) {
    kept(at, all, '-');
}

fn kept(at: PathBuf, all: bool, mark: char) {
    if let Some(parent) = at.parent() {
        let _ = std::fs::create_dir_all(parent);
        let _ = crate::paths::ours_alone(parent);
    }
    ALL.store(all, Ordering::Relaxed);
    *held().lock().unwrap_or_else(|e| e.into_inner()) = Some(Kept { at, mark });
}

pub fn keeping_all() -> bool {
    ALL.load(Ordering::Relaxed)
}

pub fn all_marker(paths: &crate::paths::Paths) -> PathBuf {
    paths.private().join("log-all")
}

fn wants_all(paths: &crate::paths::Paths) -> bool {
    let asked = std::env::var("TISTY_LOG")
        .map(|said| said.eq_ignore_ascii_case("all"))
        .unwrap_or(false);
    asked || all_marker(paths).exists()
}

pub fn trace(channel: &'static str, said: &'static str, facts: &[(&'static str, Fact)]) {
    write(Gravity::Trace, channel, said, facts);
}

pub fn note(channel: &'static str, said: &'static str, facts: &[(&'static str, Fact)]) {
    write(Gravity::Note, channel, said, facts);
}

/// A note a round finds again every time, written again only when what it says changes or a while has passed.
pub fn standing(channel: &'static str, said: &'static str, facts: &[(&'static str, Fact)]) {
    written(Gravity::Note, true, channel, said, facts);
}

pub fn warn(channel: &'static str, said: &'static str, facts: &[(&'static str, Fact)]) {
    write(Gravity::Warn, channel, said, facts);
}

pub fn error(channel: &'static str, said: &'static str, facts: &[(&'static str, Fact)]) {
    write(Gravity::Error, channel, said, facts);
}

pub fn fatal(channel: &'static str, said: &'static str, facts: &[(&'static str, Fact)]) {
    write(Gravity::Fatal, channel, said, facts);
}

fn write(
    gravity: Gravity,
    channel: &'static str,
    said: &'static str,
    facts: &[(&'static str, Fact)],
) {
    written(gravity, gravity == Gravity::Warn, channel, said, facts);
}

fn written(
    gravity: Gravity,
    quiet: bool,
    channel: &'static str,
    said: &str,
    facts: &[(&'static str, Fact)],
) {
    told(gravity, quiet, false, channel, said, facts);
}

/// `anyway` is for a panic, which may strike in the middle of a replay or of a line being written.
fn told(
    gravity: Gravity,
    quiet: bool,
    anyway: bool,
    channel: &'static str,
    said: &str,
    facts: &[(&'static str, Fact)],
) {
    if gravity < Gravity::Note && !ALL.load(Ordering::Relaxed) {
        return;
    }
    let was = INSIDE.with(|inside| inside.replace(true));
    if was && !anyway {
        return;
    }

    let kept = {
        let kept = held().lock().unwrap_or_else(|e| e.into_inner());
        kept.as_ref().map(|one| (one.at.clone(), one.mark))
    };
    if let Some((at, mark)) = kept {
        let now = jiff::ZonedDateTime::now();
        let line = lined(&now, mark, gravity, channel, said, facts);
        if !roll(&at) || quiet && said_lately(&at, &line) {
            INSIDE.with(|inside| inside.set(was));
            return;
        }
        // Only the process that makes the file heads it, however many write beside it.
        let made = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&at)
            .map(|file| (file, format!("{}{line}", headed(&now, mark))));
        let opened = made.or_else(|_| {
            std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(&at)
                .map(|file| (file, line))
        });
        if let Ok((mut file, said)) = opened {
            let _ = crate::paths::ours_alone(&at);
            let _ = file.write_all(said.as_bytes());
        }
    }
    INSIDE.with(|inside| inside.set(was));
}

const QUIET_FOR: std::time::Duration = std::time::Duration::from_secs(15 * 60);

/// A round that keeps failing the same way would push the line that explains it out of the log.
fn said_lately(at: &Path, line: &str) -> bool {
    use std::hash::{Hash, Hasher};

    static LATELY: OnceLock<Mutex<std::collections::HashMap<u64, std::time::Instant>>> =
        OnceLock::new();
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    at.hash(&mut hasher);
    line.split_once("  ")
        .map_or(line, |(_, rest)| rest)
        .hash(&mut hasher);
    let key = hasher.finish();
    let now = std::time::Instant::now();
    let mut seen = LATELY
        .get_or_init(Default::default)
        .lock()
        .unwrap_or_else(|e| e.into_inner());
    if seen
        .get(&key)
        .is_some_and(|then| now.duration_since(*then) < QUIET_FOR)
    {
        return true;
    }
    if seen.len() >= 512 {
        seen.clear();
    }
    seen.insert(key, now);
    false
}

/// A file that just began says what wrote it, since the lines that told it were rolled away.
fn headed(now: &jiff::ZonedDateTime, mark: char) -> String {
    lined(
        now,
        mark,
        Gravity::Note,
        "log",
        "this log file began",
        &[
            ("version", Fact::Id(env!("CARGO_PKG_VERSION").to_string())),
            ("os", Fact::Word(std::env::consts::OS)),
            ("arch", Fact::Word(std::env::consts::ARCH)),
        ],
    )
}

pub(crate) fn lined(
    now: &jiff::ZonedDateTime,
    mark: char,
    gravity: Gravity,
    channel: &'static str,
    said: &str,
    facts: &[(&'static str, Fact)],
) -> String {
    let mut line = format!(
        "{}  {mark} {:<6}  {:<5}  {:<8}  {}",
        now.strftime("%Y-%m-%d %H:%M:%S%.3f%:z"),
        std::process::id(),
        gravity.worded(),
        channel,
        one_line(said),
    );
    for (name, fact) in facts {
        line.push_str(&format!("  {name}={}", fact.shown()));
    }
    line.push('\n');
    line
}

fn rolling(at: &Path) -> PathBuf {
    at.with_extension("log.rolling")
}

/// False once a file that cannot be rolled has grown past twice its share, so the log stays bounded.
fn roll(at: &Path) -> bool {
    let Ok(meta) = std::fs::metadata(at) else {
        return true;
    };
    if meta.len() < ROLLS_AT {
        return true;
    }

    let gate = std::fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(at.with_extension("log.lock"));
    if let Ok(gate) = gate
        && gate.try_lock().is_ok()
    {
        // The live file moves aside first, so a rename that fails leaves every generation in place.
        if std::fs::metadata(at).map(|now| now.len()).unwrap_or(0) >= ROLLS_AT
            && std::fs::rename(at, rolling(at)).is_ok()
        {
            let _ = std::fs::rename(rolled(at), oldest(at));
            let _ = std::fs::rename(rolling(at), rolled(at));
        }
        let _ = gate.unlock();
    }
    std::fs::metadata(at).map_or(true, |now| now.len() < 2 * ROLLS_AT)
}

/// Once a process: every panic and what the libraries warn of go where everything else does.
pub fn catches(channel: &'static str) {
    HOOKED.call_once(|| {
        listens(channel);
        let before = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |info| {
            let at = info.location().map_or_else(
                || "an unknown place".to_string(),
                |one| format!("{}:{}:{}", one.file(), one.line(), one.column()),
            );
            let thread = std::thread::current();
            let frames = frames_of(&backtrace::Backtrace::new_unresolved());
            told(
                Gravity::Fatal,
                false,
                true,
                channel,
                PANICKED,
                &[
                    ("at", Fact::Plain(at)),
                    (
                        "thread",
                        Fact::Plain(thread.name().unwrap_or("without a name").to_string()),
                    ),
                    ("message", Fact::Why(said_in(info.payload()))),
                    ("frames", Fact::Plain(frames)),
                ],
            );
            before(info);
        }));
    });
}

/// Only a message written into the code is kept: one put together while running may hold data.
pub fn said_in(payload: &(dyn std::any::Any + Send)) -> String {
    if let Some(said) = payload.downcast_ref::<&'static str>() {
        return (*said).to_string();
    }
    if payload.is::<String>() {
        return WITHHELD.to_string();
    }
    "with nothing said".to_string()
}

fn frames_of(trace: &backtrace::Backtrace) -> String {
    let places: Vec<(usize, Option<usize>)> = trace
        .frames()
        .iter()
        .map(|frame| {
            (
                frame.ip() as usize,
                frame.module_base_address().map(|base| base as usize),
            )
        })
        .collect();
    offsets(&places)
}

/// Each frame as `+0x…` from the start of the binary the first frame ran in, `?` for one outside
/// it. Only Windows says where a binary starts; elsewhere the place alone has to do.
pub fn offsets(places: &[(usize, Option<usize>)]) -> String {
    let Some(ours) = places.first().and_then(|(_, base)| *base) else {
        return "unknown here".to_string();
    };
    let mut said: Vec<String> = places
        .iter()
        .take(FRAMES)
        .map(
            |(ip, its)| match its.is_none_or(|its| its == ours) && within(*ip, ours) {
                true => format!("+{:#x}", ip - ours),
                false => "?".to_string(),
            },
        )
        .collect();
    // The frames that start a thread are the system's, the same in every panic.
    while said.last().is_some_and(|one| one == "?") {
        said.pop();
    }
    match said.is_empty() {
        true => "none".to_string(),
        false => said.join(" "),
    }
}

fn within(ip: usize, base: usize) -> bool {
    ip >= base && ip - base < IMAGE_AT_MOST
}

/// Whether a target is one of the libraries heard from, by the crate it names first.
pub fn heard_from(target: &str) -> bool {
    let root = target.split("::").next().unwrap_or(target);
    HEARD_FROM.contains(&root)
}

/// What a library said, as one line of the log: its words masked like any reason, then cut.
pub fn library_said(failed: bool, target: &str, said: &str) -> String {
    let what = if failed {
        LIBRARY_FAILED
    } else {
        LIBRARY_WARNED
    };
    let words: String = said
        .chars()
        .map(|one| if one.is_control() { ' ' } else { one })
        .collect();
    let clean = one_line(&hidden(&unnamed(&crate::masked::masked(&one_line(&words)))));
    let cut: String = clean.chars().take(SAID_AT_MOST).collect();
    format!("{what}, {target}: {cut}")
}

struct Listener {
    channel: OnceLock<&'static str>,
    heard: std::sync::atomic::AtomicUsize,
}

impl log::Log for Listener {
    fn enabled(&self, meta: &log::Metadata<'_>) -> bool {
        meta.level() <= log::Level::Warn && heard_from(meta.target())
    }

    fn log(&self, record: &log::Record<'_>) {
        // What a library says while a line is being written would not be written: it costs nothing.
        if !self.enabled(record.metadata()) || INSIDE.with(Cell::get) {
            return;
        }
        let whose = self.channel.get().copied().unwrap_or(channel::WINDOW);
        let failed = record.level() == log::Level::Error;
        // A warning said again is folded by `said_lately`, so it never spends the room of one not said yet.
        let mut shaped = None;
        if !failed && self.heard.load(Ordering::Relaxed) < HEARD_AT_MOST {
            let said = library_said(failed, record.target(), &record.args().to_string());
            if said_again(&said) {
                written(Gravity::Warn, true, whose, &said, &[]);
                return;
            }
            shaped = Some(said);
        }
        let heard = self.heard.fetch_add(1, Ordering::Relaxed);
        if heard < HEARD_AT_MOST {
            let said = shaped.unwrap_or_else(|| {
                library_said(failed, record.target(), &record.args().to_string())
            });
            let gravity = if failed {
                Gravity::Error
            } else {
                Gravity::Warn
            };
            written(gravity, !failed, whose, &said, &[]);
        } else if heard == HEARD_AT_MOST {
            written(Gravity::Warn, false, whose, LIBRARIES_TOO_MUCH, &[]);
        }
    }

    fn flush(&self) {}
}

// Remembers each warning a library said in this run, as a hash, the first time it is said.
fn said_again(said: &str) -> bool {
    use std::hash::{Hash, Hasher};

    static SAID: OnceLock<Mutex<std::collections::HashSet<u64>>> = OnceLock::new();
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    said.hash(&mut hasher);
    let mut seen = SAID
        .get_or_init(Default::default)
        .lock()
        .unwrap_or_else(|e| e.into_inner());
    if seen.contains(&hasher.finish()) {
        return true;
    }
    if seen.len() < 4 * HEARD_AT_MOST {
        seen.insert(hasher.finish());
    }
    false
}

static LISTENER: Listener = Listener {
    channel: OnceLock::new(),
    heard: std::sync::atomic::AtomicUsize::new(0),
};

fn listens(channel: &'static str) {
    let _ = LISTENER.channel.set(channel);
    if log::set_logger(&LISTENER).is_ok() {
        log::set_max_level(log::LevelFilter::Warn);
    }
}

pub fn recent(paths: &crate::paths::Paths, most: usize) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    for one in kept_files(paths).iter().rev() {
        let wanted = most - lines.len();
        if wanted == 0 {
            break;
        }
        let mut older = last_lines(one, wanted);
        older.append(&mut lines);
        lines = older;
    }
    lines
}

const A_LINE_WEIGHS: u64 = 512;

fn last_lines(at: &Path, most: usize) -> Vec<String> {
    use std::io::{Read, Seek, SeekFrom};
    let Ok(mut file) = std::fs::File::open(at) else {
        return Vec::new();
    };
    let length = file.metadata().map(|meta| meta.len()).unwrap_or(0);
    let mut from = length.saturating_sub((most as u64).saturating_mul(A_LINE_WEIGHS));
    loop {
        let mut raw = Vec::new();
        if file.seek(SeekFrom::Start(from)).is_err() || file.read_to_end(&mut raw).is_err() {
            return Vec::new();
        }
        let text = String::from_utf8_lossy(&raw);
        let mut lines: Vec<String> = text.lines().map(str::to_owned).collect();
        // A read begun mid-line holds a torn first line, so it is enough only with more than asked.
        if from > 0 && lines.len() <= most {
            from = 0;
            continue;
        }
        if lines.len() > most {
            lines.drain(..lines.len() - most);
        }
        return lines;
    }
}

pub fn weighs(paths: &crate::paths::Paths) -> u64 {
    kept_files(paths)
        .iter()
        .filter_map(|one| std::fs::metadata(one).ok())
        .map(|meta| meta.len())
        .sum()
}

pub fn forget(paths: &crate::paths::Paths) -> crate::Result<()> {
    let at = file(paths);
    let scrubbed: Vec<PathBuf> = kept_files(paths).iter().map(|one| scrubbing(one)).collect();
    for one in [
        at.with_extension("log.lock"),
        rolling(&at),
        oldest(&at),
        rolled(&at),
        at,
    ]
    .into_iter()
    .chain(scrubbed)
    {
        match std::fs::remove_file(&one) {
            Ok(()) => {}
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => return Err(crate::Error::Io(e)),
        }
    }
    Ok(())
}

pub fn hidden(text: &str) -> String {
    match Current.user_name() {
        Some(name) => without(text, &name),
        None => text.to_string(),
    }
}

/// Letter by letter: lowering a whole text can change its length and cut a letter in half.
fn without(text: &str, who: &str) -> String {
    let needle: Vec<char> = who.chars().collect();
    if needle.len() < 3 {
        return text.to_string();
    }
    let alike =
        |one: char, other: char| one == other || one.to_lowercase().eq(other.to_lowercase());
    let letters: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len());
    let mut at = 0;
    while at < letters.len() {
        let here = letters[at..].len() >= needle.len()
            && needle
                .iter()
                .zip(&letters[at..])
                .all(|(n, l)| alike(*n, *l));
        match here {
            true => {
                out.push_str("···");
                at += needle.len();
            }
            false => {
                out.push(letters[at]);
                at += 1;
            }
        }
    }
    out
}

/// A name under attachments/ or docs/ is the person's own words, wherever in a reason it turns up.
fn unnamed(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(end) = named_folder(rest) {
        out.push_str(&rest[..end]);
        out.push('…');
        let after = &rest[end..];
        rest = &after[name_ends(after)..];
    }
    out.push_str(rest);
    out
}

// A name may hold spaces, `(`, `'` or `,`: it runs to its last extension before a hard stop.
fn name_ends(after: &str) -> usize {
    let colon = after.match_indices(':').map(|(at, _)| at).find(|at| {
        after[at + 1..]
            .chars()
            .next()
            .is_none_or(char::is_whitespace)
    });
    let stop = after
        .find(['\n', '\r', '"', ';', '|', '<', '>'])
        .into_iter()
        .chain(colon)
        .min()
        .unwrap_or(after.len());
    let named = &after[..stop];
    let extension_end = named
        .match_indices('.')
        .filter_map(|(at, _)| {
            let ext = &named[at + 1..];
            let long = ext
                .find(|one: char| !one.is_ascii_alphanumeric())
                .unwrap_or(ext.len());
            (1..=8).contains(&long).then_some(at + 1 + long)
        })
        .next_back();
    extension_end.unwrap_or_else(|| {
        named
            .find(|one: char| one.is_whitespace() || "'`,)]".contains(one))
            .unwrap_or(named.len())
    })
}

fn quoted(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for one in text.chars() {
        match one {
            '"' => out.push_str("\\\""),
            one if one.is_control() => out.extend(one.escape_default()),
            one => out.push(one),
        }
    }
    out
}

fn named_folder(text: &str) -> Option<usize> {
    ["attachments/", "attachments\\", "docs/", "docs\\"]
        .iter()
        .filter_map(|folder| {
            text.match_indices(folder)
                .find(|(at, _)| {
                    text[..*at]
                        .chars()
                        .next_back()
                        .is_none_or(|before| !before.is_alphanumeric() && before != '_')
                })
                .map(|(at, _)| at + folder.len())
        })
        .min()
}

fn kept_short(at: &Path) -> String {
    let mut said = std::path::PathBuf::new();
    for part in at.components() {
        let hidden = matches!(
            part.as_os_str().to_str(),
            Some("attachments") | Some("docs")
        );
        said.push(part);
        if hidden {
            said.push("…");
            break;
        }
    }
    said.display().to_string()
}

#[cfg(test)]
#[path = "witness_test.rs"]
mod tests;
