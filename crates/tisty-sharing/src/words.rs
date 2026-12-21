use serde::Serialize;
use tisty_core::model::DocId;
use tisty_core::{attach, docs};
use tisty_envelope::travelling::{Places, body_ready, named};

use crate::gathering::{drawn, languages_of, sharable, title_of, unread};
use crate::{Desk, Unshared, remembered};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Words {
    pub title: String,
    pub text: String,
    pub stays: StaysHere,
}

/// What the document has and its words alone do not take along.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StaysHere {
    pub pictures: usize,
    pub files: usize,
    pub pages: usize,
    pub languages: usize,
}

/// A document's own words, ready to leave by a way that is not Folio: held to the same refusals, with what they
/// point at on this machine turned into its words.
pub fn words_alone(desk: &Desk, doc: DocId) -> Result<Words, Unshared> {
    let state = desk.state;
    let kept = sharable(desk, doc, remembered(state))?;
    let body = docs::read(&desk.paths.docs(), &kept.file).map_err(unread)?;
    let names = named(&drawn(&body));
    let ours = |all: &[String]| {
        all.iter()
            .filter(|name| attach::names_an_attachment(name))
            .count()
    };
    let stays = StaysHere {
        pictures: ours(&names.pictures),
        files: ours(&names.files),
        pages: state.pages_read(kept.id, &body).len(),
        languages: languages_of(state, kept).len() - 1,
    };
    let text = body_ready(&body, &Places::default());
    Ok(Words {
        title: title_of(&text).unwrap_or_default(),
        text,
        stays,
    })
}
