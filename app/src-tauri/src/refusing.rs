use tisty_core::witness::{self, Fact, channel};

use crate::{native, update};

/// A refusal the person could not have caused by asking for something ordinary: it says the store
/// and the window disagree, and that is worth a line in a log somebody will send us.
const TELLS_OF_TROUBLE: &[&str] = &[
    "noSuchDoc",
    "noSuchTask",
    "deleteRefused",
    "storeNewer",
    "otherStore",
    "restoredApart",
    "wouldReset",
    "syncLater",
    "settingsUnreadable",
    "saveLate",
];

pub const RELEASES: &str = "https://github.com/rgdevment/Tisty/releases/latest";

/// The releases page hands a copy kept by the Store an installer that would settle beside the
/// package instead of replacing it, and leave the person with two Tistys.
const IN_THE_STORE: &str = "https://apps.microsoft.com/detail/9PGVWXD8X93N";

#[derive(Debug, Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Refusal {
    pub code: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub print: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub landed: Option<u64>,
}

pub fn where_it_comes_from() -> &'static str {
    match update::route().route {
        update::Route::Store => IN_THE_STORE,
        _ => RELEASES,
    }
}

pub fn page(lang: &str) -> String {
    format!("index.html?locale={lang}")
}

pub fn light_page(lang: &str) -> String {
    format!("viewer/index.html?locale={lang}")
}

pub struct Behind<'a> {
    pub lang: &'a str,
    pub itself: bool,
    pub written_by: &'a str,
    pub from_the_store: bool,
}

pub fn behind_words(behind: Behind) -> (String, &'static str, &'static str) {
    let said = |key| native::text(behind.lang, key);
    let mut told = said("behindSaid").to_string();
    if !behind.written_by.is_empty() {
        told.push_str(&native::with(
            behind.lang,
            "behindBy",
            &[("name", behind.written_by)],
        ));
        if behind.from_the_store {
            // The sync guard turns a newer history from another computer away before it lands here.
            told.push_str(said("behindStore"));
        }
    }
    if !behind.itself {
        told.push_str(said("behindHow"));
    }
    (told, said("behindYes"), said("behindNo"))
}

pub fn takes_itself_there() -> bool {
    update::self_installs(update::route().route) && !update::from_a_mount()
}

pub fn damaged_words(lang: &str) -> String {
    native::text(lang, "damaged").to_string()
}

pub fn still_writing_words(lang: &str) -> String {
    native::text(lang, "stillWriting").to_string()
}

pub fn not_moved_words(lang: &str, why: &str) -> String {
    format!("{}{why}", native::text(lang, "notMoved"))
}

pub fn behind_here(written_by: &str) -> (String, &'static str, &'static str) {
    behind_words(Behind {
        lang: native::own_lang(),
        itself: takes_itself_there(),
        written_by,
        from_the_store: tisty_core::paths::from_the_store(),
    })
}

pub fn blamed(channel: &'static str, said: &'static str, error: tisty_core::Error) -> Refusal {
    witness::error(channel, said, &error.told());
    match error {
        tisty_core::Error::UnsupportedVersion { .. } => Refusal::of("storeNewer"),
        tisty_core::Error::BehindAPeer { device, .. } => Refusal::about("writesBehind", device),
        tisty_core::Error::NotKeptBefore { why } => Refusal::about("notKeptBefore", why),
        other => Refusal::about("internalNamed", other.to_string()),
    }
}

/// What a caller words its own way still says plainly that this machine is behind another.
pub fn or_behind(error: &tisty_core::Error, otherwise: Refusal) -> Refusal {
    match error {
        tisty_core::Error::BehindAPeer { device, .. } => {
            Refusal::about("writesBehind", device.clone())
        }
        _ => otherwise,
    }
}

impl Refusal {
    pub fn of(code: &'static str) -> Self {
        Self::told(code, None)
    }

    pub fn about(code: &'static str, name: impl Into<String>) -> Self {
        Self::told(code, Some(name.into()))
    }

    /// The name is left out on purpose: it carries what the person wrote, and this file is meant
    /// to be shared.
    pub fn told(code: &'static str, name: Option<String>) -> Self {
        let facts = [("code", Fact::Code(code))];
        if TELLS_OF_TROUBLE.contains(&code) {
            witness::warn(channel::WINDOW, "the window was refused", &facts);
        } else {
            witness::trace(channel::WINDOW, "the window was refused", &facts);
        }
        Self {
            code,
            name,
            print: None,
            landed: None,
        }
    }

    pub fn with_print(self, print: String) -> Self {
        Self {
            print: Some(print),
            ..self
        }
    }

    pub fn with_landed(self, landed: Option<u64>) -> Self {
        Self { landed, ..self }
    }
}

const REFUSALS: &[&str] = &[
    "untitled",
    "ideaTooLong",
    "noSuchList",
    "ambiguousList",
    "badTag",
    "notATaskId",
    "notAListId",
    "notADate",
    "notAPriority",
    "notACadence",
    "pastDeadline",
    "pastReminder",
    "cannotRead",
    "cannotOpen",
    "cannotWrite",
    "attachmentTooBig",
    "noRemote",
    "syncLater",
    "syncLaterToLeave",
    "settingsUnreadable",
    "noMeetingPlace",
    "syncUnreadable",
    "syncRefused",
    "syncBroke",
    "syncFailed",
    "syncStuckDoc",
    "syncStuckHistory",
    "cloudEmptied",
    "cloudFull",
    "cloudLost",
    "cloudElsewhere",
    "wouldMerge",
    "remoteInsideStore",
    "otherStore",
    "restoreFailed",
    "stillCarrying",
    "sandboxCannotMerge",
    "noSuchDoc",
    "goneDoc",
    "folderAway",
    "folderAwayHolds",
    "folderIsAway",
    "goneWithTask",
    "notWithTask",
    "notAParcel",
    "parcelNewer",
    "parcelLocked",
    "wrongNumber",
    "parcelTorn",
    "parcelAsksIfMine",
    "noRoom",
    "nothingToCarry",
    "stillPacking",
    "aliasTooLong",
    "nameTooLong",
    "nameUnfit",
    "tooBig",
    "noSuchIcon",
    "noSuchColour",
    "noSuchFolder",
    "manyLists",
    "internal",
    "internalNamed",
    "saveStuck",
    "saveLate",
    "documentHeldOpen",
    "draftUnkept",
];

pub(crate) fn refusal_code(said: &str) -> Option<&'static str> {
    REFUSALS.iter().copied().find(|one| *one == said)
}

#[cfg(test)]
#[path = "refusing_test.rs"]
mod tests;
