use tisty_plugin::calls::{Fault, Reason, Refused};
use tisty_plugin::record::Installed;

use crate::Refusal;

const FOR_ANY: [&str; 3] = ["storeNewer", "docComing", "noSuchDoc"];

fn may_know(record: &Installed, reason: &Reason) -> bool {
    record.is_official() || FOR_ANY.contains(&reason.code)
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
