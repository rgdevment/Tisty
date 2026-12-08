use std::time::{Duration, Instant};

use tisty_core::witness::{self, Fact};

#[derive(Clone, Copy)]
pub(super) enum Ended {
    Ok,
    Refused(&'static str),
    Failed(&'static str),
    Protocol(i32),
}

#[derive(Clone, Copy)]
enum Kind {
    Search,
    Read,
    Write,
}

impl Kind {
    fn of(tool: &str) -> Kind {
        match tool {
            "workspace_search" | "workspace_catch_up" => Kind::Search,
            other if !super::catalogue::writes(other) => Kind::Read,
            _ => Kind::Write,
        }
    }

    fn worded(self) -> &'static str {
        match self {
            Kind::Search => "search",
            Kind::Read => "read",
            Kind::Write => "write",
        }
    }

    // Release build, 2,000 tasks and a 55 KB document: search 38-80 ms, read 21-27, write 37-70 (worst 317).
    fn slow_from(self) -> Duration {
        match self {
            Kind::Search => Duration::from_millis(1_000),
            Kind::Read => Duration::from_millis(500),
            Kind::Write => Duration::from_millis(1_000),
        }
    }
}

/// A client can send any text as a tool's name, so only a name Tisty knows reaches the log.
pub(super) fn named(name: &str) -> &'static str {
    match super::catalogue::known(name) {
        Some(known) => known,
        None if name.is_empty() => "none",
        None if super::brain::moved(name).is_some() => "moved",
        None => "unknown",
    }
}

pub(super) struct Clock(Instant);

impl Clock {
    pub(super) fn starts() -> Self {
        Self(Instant::now())
    }

    fn took(&self) -> Duration {
        self.0.elapsed()
    }
}

pub(super) fn tool(
    clock: &Clock,
    name: &str,
    by: &'static str,
    check: Option<&'static str>,
    ended: &Ended,
    answer: &str,
) {
    let took = clock.took();
    let tool = named(name);
    let ms = match ended {
        Ended::Ok => ("ms", Fact::Count(took.as_millis() as usize)),
        _ => ("ms", Fact::Count(coarse(took))),
    };
    let bytes = ("bytes", Fact::Bytes(answer.len() as u64));
    let mut facts = vec![("tool", Fact::Word(tool))];
    match ended {
        Ended::Ok => {
            facts.extend([("result", Fact::Word("ok")), ms, bytes]);
            witness::trace(witness::channel::AGENT, "the door answered a tool", &facts);
        }
        Ended::Protocol(code) => {
            facts.extend([
                ("code", Fact::Count(code.unsigned_abs() as usize)),
                ("result", Fact::Word("refused")),
                ("by", Fact::Code(by)),
            ]);
            facts.extend(check.map(|check| ("check", Fact::Code(check))));
            facts.extend([ms, bytes]);
            witness::warn(
                witness::channel::AGENT,
                "the door was spoken to in a way it does not know",
                &facts,
            );
        }
        Ended::Refused(code) | Ended::Failed(code) => {
            let result = match ended {
                Ended::Failed(_) => "failed",
                _ => "refused",
            };
            facts.extend([
                ("by", Fact::Code(by)),
                ("result", Fact::Word(result)),
                ("code", Fact::Code(code)),
                ms,
                bytes,
            ]);
            witness::warn(
                witness::channel::AGENT,
                "the door turned a tool away",
                &facts,
            );
        }
    }
    slow(tool, Kind::of(tool), took, ended, answer.len());
}

fn slow(tool: &'static str, kind: Kind, took: Duration, ended: &Ended, bytes: usize) {
    if took < kind.slow_from() {
        return;
    }
    let result = match ended {
        Ended::Ok => "ok",
        Ended::Failed(_) => "failed",
        Ended::Refused(_) | Ended::Protocol(_) => "refused",
    };
    witness::note(
        witness::channel::AGENT,
        "the door was slow to answer a tool",
        &[
            ("tool", Fact::Word(tool)),
            ("kind", Fact::Word(kind.worded())),
            ("result", Fact::Word(result)),
            ("ms", Fact::Count(took.as_millis() as usize)),
            ("bytes", Fact::Bytes(bytes as u64)),
        ],
    );
}

pub(super) fn request(clock: &Clock, method: &'static str, code: Option<i32>, answer: &str) {
    let ms = ("ms", Fact::Count(clock.took().as_millis() as usize));
    let bytes = ("bytes", Fact::Bytes(answer.len() as u64));
    match code {
        None => witness::trace(
            witness::channel::AGENT,
            "the door answered a request",
            &[("method", Fact::Word(method)), ms, bytes],
        ),
        Some(code) => witness::warn(
            witness::channel::AGENT,
            "the door could not answer a request",
            &[
                ("method", Fact::Word(method)),
                ("code", Fact::Count(code.unsigned_abs() as usize)),
                ms,
                bytes,
            ],
        ),
    }
}

/// A refusal repeated in a loop folds into one line only while its time reads the same.
fn coarse(took: Duration) -> usize {
    let ms = took.as_millis() as usize;
    let step = 10usize.pow(ms.max(10).ilog10());
    ms / step * step
}

const METHODS: [&str; 9] = [
    "completion/complete",
    "logging/setLevel",
    "resources/subscribe",
    "resources/unsubscribe",
    "sampling/createMessage",
    "tasks/get",
    "tasks/list",
    "tasks/cancel",
    "tasks/result",
];

/// A method Tisty does not serve is named only when it is one the protocol defines.
pub(super) fn method_named(method: &str) -> &'static str {
    METHODS
        .iter()
        .find(|known| **known == method)
        .copied()
        .unwrap_or("other")
}

/// The kind of line the door could not read, never the line itself.
pub(super) fn unreadable(why: &serde_json::Error) -> &'static str {
    match why.classify() {
        serde_json::error::Category::Io => "io",
        serde_json::error::Category::Syntax => "syntax",
        serde_json::error::Category::Data => "data",
        serde_json::error::Category::Eof => "eof",
    }
}
