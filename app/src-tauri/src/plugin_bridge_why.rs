use tisty_plugin::calls::{Refused, Why};
use tisty_plugin::record::Installed;

use crate::Refusal;

const FOR_ANY: [&str; 3] = ["storeNewer", "docComing", "noSuchDoc"];

pub fn may_know(record: &Installed, why: &Why) -> bool {
    record.is_official() || FOR_ANY.contains(&why.code)
}

pub fn told(refused: Refusal) -> Refused {
    let near = match refused.code {
        "documentTooBig" => return Refused::TooBig,
        "storeNewer" | "writesBehind" => &Refused::Behind,
        "docComing" | "noSuchDoc" => &Refused::Missing,
        _ => &Refused::Failed,
    };
    let Refusal { code, name, .. } = refused;
    Refused::Told(near, Why { code, name })
}

pub fn failed(error: tisty_core::Error) -> Refused {
    told(error.into())
}
