use std::io::{Read, Write};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use tisty_platform::{Current, Processes};

pub(crate) const SAID_AT_MOST: usize = 64 * 1024;
pub(crate) const POLL: Duration = Duration::from_millis(20);
const SAID_AFTER: Duration = Duration::from_secs(1);
pub const AFTER_END: Duration = Duration::from_millis(800);
const FELL_WITHIN: Duration = Duration::from_millis(700);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ran {
    pub code: Option<i32>,
    pub said: String,
    pub said_more: bool,
    pub timed_out: bool,
    pub took: Duration,
}

pub struct Started {
    pub command: Command,
    pub heard: Vec<u8>,
    pub timeout: Duration,
    pub asked_at: Instant,
}

/// Why a program gave no answer.
#[derive(Debug)]
pub enum NotRan {
    Unstarted(std::io::Error),
    /// It had started, so it was ended at once: it may have done something already.
    Untied(std::io::Error),
}

pub fn run(started: Started) -> Result<Ran, NotRan> {
    ran(started, None)
}

/// Dropping it ends the child and all it started.
pub trait Tie: Send {
    /// Lets go of what is left running and ends none of it.
    fn loosed(self: Box<Self>);
}

pub type Tied = Box<dyn Tie>;

/// What a run is held by, beside its time.
pub struct Held<'a> {
    /// Ends the whole tree as soon as it says so.
    pub stopped: &'a dyn Fn() -> bool,
    /// Ties the child as it starts, so nothing it started outlives it. One that cannot be tied does not run.
    pub tied: &'a dyn Fn(&Child) -> std::io::Result<Tied>,
    /// Whether what it leaves running goes on when it ends by itself. Cut short, it always takes all with it.
    pub lets_go: bool,
}

pub fn run_held(started: Started, held: Held<'_>) -> Result<Ran, NotRan> {
    ran(started, Some(held))
}

fn ran(started: Started, held: Option<Held<'_>>) -> Result<Ran, NotRan> {
    let stopped = || held.as_ref().is_some_and(|held| (held.stopped)());
    let Started {
        mut command,
        heard,
        timeout,
        asked_at,
    } = started;
    command
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::piped());
    Current.alone(&mut command);
    let began = Instant::now();
    let mut child = command.spawn().map_err(NotRan::Unstarted)?;
    let tied = match held.as_ref().map(|held| (held.tied)(&child)).transpose() {
        Ok(tied) => tied,
        Err(why) => {
            Current.felled(&mut child);
            return Err(NotRan::Untied(why));
        }
    };
    if let Some(mut into) = child.stdin.take() {
        std::thread::spawn(move || {
            let _ = into.write_all(&heard);
        });
    }
    let kept = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let (tell, ended) = std::sync::mpsc::channel::<()>();
    if let Some(from) = child.stderr.take() {
        let into = std::sync::Arc::clone(&kept);
        std::thread::spawn(move || {
            let mut from = from;
            let mut chunk = [0u8; 4096];
            while let Ok(read @ 1..) = from.read(&mut chunk) {
                // Read to its end past what is kept: a program whose pipe closes under it breaks off midway.
                if let Ok(mut said) = into.lock() {
                    let room = (SAID_AT_MOST + 1).saturating_sub(said.len());
                    said.extend_from_slice(&chunk[..read.min(room)]);
                }
            }
            let _ = tell.send(());
        });
    }
    let mut timed_out = false;
    let mut cut = false;
    let mut tied = Some(tied);
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break Some(status),
            // Whoever reads its output waits for every holder of the pipe, so the tree must end before the answer.
            Ok(None) if asked_at.elapsed() >= timeout || stopped() => {
                cut = true;
                timed_out = asked_at.elapsed() >= timeout;
                let tied = tied.take().flatten();
                let (felled, done) = std::sync::mpsc::channel::<()>();
                std::thread::spawn(move || {
                    let mut child = child;
                    let held = tied.is_some();
                    drop(tied);
                    match held {
                        true => {
                            let _ = child.kill();
                            let _ = child.wait();
                        }
                        false => Current.felled(&mut child),
                    }
                    let _ = felled.send(());
                });
                let _ = done.recv_timeout(FELL_WITHIN);
                break None;
            }
            Ok(None) => std::thread::sleep(POLL),
            Err(_) => break None,
        }
    };
    let lets_go = status.is_some() && held.as_ref().is_some_and(|held| held.lets_go);
    match tied.flatten() {
        Some(tied) if lets_go => tied.loosed(),
        tied => drop(tied),
    }
    if !cut {
        let left = timeout.saturating_sub(asked_at.elapsed()) + AFTER_END;
        let _ = ended.recv_timeout(SAID_AFTER.min(left));
    }
    let mut said = kept.lock().map(|said| said.clone()).unwrap_or_default();
    let said_more = said.len() > SAID_AT_MOST;
    said.truncate(SAID_AT_MOST);
    Ok(Ran {
        code: status.and_then(|it| it.code()),
        said: String::from_utf8_lossy(&said).trim().to_string(),
        said_more,
        timed_out,
        took: began.elapsed(),
    })
}

#[cfg(test)]
#[path = "processes_test.rs"]
mod tests;
