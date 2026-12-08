use tisty_core::witness;

use super::{CAUSE, Refused};

pub(super) fn hitch(e: tisty_core::Error) -> Refused {
    use tisty_core::Error as E;
    let said = match e {
        E::AlreadyRunning => Some((false, "the door found the store busy")),
        E::Io(_)
        | E::Json(_)
        | E::MalformedEvent { .. }
        | E::TruncatedSegment { .. }
        | E::MissingSegment { .. }
        | E::UnsupportedVersion { .. }
        | E::BehindAPeer { .. }
        | E::NotKeptBefore { .. }
        | E::StoreNotMoved(_)
        | E::ConfigParse(_)
        | E::ConfigWrite(_)
        | E::NoHomeDirectory => Some((true, "the door could not read or write the store")),
        _ => None,
    };
    CAUSE.set(Some(match said {
        Some(_) => super::witnessed::Ended::Failed(e.coded()),
        None => super::witnessed::Ended::Refused(e.coded()),
    }));
    if let Some((broke, said)) = said {
        match broke {
            true => witness::warn(witness::channel::DOOR, said, &e.told()),
            false => witness::note(witness::channel::DOOR, said, &e.told()),
        }
    }
    Refused::Unable(match e {
        tisty_core::Error::AlreadyRunning => {
            "Tisty is being written to right now. Try the same call again.".into()
        }
        tisty_core::Error::UnsupportedVersion { version, .. }
            if version == tisty_core::moving::FENCE_VERSION =>
        {
            "Tisty moved the person's data to a new place while this server was running, and \
             what is left here is the copy from before. Nothing was read or written: restart \
             this server so it finds the new place, and stop."
                .into()
        }
        tisty_core::Error::UnsupportedVersion { device, .. } => {
            let store = match tisty_core::paths::from_the_store() {
                true => {
                    " This Tisty came from the Microsoft Store: if another Tisty installed some \
                     other way runs on this computer, that one wrote it, and the person can \
                     update this one from the Store or keep using the other."
                }
                false => "",
            };
            format!(
                "a newer Tisty updated the person's data, and this one cannot read it: the \
                 machine {device} wrote it.{store} Nothing was read or written: tell the person \
                 to update Tisty on this machine, and stop."
            )
        }
        tisty_core::Error::BehindAPeer { device, .. } => format!(
            "the machine {device} writes with a newer Tisty, so this one writes nothing until it \
             is updated. Nothing was written: tell the person to update Tisty on this machine, \
             and stop."
        ),
        tisty_core::Error::NotKeptBefore { why } => format!(
            "Tisty keeps a copy of the person's tasks and documents before its first write in \
             the new format, and it could not ({why}), so nothing was written. Tell the person, \
             and stop."
        ),
        other => format!("Tisty could not be read or written: {other}"),
    })
}
