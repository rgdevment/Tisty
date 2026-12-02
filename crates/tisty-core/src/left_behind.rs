use std::path::Path;

use crate::i18n;
use crate::moved::Word;

/// A note for whoever opens a folder this machine stopped syncing.
pub const NOTICE: &str = "README - Tisty.txt";
const HEAD: &str = "Tisty · README";

/// Never written over a file of the same name that Tisty did not write.
pub fn left_notice(place: &Path, said: &str) {
    let Some(word) = crate::moved::read(said) else {
        return;
    };
    let at = place.join(NOTICE);
    if at.exists() && !ours(&at) {
        return;
    }
    if let Err(why) = crate::store::write_atomic(&at, noticed(&word).as_bytes()) {
        crate::witness::note(
            crate::witness::channel::SYNC,
            "the note for the folder left behind could not be written",
            &[("why", crate::witness::Fact::Why(why.to_string()))],
        );
    }
}

/// Only Tisty's own note goes, once a machine syncs in the place again.
pub fn notice_gone(place: &Path) {
    let at = place.join(NOTICE);
    if ours(&at) {
        let _ = std::fs::remove_file(at);
    }
}

fn ours(at: &Path) -> bool {
    std::fs::read_to_string(at).is_ok_and(|there| there.starts_with(HEAD))
}

pub fn noticed(word: &Word) -> String {
    noticed_in(word, &crate::model::spoken(None))
}

/// The language this computer speaks goes first; the other follows for whoever opens it elsewhere.
pub fn noticed_in(word: &Word, spoken: &str) -> String {
    let name = crate::config::nicknamed(&word.by);
    let date = i64::try_from(word.at)
        .ok()
        .and_then(|at| jiff::Timestamp::from_second(at).ok())
        .map(|at| {
            at.to_zoned_datetime(jiff::tz::TimeZone::system())
                .date()
                .to_string()
        })
        .unwrap_or_default();
    let said_in = |lang: &str| {
        let place = match crate::config::bound(&word.to) {
            crate::config::Bound::Cloud { provider, email } => {
                let whose = match email.is_empty() {
                    true => String::new(),
                    false => i18n::t_with(lang, "core.leftBehind.whose", &[("email", email)]),
                };
                let shown = crate::config::shown_of(provider);
                i18n::t_with(
                    lang,
                    "core.leftBehind.inCloud",
                    &[("service", shown), ("whose", whose.as_str())],
                )
            }
            crate::config::Bound::Folder(folder) => {
                i18n::t_with(lang, "core.leftBehind.inFolder", &[("folder", folder)])
            }
            crate::config::Bound::Alone => i18n::t(lang, "core.leftBehind.alone").to_string(),
        };
        format!(
            "{}
{}
{}
{}
",
            i18n::t_with(
                lang,
                "core.leftBehind.stopped",
                &[("name", name.as_str()), ("date", date.as_str())]
            ),
            i18n::t_with(lang, "core.leftBehind.nowAt", &[("where", place.as_str())]),
            i18n::t(lang, "core.leftBehind.stale"),
            i18n::t(lang, "core.leftBehind.back"),
        )
    };
    let first = i18n::lang_of(spoken);
    let mut told: Vec<String> = Vec::new();
    for said in std::iter::once(first)
        .chain(i18n::languages().filter(|one| *one != first))
        .map(said_in)
    {
        if !told.contains(&said) {
            told.push(said);
        }
    }
    format!(
        "{HEAD}

{}",
        told.join(
            "
"
        )
    )
}

#[cfg(test)]
#[path = "left_behind_test.rs"]
mod tests;
