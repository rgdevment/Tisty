use std::io::Write;
use std::process::ExitCode;
use std::time::Duration;

use tisty_core::Paths;
use tisty_core::agents::{self, Event, HookYes, Ledger, hook_run};
use tisty_core::witness::{self, Fact, channel};

use crate::hook::Settings;
use crate::hook::marks::Session;
use crate::hook::said::{Client, Heard};

const BEFORE_TOOL: &str = "before-tool";
const STOP: &str = "stop";
const CURSOR: &str = "cursor";
const CLAUDE_CODE: &str = "claude-code";
const REASON_AT_MOST: usize = 2_000;
const WSL: &str = "--wsl";

struct Asked {
    name: String,
    agent: String,
    distro: Option<String>,
}

struct Teller<'a> {
    paths: &'a Paths,
    asked: &'a Asked,
    heard: &'a Heard,
}

impl Teller<'_> {
    fn failed(&self, what: &str, why: &'static str, detail: Option<(&'static str, Fact)>) {
        told(&self.asked.name, what);
        let session = self.heard.session();
        let key = format!("noted-{}-{why}", self.asked.name);
        if !session.is_empty() && !Session::of(self.paths.cache(), session).claim(&key) {
            return;
        }
        let mut facts = vec![
            ("hook", Fact::Id(self.asked.name.clone())),
            ("agent", Fact::Id(self.asked.agent.clone())),
            ("why", Fact::Code(why)),
        ];
        if let Some(distro) = &self.asked.distro {
            facts.push(("distro", Fact::Id(distro.clone())));
        }
        facts.extend(detail);
        witness::warn(
            channel::HOOK,
            "a hook of the person's did not run as written",
            &facts,
        );
    }
}

pub fn run(args: &[String]) -> ExitCode {
    let Some(asked) = asked(args) else {
        return ExitCode::SUCCESS;
    };
    let heard = crate::hook::heard();
    if let Some(said) = answered(&asked, heard) {
        let mut out = std::io::stdout().lock();
        let _ = out.write_all(said.as_bytes());
        let _ = out.flush();
    }
    ExitCode::SUCCESS
}

fn asked(args: &[String]) -> Option<Asked> {
    let (named, distro) = match args {
        [named @ .., wsl_flag, distro] if args.len() == 6 && wsl_flag == WSL => {
            (named, Some(distro.clone()))
        }
        named => (named, None),
    };
    match named {
        [name_flag, name, agent_flag, agent]
            if name_flag == "--name" && agent_flag == "--agent" =>
        {
            Some(Asked {
                name: name.clone(),
                agent: agent.clone(),
                distro,
            })
        }
        _ => None,
    }
}

fn ledger_of(paths: &Paths, here: &str, distro: Option<&str>) -> Option<Ledger> {
    match distro {
        None => Ledger::mine(paths.data(), here),
        Some(id) => Ledger::of_distro(paths.data(), here, id),
    }
}

fn answered(asked: &Asked, heard: Vec<u8>) -> Option<String> {
    let (name, agent) = (asked.name.as_str(), asked.agent.as_str());
    let Ok(paths) = Paths::resolve() else {
        told(
            name,
            "could not find this account's home folder, so it did not run",
        );
        return None;
    };
    witness::opens(&paths, witness::mark::HOOK);
    witness::catches(channel::HOOK);
    if !Settings::of(&paths).door_open() {
        return None;
    }
    let listened = Heard::read(&heard);
    let teller = Teller {
        paths: &paths,
        asked,
        heard: &listened,
    };
    let here = tisty_core::machine::here()?;
    let Some(ledger) = ledger_of(&paths, &here, asked.distro.as_deref()) else {
        if asked.distro.is_some() {
            teller.failed(
                "names a WSL distro Tisty cannot read, so it did not run",
                "distro-unread",
                None,
            );
        }
        return None;
    };
    let reach = ledger.reach().filter(|_| asked.distro.is_some());
    let Some((_, yes)) = ledger
        .hook_named(name)
        .filter(|_| asked.distro.is_none() || reach.is_some())
    else {
        teller.failed(
            "is not registered on this computer, so it did not run",
            "unregistered",
            None,
        );
        return None;
    };
    let client = speaker(agent, &listened, yes)?.hosted(&listened, crate::hook::set);
    let Some(script) = agents::script_kept(&ledger.scripts(paths.data()), yes) else {
        teller.failed(
            "changed since you registered it, so it did not run: register it again in Tisty",
            "changed",
            None,
        );
        return None;
    };
    let folder = reach.map(agents::Reach::folder);
    let scratch = match reach {
        Some(reach) => reach.scratch(),
        None => paths.cache().join("hooks"),
    };
    let ran = hook_run::run(hook_run::Asked {
        name,
        script: &script,
        scratch: &scratch,
        heard,
        event: &yes.event,
        agent,
        timeout: Duration::from_secs(u64::from(yes.timeout)),
        linux: reach
            .zip(folder.as_deref())
            .map(|(reach, folder)| hook_run::Linux {
                distro: &reach.name,
                folder,
            }),
    });
    match ran {
        Ok(ran) if ran.timed_out => {
            teller.failed(
                &format!("did not finish within {} s, so it was stopped", yes.timeout),
                "timed-out",
                Some((
                    "seconds",
                    Fact::Count(usize::try_from(yes.timeout).unwrap_or(usize::MAX)),
                )),
            );
            late(client, &yes.event, name, yes.timeout)
                .filter(|_| first_late(&paths, &listened, name))
        }
        Ok(ran) if ran.blocks() && yes.event == BEFORE_TOOL => Some(client.denied(&reason(
            &ran.said,
            &format!("The hook {name} stopped this call."),
        ))),
        Ok(ran) if yes.event == STOP => turn_ended(client, &paths, &listened, name, &ran),
        Ok(_) => None,
        Err(hook_run::NotRun::NoInterpreter(ext)) => {
            let place = match reach {
                Some(reach) => format!("in {}", reach.name),
                None => "on this computer".to_string(),
            };
            teller.failed(
                &format!("found nothing {place} to run a .{ext} script"),
                "no-interpreter",
                Some(("script", Fact::Word(ext))),
            );
            None
        }
        Err(hook_run::NotRun::Io(why)) => {
            teller.failed(
                &format!("could not start: {why}"),
                "not-started",
                Some(("error", Fact::Why(why))),
            );
            None
        }
    }
}

// A yes to `copilot@work` lets Copilot run it: the entry sits only in `~/.copilot-work`, and says `--agent copilot`.
fn said_yes(yes: &HookYes, agent: &str) -> bool {
    yes.agents
        .iter()
        .any(|one| one == agent || one.split_once('@').is_some_and(|(base, _)| base == agent))
}

// Cursor runs Claude Code's hooks too: there the hook answers as Cursor, and only once.
fn speaker(agent: &str, heard: &Heard, yes: &HookYes) -> Option<Client> {
    if !said_yes(yes, agent) {
        return None;
    }
    if agent == CLAUDE_CODE && heard.in_cursor() {
        let also_cursor = yes.agents.iter().any(|one| one == CURSOR);
        return (!also_cursor).then_some(Client::Cursor);
    }
    Client::named(agent)
}

fn reason(said: &str, silent: &str) -> String {
    let said: String = said.chars().take(REASON_AT_MOST).collect();
    match said.trim().is_empty() {
        true => silent.to_string(),
        false => said,
    }
}

fn turn_ended(
    client: Client,
    paths: &Paths,
    heard: &Heard,
    name: &str,
    ran: &hook_run::Ran,
) -> Option<String> {
    if !ran.blocks() {
        if let Some((session, key)) = handed_marker(paths, heard, name) {
            session.release(&key);
        }
        return None;
    }
    hands_back(paths, heard, name).then(|| {
        client.handed_back(&reason(
            &ran.said,
            &format!("The hook {name} handed this turn back."),
        ))
    })
}

fn handed_marker(paths: &Paths, heard: &Heard, name: &str) -> Option<(Session, String)> {
    let unasked = heard.stop_active().is_none() && !heard.session().is_empty();
    unasked.then(|| {
        (
            Session::of(paths.cache(), heard.session()),
            format!("handed-{name}"),
        )
    })
}

fn hands_back(paths: &Paths, heard: &Heard, name: &str) -> bool {
    if let Some(again) = heard.stop_active() {
        return !again;
    }
    let Some((session, key)) = handed_marker(paths, heard, name) else {
        return false;
    };
    if session.claim(&key) {
        return true;
    }
    session.release(&key);
    false
}

fn late(client: Client, event: &str, name: &str, seconds: u32) -> Option<String> {
    let stopped = format!(
        "The hook {name} did not finish within {seconds} s and was stopped. Tell the person it is too slow or stuck."
    );
    match Event::read(event)? {
        Event::BeforeTool => client.let_through(&format!(
            "The hook {name} did not answer within {seconds} s and Tisty let this call through unchecked. Tell the person the hook is too slow or stuck."
        )),
        Event::AfterTool => client.after_shell(&stopped),
        Event::Start => Some(client.started(&stopped)),
        Event::Prompt | Event::Stop => None,
    }
}

fn first_late(paths: &Paths, heard: &Heard, name: &str) -> bool {
    if heard.session().is_empty() {
        return true;
    }
    let session = Session::of(paths.cache(), heard.session());
    let key = format!("late-{name}");
    session.claim(&key) || !session.claimed(&key)
}

fn told(name: &str, what: &str) {
    eprintln!("Tisty: the hook {name} {what}.");
}

#[cfg(test)]
#[path = "run_hook_test.rs"]
mod tests;
