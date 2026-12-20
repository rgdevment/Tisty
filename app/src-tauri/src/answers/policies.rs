use std::sync::Mutex;

use jiff::Timestamp;
use serde::Serialize;
use tisty_core::Op;
use tisty_core::api::documents::policy::asks::{self, Asking, Reach, Step};
use tisty_core::api::documents::policy::{self, Agents, Declared, Word};

use crate::{Answer, Refusal, Session, held};

#[derive(Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DiaryPolicy {
    pub agents: &'static str,
    pub asks_from: Option<String>,
    pub behind: Vec<String>,
    pub asks: Vec<AskCard>,
}

#[derive(Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AskCard {
    pub id: String,
    pub doc: String,
    pub by: String,
    pub at: String,
    pub answer: Option<&'static str>,
}

fn said(agents: Agents) -> &'static str {
    match agents {
        Agents::Closed => "closed",
        Agents::Ask => "ask",
        Agents::Open => "open",
    }
}

fn answered(answer: Option<asks::Answer>) -> Option<&'static str> {
    answer.map(|one| match (one.yes, one.reach) {
        (false, _) => "no",
        (true, Reach::Once) => "once",
        (true, Reach::Always) => "always",
    })
}

fn still_the_persons(one: &asks::Asked) -> bool {
    one.answer.is_none() || one.lets_in()
}

fn asks_of(session: &Session) -> Vec<AskCard> {
    let state = &session.state;
    state
        .asks
        .asked
        .iter()
        .filter(|(_, one)| still_the_persons(one))
        .map(|(id, one)| AskCard {
            id: id.to_string(),
            doc: state
                .docs
                .get(&one.doc)
                .map(|kept| kept.title.clone().unwrap_or_else(|| kept.file.clone()))
                .unwrap_or_default(),
            by: state.called(&one.by),
            at: one.at.to_string(),
            answer: answered(one.answer),
        })
        .collect()
}

pub(super) fn behind(session: &Session) -> Vec<String> {
    let state = &session.state;
    policy::held_by(state, &session.config.device_id)
        .iter()
        .map(|device| state.called(device))
        .collect()
}

// A word on a policy dated before its cut decides nothing, now or later, so none is written.
pub(super) fn may_choose(session: &Session, now: Timestamp) -> Answer<()> {
    if now < policy::POLICY_FROM {
        return Err(Refusal::about(
            "policyNotYet",
            policy::POLICY_FROM.strftime("%Y-%m-%d").to_string(),
        ));
    }
    let behind = behind(session);
    if !behind.is_empty() {
        let named: Vec<String> = behind.iter().map(|one| format!("«{one}»")).collect();
        return Err(Refusal::about("policyBehind", named.join(", ")));
    }
    Ok(())
}

pub(crate) fn read(session: &Session, now: Timestamp) -> DiaryPolicy {
    let state = &session.state;
    DiaryPolicy {
        agents: said(policy::of(state, policy::DIARY).agents),
        asks_from: (now < policy::POLICY_FROM).then(|| policy::POLICY_FROM.to_string()),
        behind: behind(session),
        asks: asks_of(session),
    }
}

pub(crate) fn set(session: &mut Session, agents: &str, now: Timestamp) -> Answer<()> {
    let was = policy::of(&session.state, policy::DIARY).agents;
    let wanted = match agents {
        "closed" => Agents::Closed,
        "ask" => Agents::Ask,
        "open" => Agents::Open,
        _ => return Err(Refusal::of("invalid")),
    };
    if was == wanted {
        return Ok(());
    }
    if wanted != Agents::Ask {
        session.commit(Op::DiaryAgents {
            open: wanted == Agents::Open,
        })?;
        return Ok(());
    }
    may_choose(session, now)?;
    let mut ops = Vec::new();
    if session.state.diary_open {
        ops.push(Op::DiaryAgents { open: false });
    }
    ops.push(Op::DocPolicy(Declared {
        kind: policy::DIARY.into(),
        d: Word::from(serde_json::json!({ "agents": "ask" })),
    }));
    session.commit_all(ops)?;
    Ok(())
}

pub(crate) fn answer(session: &mut Session, id: &str, said: &str) -> Answer<()> {
    let id: ulid::Ulid = id.parse().map_err(|_| Refusal::of("invalid"))?;
    let Some(asked) = session.state.asks.asked.get(&id) else {
        return Err(Refusal::of("askGone"));
    };
    let answer = match said {
        "once" => asks::Answer {
            yes: true,
            reach: Reach::Once,
        },
        "always" => asks::Answer {
            yes: true,
            reach: Reach::Always,
        },
        "no" => asks::Answer {
            yes: false,
            reach: Reach::Always,
        },
        _ => return Err(Refusal::of("invalid")),
    };
    let opens_nothing = asked.spent && answer.yes && answer.reach == Reach::Once;
    if opens_nothing {
        return Err(Refusal::of("askGone"));
    }
    if asked.answer == Some(answer) {
        return Ok(());
    }
    session.commit(Op::DocAsk(Asking {
        id,
        d: Step::Answer(answer),
    }))?;
    Ok(())
}

#[tauri::command(async)]
pub fn diary_policy(session: tauri::State<'_, Mutex<Session>>) -> DiaryPolicy {
    read(&held(&session), Timestamp::now())
}

#[tauri::command(async)]
pub fn diary_policy_set(
    session: tauri::State<'_, Mutex<Session>>,
    agents: String,
) -> Answer<DiaryPolicy> {
    let mut session = held(&session);
    let now = Timestamp::now();
    set(&mut session, &agents, now)?;
    Ok(read(&session, now))
}

#[tauri::command(async)]
pub fn doc_ask_answer(
    session: tauri::State<'_, Mutex<Session>>,
    id: String,
    answer: String,
) -> Answer<DiaryPolicy> {
    let mut session = held(&session);
    self::answer(&mut session, &id, &answer)?;
    Ok(read(&session, Timestamp::now()))
}

#[cfg(test)]
#[path = "policies_test.rs"]
mod tests;
