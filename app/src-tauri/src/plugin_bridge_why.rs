use tisty_plugin::calls::{Fault, Reason, Refused};
use tisty_plugin::record::Installed;

use crate::Refusal;

// The ones of a hook say what agents.getHook tells already, which asks for the same permissions.
const FOR_ANY: [&str; 7] = [
    "storeNewer",
    "docComing",
    "noSuchDoc",
    "compactionUnjudged",
    "agentHookNotFound",
    "agentHookNoAgent",
    "agentHookChangedSince",
];

fn may_know(record: &Installed, reason: &Reason) -> bool {
    record.came_with_tisty() || FOR_ANY.contains(&reason.code)
}

pub fn told_to(record: &Installed, fault: Fault) -> Fault {
    let Fault { why, data, reason } = fault;
    let reason = reason.filter(|one| may_know(record, one));
    Fault { why, data, reason }
}

pub fn told(refused: Refusal) -> Fault {
    let near = match refused.code {
        "documentTooBig" => return Refused::TooBig.into(),
        "storeNewer" | "writesBehind" => Refused::Behind,
        "docComing" => Refused::Behind,
        "noSuchDoc" => Refused::Missing,
        _ => Refused::Failed,
    };
    because(near, refused)
}

pub fn because(near: Refused, refused: Refusal) -> Fault {
    let Refusal { code, name, .. } = refused;
    Fault::because(near, Reason { code, name })
}

pub fn failed(error: tisty_core::Error) -> Fault {
    told(error.into())
}

/// Another program holds what had to be read: nothing was done yet, and the next try may find it free.
pub fn unread(error: tisty_core::Error) -> Fault {
    match error.held_open() {
        true => because(Refused::Busy, Refusal::of("documentHeldOpen")),
        false => failed(error),
    }
}
