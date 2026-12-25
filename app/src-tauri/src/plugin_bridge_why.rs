use tisty_plugin::calls::{Fault, Reason, Refused};

use crate::Refusal;

// Their name is what the plugin asked for or read, where an assistant keeps its rule, or how much Tisty takes. Any other
// may be a path, a computer or a title.
const NAMING_NOTHING_NEW: [&str; 11] = [
    "docComing",
    "noSuchDoc",
    "documentMoved",
    "documentTooLong",
    "ideaTooLong",
    "agentHookNotFound",
    "agentRuleCopied",
    "agentBringFirst",
    "agentSkillTaken",
    "wslUnread",
    "wslHome",
];

/// The same to every plugin, whoever made it: why it was refused, unless that would name what it does not reach.
pub fn told_out(fault: Fault) -> Fault {
    let Fault { why, data, reason } = fault;
    let reason = reason.filter(|one| one.name.is_none() || NAMING_NOTHING_NEW.contains(&one.code));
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
