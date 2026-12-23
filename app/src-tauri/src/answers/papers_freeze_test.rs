use super::*;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

const WRITES: usize = 400;
const DOCS_ENV: &str = "TISTY_FREEZE_DOCS";
const DATA_ENV: &str = "TISTY_FREEZE_DATA";
const TARGET_ENV: &str = "TISTY_FREEZE_TARGET";
const WRITER_ENV: &str = "TISTY_FREEZE_WRITER";
const BIG_BODY: usize = 400 * 1024;
const HOLD_FOR: Duration = Duration::from_millis(300);
const HOLDING_FOR: Duration = Duration::from_secs(3);

fn ms(at: Duration) -> f64 {
    at.as_secs_f64() * 1000.0
}

fn percentile(sorted: &[Duration], of: f64) -> f64 {
    match sorted.len() {
        0 => 0.0,
        n => ms(sorted[(((n - 1) as f64) * of).round() as usize]),
    }
}

fn sorted(mut all: Vec<Duration>) -> Vec<Duration> {
    all.sort();
    all
}

fn a_five_millisecond_sleep_really_lasts() -> f64 {
    let total: Duration = (0..200)
        .map(|_| {
            let start = Instant::now();
            std::thread::sleep(Duration::from_millis(5));
            start.elapsed()
        })
        .sum();
    ms(total) / 200.0
}

fn big_body(turn: usize) -> String {
    let mut body = format!(
        "# Agent

write {turn}

"
    );
    let mut line = 0;
    while body.len() < BIG_BODY {
        body.push_str(&format!(
            "line {line} of write {turn} with some words in it

"
        ));
        line += 1;
    }
    body
}

#[test]
#[ignore]
fn an_agent_writing_400_times_in_a_row() {
    let (Ok(docs), Ok(data), Ok(target)) = (
        std::env::var(DOCS_ENV),
        std::env::var(DATA_ENV),
        std::env::var(TARGET_ENV),
    ) else {
        return;
    };
    let writer = std::env::var(WRITER_ENV).unwrap_or_default();
    let data = std::path::PathBuf::from(data);
    let docs = std::path::PathBuf::from(docs);
    let by = tisty_core::history::Writer::now(&data, Some("agent".into()));
    let start = Instant::now();
    if writer == "holding" {
        let mut holds = 0;
        while start.elapsed() < HOLDING_FOR {
            let alone = tisty_core::docs::hold(&docs).unwrap();
            std::thread::sleep(HOLD_FOR);
            drop(alone);
            holds += 1;
            std::thread::sleep(Duration::from_millis(5));
        }
        println!("AGENT holds={holds} total_ms={:.1}", ms(start.elapsed()));
        return;
    }
    let mut slowest = Duration::ZERO;
    for turn in 0..WRITES {
        let body = match writer.as_str() {
            "big" => big_body(turn),
            _ => format!(
                "# Agent

write {turn}
"
            ),
        };
        let began = Instant::now();
        tisty_core::docs::write_by(&docs, &by, &target, &body).unwrap();
        slowest = slowest.max(began.elapsed());
    }
    println!(
        "AGENT writes={WRITES} total_ms={:.1} max_write_ms={:.1}",
        ms(start.elapsed()),
        ms(slowest)
    );
}

fn agent_in_another_process(session: &Session, target: &str, writer: &str) -> std::process::Child {
    let me = module_path!().split_once("::").unwrap().1;
    std::process::Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            &format!("{me}::an_agent_writing_400_times_in_a_row"),
            "--ignored",
            "--nocapture",
        ])
        .env(DOCS_ENV, session.paths.docs())
        .env(DATA_ENV, session.paths.data())
        .env(TARGET_ENV, target)
        .env(WRITER_ENV, writer)
        .stdout(std::process::Stdio::piped())
        .spawn()
        .unwrap()
}

type Done = Result<(), &'static str>;
type Acted = (Done, Option<Duration>);

fn code<T>(asked: Answer<T>) -> Done {
    asked.map(|_| ()).map_err(|refused| refused.code)
}

fn the_window_acting_while_an_agent_writes(
    writer: &str,
    name: &str,
    mut act: impl FnMut(&Mutex<Session>, &str, usize) -> Acted + Send,
) {
    let (_tmp, mut session) = super::tests::session();
    let mine = super::tests::filed(&mut session, "# Mine\n\nstart\n");
    let theirs = super::tests::filed(&mut session, "# Theirs\n\nstart\n");
    let mut agent = agent_in_another_process(&session, &theirs, writer);
    let session = Mutex::new(session);
    let over = AtomicBool::new(false);

    let (acts, probes) = std::thread::scope(|scope| {
        let acting = scope.spawn(|| {
            let mut done: Vec<(Duration, Option<&'static str>, bool, Option<Duration>)> =
                Vec::new();
            let mut turn = 0;
            while !over.load(Ordering::SeqCst) {
                turn += 1;
                let start = Instant::now();
                let (asked, waited) = act(&session, &mine, turn);
                let took = start.elapsed();
                let overlapped = !over.load(Ordering::SeqCst);
                done.push((took, asked.err(), overlapped, waited));
                std::thread::sleep(Duration::from_millis(50));
            }
            done
        });
        let probing = scope.spawn(|| {
            let mut waits = Vec::new();
            while !over.load(Ordering::SeqCst) {
                let start = Instant::now();
                drop(held(&session));
                waits.push(start.elapsed());
                std::thread::sleep(Duration::from_millis(2));
            }
            waits
        });
        let ending = crate::ending::Ending(&over);
        let output = {
            use std::io::Read;
            let mut out = String::new();
            agent
                .stdout
                .take()
                .unwrap()
                .read_to_string(&mut out)
                .unwrap();
            out
        };
        agent.wait().unwrap();
        drop(ending);
        println!(
            "{}",
            output
                .lines()
                .find(|l| l.starts_with("AGENT"))
                .unwrap_or("AGENT missing")
        );
        (acting.join().unwrap(), probing.join().unwrap())
    });

    let overlapped = acts.iter().filter(|one| one.2).count();
    let ok = acts.iter().filter(|one| one.1.is_none()).count();
    let mut codes = std::collections::BTreeMap::new();
    for code in acts.iter().filter_map(|one| one.1) {
        *codes.entry(code).or_insert(0) += 1;
    }
    let times = sorted(acts.iter().map(|one| one.0).collect());
    let waits = sorted(probes);
    let locked = sorted(acts.iter().filter_map(|one| one.3).collect());
    let locking = match locked.is_empty() {
        true => "lock_wait_ms=n/a".to_string(),
        false => format!(
            "lock_wait_max_ms={:.1} lock_wait_p50_ms={:.1}",
            percentile(&locked, 1.0),
            percentile(&locked, 0.5)
        ),
    };
    let over_100 = waits
        .iter()
        .filter(|one| **one > Duration::from_millis(100))
        .count();
    println!(
        "ACTION [{writer}] {name} n={} overlapping_the_agent={overlapped} ok={ok} refusals={codes:?} max_ms={:.1} p50_ms={:.1} {locking} | PROBE n={} max_ms={:.1} p99_ms={:.1} over_100ms={over_100}",
        acts.len(),
        percentile(&times, 1.0),
        percentile(&times, 0.5),
        waits.len(),
        percentile(&waits, 1.0),
        percentile(&waits, 0.99),
    );
    println!(
        "SLEEP 5ms really lasts {:.2} ms (mean of 200)",
        a_five_millisecond_sleep_really_lasts()
    );
    assert!(
        overlapped > 0,
        "the window never acted while the agent wrote"
    );
}

fn the_window_saving(
    writer: &str,
) -> (
    &'static str,
    impl FnMut(&Mutex<Session>, &str, usize) -> Acted + Send,
) {
    let _ = writer;
    let mut body = "# Mine

start
"
    .to_string();
    (
        "saved",
        move |session: &Mutex<Session>, mine: &str, turn: usize| {
            let since = tisty_core::docs::print_of_text(&body);
            let next = format!(
                "# Mine

edit {turn}
"
            );
            let asked = code(saved(
                session,
                mine.to_string(),
                next.clone(),
                None,
                Some(since),
                None,
            ));
            if asked.is_ok() {
                body = next;
            }
            (asked, None)
        },
    )
}

fn through<T>(
    session: &Mutex<Session>,
    work: impl FnOnce(&mut Session, tisty_core::docs::Alone) -> Answer<T>,
) -> Acted {
    let start = Instant::now();
    let entered = held_alone(session);
    let waited = start.elapsed();
    match entered {
        Ok((mut now, alone)) => (code(work(&mut now, alone)), Some(waited)),
        Err(refused) => (Err(refused.code), Some(waited)),
    }
}

fn every_action_against(writer: &str) {
    let (name, saving) = the_window_saving(writer);
    the_window_acting_while_an_agent_writes(writer, name, saving);
    the_window_acting_while_an_agent_writes(writer, "history_empty", |session, mine, _| {
        through(session, |now, alone| {
            super::super::earlier::emptied(now, &alone, mine)
        })
    });
    the_window_acting_while_an_agent_writes(writer, "brainstorm_filing", |session, mine, turn| {
        through(session, |now, alone| {
            super::super::brainstorming::filing(now, alone, mine, &format!("idea {turn}"), "Idea")
        })
    });
    the_window_acting_while_an_agent_writes(writer, "merge_rewrite", |session, mine, turn| {
        let whole = format!(
            "# Mine

merge {turn}
"
        );
        (
            code(super::super::weaving::weaving(
                session,
                mine.to_string(),
                None,
                &whole,
                true,
                None,
            )),
            None,
        )
    });
    the_window_acting_while_an_agent_writes(writer, "diary_amend", |session, _, turn| {
        through(session, |now, alone| {
            super::super::diary::writing(
                now,
                alone,
                &format!("entry {turn}"),
                jiff::civil::date(2026, 11, 30),
            )
        })
    });
}

#[test]
#[ignore]
fn freeze_of_every_action_against_an_agent_with_big_bodies() {
    every_action_against("big");
}

#[test]
#[ignore]
fn freeze_of_every_action_against_a_writer_holding_the_lock() {
    every_action_against("holding");
}

#[test]
#[ignore]
fn the_window_stays_free_while_an_agent_writes_without_pause() {
    every_action_against("fast");
}
