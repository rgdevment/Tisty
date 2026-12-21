use std::path::PathBuf;

use tisty_core::Op;
use tisty_core::api::documents::untouched::{GUIDE_HUE, GUIDE_ICON};
use tisty_core::model::DocId;

use super::settings::{
    ATTACHED, GUIDE_COVER, GUIDE_EN, GUIDE_ES, GUIDE_PAGES_EN, GUIDE_PAGES_ES, WRITTEN_BY,
};
use crate::{Answer, Refusal, Session};
use tisty_core::api::documents::attach;
use tisty_core::api::documents::docs;
use tisty_core::api::documents::guide_seal;
use tisty_core::api::documents::untouched;
use tisty_core::api::links::refs;

/// One language the guide ships in: its cover, and its pages behind the markers the cover names them by.
pub struct Spoken {
    pub tongue: &'static str,
    pub told: &'static str,
    pub leaves: &'static [(&'static str, &'static str)],
}

pub const SPOKEN: [Spoken; 2] = [
    Spoken {
        tongue: "es",
        told: GUIDE_ES,
        leaves: GUIDE_PAGES_ES,
    },
    Spoken {
        tongue: "en",
        told: GUIDE_EN,
        leaves: GUIDE_PAGES_EN,
    },
];

pub fn spoken_in(tongue: &str) -> &'static Spoken {
    SPOKEN
        .iter()
        .find(|one| one.tongue == tongue)
        .unwrap_or(&SPOKEN[1])
}

/// What writing the guide needs, taken while the session is held, so the files are written without holding it.
pub struct Sowing {
    docs: PathBuf,
    apart: PathBuf,
    data: PathBuf,
    names: Vec<String>,
    spoken: Vec<&'static Spoken>,
    sources: Vec<Option<PathBuf>>,
    by: String,
    place: Place,
}

/// A new folder, or the folder of a guide already here to stand beside it.
pub enum Place {
    Fresh(String),
    Beside { folder: ulid::Ulid, beside: DocId },
}

/// The guide written apart, not yet in the documents nor told to the store.
pub struct Written {
    told_of: Vec<Op>,
    languages: Vec<Language>,
}

struct Language {
    cover: (String, String),
    pages: Vec<(String, String)>,
}

/// The guide in every language it ships in, held as one, the person's own first and answered.
#[cfg(test)]
pub fn sown(
    session: &mut Session,
    first: &str,
    called: &str,
    by: &str,
    from: impl Fn(&str) -> Option<PathBuf>,
) -> Answer<docs::Doc> {
    let sowing = sowing(session, first, by, &from, Place::Fresh(called.to_string()))?;
    let wrote = written(&sowing)?;
    landed(session, sowing, wrote)
}

/// Taken while the session is held: every name the guide will use is spent, and kept as the mark of a guide on its
/// way, so a closing cut short leaves only what `left_behind` can name.
pub fn sowing(
    session: &mut Session,
    first: &str,
    by: &str,
    from: &impl Fn(&str) -> Option<PathBuf>,
    place: Place,
) -> Answer<Sowing> {
    let mut spoken: Vec<&'static Spoken> = SPOKEN.iter().collect();
    if let Place::Beside { .. } = place {
        spoken.retain(|one| one.tongue == first);
    }
    spoken.sort_by_key(|one| one.tongue != first);
    if spoken.is_empty() {
        return Err(Refusal::of("noSuchDoc"));
    }
    let docs = session.paths.docs();
    let count = spoken.iter().map(|one| 1 + one.leaves.len() as u64).sum();
    let names = docs::reserve_names(&docs, session.store.device(), count)
        .map_err(|e| crate::or_behind(&e, Refusal::about("cannotWrite", e.to_string())))?;
    let marked = names.clone();
    session.keep(|c| c.guide_sowing = Some(marked))?;
    Ok(Sowing {
        sources: spoken.iter().map(|one| from(one.tongue)).collect(),
        apart: apart(session),
        data: session.paths.data().to_path_buf(),
        docs,
        names,
        spoken,
        by: by.to_string(),
        place,
    })
}

fn apart(session: &Session) -> PathBuf {
    session.paths.data().join(docs::SOWN_APART)
}

/// What a guide cut short left: the folder it was written in, and any of its names brought in and never told to the
/// store, which would otherwise stand beside a second guide. The mark stays until the guide is found or written.
pub fn left_behind(session: &mut Session) -> Answer<()> {
    let Some(names) = session.config.guide_sowing.clone() else {
        return Ok(());
    };
    // Read again first: a name another door wrote down meanwhile is theirs, never left behind.
    session.reload()?;
    let _ = std::fs::remove_dir_all(apart(session));
    let docs = session.paths.docs();
    for name in &names {
        if !session.state.docs.values().any(|one| one.file == *name)
            && let Ok(at) = docs::resolve(&docs, name)
        {
            let _ = std::fs::remove_file(at);
        }
    }
    Ok(())
}

/// Written apart with nothing held, each page once and already naming the others.
pub fn written(sowing: &Sowing) -> Answer<Written> {
    let cannot =
        |e: tisty_core::Error| crate::or_behind(&e, Refusal::about("cannotWrite", e.to_string()));
    let _ = std::fs::remove_dir_all(&sowing.apart);
    let (told_of, named) = pictured(&sowing.data, &sowing.spoken, &sowing.sources)?;
    let mut names = sowing.names.iter().cloned();
    let mut languages = Vec::new();
    for (one, shots) in sowing.spoken.iter().zip(&named) {
        let mut take = || names.next().ok_or_else(|| Refusal::of("cannotWrite"));
        let cover = take()?;
        let pages = one
            .leaves
            .iter()
            .map(|_| take())
            .collect::<Answer<Vec<_>>>()?;
        let known: Vec<(String, String)> = one
            .leaves
            .iter()
            .zip(&pages)
            .map(|((marker, _), file)| (format!("]({marker})"), format!("]({}{file})", refs::DOC)))
            .chain([(
                format!("]({GUIDE_COVER})"),
                format!("]({}{cover})", refs::DOC),
            )])
            .collect();
        let named = |text: &str| {
            known
                .iter()
                .fold(pointed(text, shots), |text, (marker, doc)| {
                    text.replace(marker, doc)
                })
        };
        let mut said = Vec::new();
        for ((_, leaf), file) in one.leaves.iter().zip(pages) {
            let body = named(leaf);
            docs::write_apart(&sowing.apart, &file, &body).map_err(cannot)?;
            said.push((file, body));
        }
        let body = named(one.told);
        docs::write_apart(&sowing.apart, &cover, &body).map_err(cannot)?;
        languages.push(Language {
            cover: (cover, body),
            pages: said,
        });
    }
    Ok(Written { told_of, languages })
}

/// Brought in and told to the store in one write, with the session held again; the mark goes with the guide it
/// stood for.
pub fn landed(session: &mut Session, sowing: Sowing, wrote: Written) -> Answer<docs::Doc> {
    let Written {
        told_of: mut ops,
        languages,
    } = wrote;
    let (folder, beside) = match &sowing.place {
        Place::Fresh(called) => {
            let folder = ulid::Ulid::generate();
            let order = tisty_core::order::last_of(
                session
                    .state
                    .under(None)
                    .iter()
                    .map(|one| one.order.as_str()),
            );
            ops.push(Op::FolderAdd {
                id: folder,
                d: tisty_core::event::FolderAdd {
                    name: called.clone(),
                    order,
                    parent: None,
                    icon: Some(GUIDE_ICON.to_string()),
                    color: Some(GUIDE_HUE.to_string()),
                    computer: None,
                },
            });
            (folder, None)
        }
        Place::Beside { folder, beside } => (*folder, Some(*beside)),
    };
    let added =
        |file: &str, body: &str, order: String, page_of: Option<DocId>, id: DocId| Op::DocAdd {
            id,
            d: tisty_core::event::DocAdd {
                guest: true,
                sown: true,
                by: Some(sowing.by.clone()),
                file: file.to_string(),
                order,
                said: Some(tisty_core::event::Said::of(body)),
                folder: Some(folder),
                page_of,
                ..Default::default()
            },
        };
    let mut sorted = tisty_core::order::last_of(
        session
            .state
            .docs
            .values()
            .filter(|one| one.folder == Some(folder))
            .map(|one| one.order.as_str()),
    );
    let mut covers: Vec<DocId> = Vec::new();
    for language in &languages {
        let cover = ulid::Ulid::generate();
        let (file, body) = &language.cover;
        ops.push(added(file, body, sorted.clone(), None, cover));
        sorted = tisty_core::order::after(&sorted);
        let mut order = tisty_core::order::first();
        for (page, leaf) in &language.pages {
            ops.push(added(
                page,
                leaf,
                order.clone(),
                Some(cover),
                ulid::Ulid::generate(),
            ));
            order = tisty_core::order::after(&order);
        }
        covers.push(cover);
    }
    let Some(&anchor) = covers.first() else {
        return Err(Refusal::of("noSuchDoc"));
    };
    if beside.is_none() {
        ops.extend(covers[1..].iter().map(|id| Op::DocTongue {
            id: *id,
            d: tisty_core::event::Tongue { of: Some(anchor) },
        }));
    }
    let mut brought = Vec::new();
    let told =
        brought_in(&sowing, &languages, &mut brought).and_then(|()| Ok(session.commit_all(ops)?));
    if let Err(why) = told {
        // Only what this sowing brought in is taken back out, so nothing stands there that the store never heard of;
        // the mark stays for the next start.
        for name in &brought {
            if let Ok(at) = docs::resolve(&sowing.docs, name) {
                let _ = std::fs::remove_file(at);
            }
        }
        return Err(why);
    }
    let _ = std::fs::remove_dir_all(&sowing.apart);
    if let Some(beside) = beside {
        let joined = session.state.joining(anchor, beside);
        session.commit_all(joined)?;
    }
    let (file, body) = &languages[0].cover;
    let written = file.clone();
    session.keep(|c| {
        c.guide = Some(written);
        c.guide_sowing = None;
    })?;
    Ok(docs::Doc {
        id: file.clone(),
        title: docs::titled(body),
    })
}

fn brought_in(sowing: &Sowing, languages: &[Language], brought: &mut Vec<String>) -> Answer<()> {
    for language in languages {
        for (file, _) in std::iter::once(&language.cover).chain(&language.pages) {
            docs::bring_in(&sowing.apart, &sowing.docs, file)
                .map_err(|e| crate::or_behind(&e, Refusal::about("cannotWrite", e.to_string())))?;
            brought.push(file.clone());
        }
    }
    Ok(())
}

/// Where one more language of the guide goes: beside the one already here, in its folder, joined to it.
pub fn beside(session: &Session, beside: DocId) -> Answer<Place> {
    let folder = session
        .state
        .docs
        .get(&beside)
        .and_then(|one| one.folder)
        .ok_or_else(|| Refusal::of("noSuchDoc"))?;
    Ok(Place::Beside { folder, beside })
}

/// The guide in one more language, beside the one already here and joined to it.
#[cfg(test)]
pub fn sown_beside(
    session: &mut Session,
    tongue: &str,
    beside_this: DocId,
    by: &str,
    from: impl Fn(&str) -> Option<PathBuf>,
) -> Answer<docs::Doc> {
    let place = beside(session, beside_this)?;
    let sowing = sowing(session, tongue, by, &from, place)?;
    let wrote = written(&sowing)?;
    landed(session, sowing, wrote)
}

// The pictures each language names, kept once when two languages show the same one.
type Pictured = (Vec<Op>, Vec<Vec<(String, String)>>);

fn pictured(
    data: &std::path::Path,
    spoken: &[&Spoken],
    sources: &[Option<PathBuf>],
) -> Answer<Pictured> {
    let mut told_of = Vec::new();
    let mut kept_at = Vec::new();
    let mut named = Vec::new();
    for (_, source) in spoken.iter().zip(sources) {
        let mut here = Vec::new();
        for shot in ATTACHED {
            let Some(at) = source
                .as_ref()
                .map(|dir| dir.join(shot))
                .filter(|at| at.is_file())
            else {
                continue;
            };
            let kept = attach::keep(&at, data, attach::COPIED_IN_DOC)
                .map_err(|e| crate::or_behind(&e, Refusal::about("cannotRead", e.to_string())))?;
            if !kept_at.contains(&kept.at) {
                told_of.push(kept.told(attach::Via::Guide));
                kept_at.push(kept.at.clone());
            }
            let leaf = attach::leaf_of(&kept.at).unwrap_or(&kept.at);
            here.push((shot.to_string(), leaf.to_string()));
        }
        named.push(here);
    }
    Ok((told_of, named))
}

/// Old guides nobody wrote in say their language and join; a store that still reads as new is left so.
pub fn spoken_again(session: &mut Session) {
    let root = session.paths.docs();
    let mut covers: Vec<(DocId, &str)> = Vec::new();
    for one in &SPOKEN {
        let found = session.state.papers().find(|kept| {
            kept.by.as_deref() == Some(WRITTEN_BY)
                && kept.guest
                && kept.page_of.is_none()
                && kept.title.as_deref().and_then(untouched::guide_tongue) == Some(one.tongue)
                && !session.state.held_away(kept)
        });
        if let Some(kept) = found {
            covers.push((kept.id, one.tongue));
        }
    }
    let unsaid = |id: &DocId| {
        session
            .state
            .docs
            .get(id)
            .is_some_and(|one| one.lang.is_none() && one.wrote == one.made)
    };
    let saying = |id: &DocId| {
        unsaid(id)
            || session
                .state
                .docs
                .get(id)
                .is_some_and(|one| one.lang.is_some())
    };
    // Two that can never say their language are never joined, so they are no reason to look.
    let apart = covers.len() > 1
        && session.state.tongues_of(covers[0].0).is_empty()
        && covers.iter().all(|(id, _)| saying(id));
    // Reading the whole log to know the store is new is paid only when an old guide is there.
    if !covers.iter().any(|(id, _)| unsaid(id)) && !apart
        || untouched::untouched(&session.paths.store(), &root)
    {
        return;
    }
    for (id, tongue) in &covers {
        let Some(kept) = session.state.docs.get(id) else {
            continue;
        };
        // Only words nobody wrote in since they were sown: a guide someone made their own stays theirs.
        if kept.lang.is_some() || kept.wrote != kept.made {
            continue;
        }
        let file = kept.file.clone();
        let written = docs::amend(&root, &session.writer(), &file, |was| {
            Some(tisty_markdown::front::with_field(was, "lang", tongue))
        });
        if let Ok(Some(body)) = written {
            session.retell(&file, &body, None);
        }
    }
    let saying: Vec<(DocId, tisty_core::model::Kept)> = covers
        .iter()
        .filter_map(|(id, _)| session.state.docs.get(id).cloned().map(|one| (*id, one)))
        .filter(|(_, one)| one.lang.is_some())
        .collect();
    if let [(first, _), (other, _)] = saying.as_slice()
        && session.state.tongues_of(*first).is_empty()
    {
        let ops = session.state.joining(*other, *first);
        let _ = session.commit_all(ops);
    }
}

// A title after the path, as in `](walks.html "file")`, keeps the attachment drawn as a file.
fn pointed(text: &str, shots: &[(String, String)]) -> String {
    shots.iter().fold(text.to_string(), |text, (shot, leaf)| {
        text.replace(&format!("]({shot})"), &format!("]({leaf})"))
            .replace(&format!("]({shot} \""), &format!("]({leaf} \""))
    })
}

pub fn signed_author(from: &impl Fn(&str) -> Option<PathBuf>) -> Option<String> {
    let guide = from("es")?.parent()?.to_path_buf();
    guide_seal::author_of_guide(&guide, guide_seal::MAKER_ROOT)
}

fn a_cover(kept: &tisty_core::model::Kept) -> bool {
    kept.page_of.is_none() && kept.task_of.is_none() && !kept.archived && kept.guest
}

// A guide its author signed is opened as it is, without reading the files it was sealed over.
pub fn signed_guide_here(session: &mut Session, tongue: &str) -> Answer<Option<docs::Doc>> {
    let mut signed: Vec<&tisty_core::model::Kept> = session
        .state
        .docs
        .values()
        .filter(|one| {
            one.page_of.is_none()
                && one.task_of.is_none()
                && one.guest
                && one.sown
                && one.by.as_deref() != Some(WRITTEN_BY)
        })
        .collect();
    signed.sort_by_key(|one| (one.archived, one.lang.as_deref() != Some(tongue)));
    let Some(found) = signed.first().map(|one| docs::Doc {
        id: one.file.clone(),
        title: one.title.clone().unwrap_or_default(),
    }) else {
        return Ok(None);
    };
    let kept = found.id.clone();
    session.keep(|c| c.guide = Some(kept))?;
    Ok(Some(found))
}

// A copy or another version is never joined, never the guide Tisty opened, and its title says it is a copy.
fn the_guide_itself(session: &Session, kept: &tisty_core::model::Kept) -> bool {
    !session.state.tongues_of(kept.id).is_empty()
        || session.config.guide.as_deref() == Some(kept.file.as_str())
        || kept
            .title
            .as_deref()
            .and_then(untouched::guide_tongue)
            .is_some()
}

// Only the guide as it was sown is put away: one someone wrote in, a copy or another version stays theirs.
fn an_untouched_unsigned_guide(session: &Session, kept: &tisty_core::model::Kept) -> bool {
    a_cover(kept)
        && kept.by.as_deref() == Some(WRITTEN_BY)
        && the_guide_itself(session, kept)
        && docs::read(&session.paths.docs(), &kept.file)
            .is_ok_and(|body| untouched::reads_as_sown(kept, &body))
}

#[cfg(test)]
pub fn signed_guide(
    session: &mut Session,
    tongue: &str,
    called: &str,
    author: &str,
    from: impl Fn(&str) -> Option<PathBuf>,
) -> Answer<docs::Doc> {
    unsigned_away(session)?;
    sown(session, tongue, called, author, from)
}

/// The unsigned guide as it was sown is put away before the signed one comes.
pub fn unsigned_away(session: &mut Session) -> Answer<()> {
    let unsigned: Vec<Op> = session
        .state
        .docs
        .values()
        .filter(|one| an_untouched_unsigned_guide(session, one))
        .map(|one| Op::DocArchive { id: one.id })
        .collect();
    session.commit_all(unsigned)?;
    Ok(())
}

#[cfg(test)]
#[path = "guiding_test.rs"]
mod tests;
