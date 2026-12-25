use std::path::Path;
use std::sync::Mutex;

use semver::Version;
use tisty_plugin::approved;
use tisty_plugin::bundled::giving_way;
use tisty_plugin::manifest::Permission;
use tisty_plugin::record::{Grant, Installed};
use tisty_plugin::update::{Incoming, incoming};
use tisty_plugin::{Admission, Refusal as Refused};

use super::{
    Card, Judged, Looked, Looking, Marked, UNBACKED, asked, card_of, community_on, copied,
    grants_of, narrowed, record_of, refused, spoken, taken_back, told, typed, warning,
};
use crate::plugin_bridge::Approved;
use crate::plugin_bundled::{backs_at, opens};
use crate::plugin_frame::Live;
use crate::plugin_keys::Keyring;
use crate::viewing::plugin_setup;
use crate::{Answer, Refusal, Session, elsewhere, held, plugin_swap};

fn weighed(cache: &Path, was: &Installed, admission: &Admission) -> Result<Incoming, Looked> {
    // The copy of the installer is Tisty's whatever became of the one here, so a damaged one never keeps it out.
    let by = match admission.came_with_tisty() {
        true => admission.manifest().author.name.clone(),
        false => approved::author(cache, was).ok_or_else(|| spoken(UNBACKED))?,
    };
    // As at each start: the installer's copy also takes the place of a newer one that no longer opens.
    let gives_way = admission.came_with_tisty()
        && admission.sealed_by().is_none()
        && was.sealed_by.is_some()
        && !opens(cache, was, &backs_at(cache));
    let over = gives_way.then(|| giving_way(was));
    incoming(over.as_ref().unwrap_or(was), &by, admission).map_err(|why| {
        let same =
            Version::parse(&was.version).ok().as_ref() == Some(&admission.manifest().version);
        match why {
            Refused::NotNewer(_) if same => refused(&Refused::AlreadyInstalled(was.name.clone())),
            why => refused(&why),
        }
    })
}

/// What is shown of an update: only what the version installed neither asked for nor said.
pub(super) fn card(cache: &Path, was: &Installed, admission: &Admission) -> Result<Card, Looked> {
    let news = weighed(cache, was, admission)?;
    let before = approved::package(cache, was).map(|(manifest, _)| manifest);
    let manifest = admission.manifest();
    let among = |all: &[Grant]| {
        let offered = admission.offered().iter();
        let news = |one: &&Permission| all.iter().any(|it| it.same_reach(&Grant::of(one)));
        offered.filter(news).collect::<Vec<_>>()
    };
    let (asks, offers) = (among(&news.asks), among(&news.offers));
    let shown = |one: &&Permission| asked(one, manifest, admission.locales());
    let linked = |one: &&String| before.as_ref().is_none_or(|it| !it.linked.contains(one));
    let documents = before.iter().flat_map(|one| &one.documents);
    let documents: Vec<_> = documents.map(typed).collect();
    Ok(Card {
        required: asks.iter().map(shown).collect(),
        optional: offers.iter().map(shown).collect(),
        withheld: Vec::new(),
        warned_required: warning(admission.came_with_tisty(), asks.iter().copied()),
        linked: manifest.linked.iter().filter(linked).cloned().collect(),
        documents: manifest
            .documents
            .iter()
            .map(typed)
            .filter(|one| !documents.contains(one))
            .collect(),
        replaces: Some(was.version.clone()),
        ..card_of(admission)
    })
}

// Worked out again from the record as it is now: what the person changed since they were asked holds.
pub(super) fn answered(
    judged: &Judged,
    marked: &Marked,
    community: bool,
    cache: &Path,
    state: &tisty_core::State,
) -> Answer<Installed> {
    let admission = &judged.admission;
    if !admission.is_official() && !community {
        return Err(Refusal::of("communityOff"));
    }
    let was = record_of(cache, &admission.manifest().id)?;
    if judged.replaces.as_ref() != Some(&was.print) {
        return Err(Refusal::of("lookAgain"));
    }
    let news = weighed(cache, &was, admission).map_err(|looked| match looked {
        Looked::Refused { code, about } => Refusal::told(code, about),
        Looked::Card(_) => Refusal::of("lookAgain"),
    })?;
    // Without a signature its author is only a name anyone can write, so it never takes the place of another unseen.
    if admission.provenance() == super::Provenance::Loose && !marked.unverified {
        return Err(Refusal::of("unverified"));
    }
    let kept = news.record.granted.len();
    let mut record = news
        .answered(
            &grants_of(admission, &marked.taken)?,
            &grants_of(admission, &marked.accepted)?,
        )
        .map_err(|why| told(&why))?;
    // What the person had narrowed before comes through as it was: only what is new is chosen here.
    let mut new = Installed {
        granted: record.granted.split_off(kept),
        ..record.clone()
    };
    narrowed(&mut new, &marked.within, state)?;
    record.granted.append(&mut new.granted);
    Ok(record)
}

fn failed(why: &std::io::Error) -> Refusal {
    Refusal::of(match why.kind() {
        std::io::ErrorKind::InvalidData => "lookAgain",
        _ => "unwritable",
    })
}

/// The new version takes the place of the one installed, which keeps what it saved, its settings, what it was
/// allowed and whether it was off. Whatever goes wrong, the one installed stays whole.
#[tauri::command]
pub async fn plugin_update(
    print: String,
    marked: Marked,
    app: tauri::AppHandle,
    window: tauri::WebviewWindow,
    looking: tauri::State<'_, Looking>,
) -> Answer<()> {
    use tauri::Manager;
    let judged = looking
        .0
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .take()
        .filter(|kept| kept.admission.print() == print && kept.replaces.is_some())
        .ok_or_else(|| Refusal::of("lookAgain"))?;
    let id = judged.admission.manifest().id.clone();
    plugin_setup::main_or_its_own(&window, &id)?;
    let within = app.clone();
    let (done, judged) = elsewhere(move || {
        let session = within.state::<Mutex<Session>>();
        let (approved, live) = (within.state::<Approved>(), within.try_state::<Live>());
        let open = Open {
            approved: &approved,
            live: live.as_deref(),
        };
        (updated(&session, &open, &judged, &marked), judged)
    })
    .await?;
    if let Err(refusal) = done {
        looking.hold(Some(judged));
        return Err(refusal);
    }
    plugin_setup::tell_replaced(&app, window.label(), &id);
    Ok(())
}

pub(super) struct Open<'a> {
    pub approved: &'a Approved,
    pub live: Option<&'a Live>,
}

pub(super) fn updated(
    session: &Mutex<Session>,
    open: &Open<'_>,
    judged: &Judged,
    marked: &Marked,
) -> Answer<()> {
    replaced(session, open, judged, marked)?;
    let private = held(session).paths.private();
    let new = judged.admission.manifest();
    // With the session let go, since the system may stop to ask the person. One left behind is still never sent.
    let _ = crate::plugin_secrets::keep_declared(&private, &new.id, &new.contributes.settings);
    Ok(())
}

fn replaced(
    session: &Mutex<Session>,
    open: &Open<'_>,
    judged: &Judged,
    marked: &Marked,
) -> Answer<()> {
    let _alone = crate::plugin_bundled::alone();
    let cache = held(session).paths.plugins();
    let id = &judged.admission.manifest().id;
    let part = plugin_swap::part(&cache, id).map_err(|why| failed(&why))?;
    let done = copied(&part, judged)
        .map_err(|why| failed(&why))
        .and_then(|()| {
            // Held to the end, so a permission changed or a list opened meanwhile never meets half of each version.
            let now = held(session);
            let record = answered(judged, marked, community_on(&now), &cache, &now.state)?;
            if taken_back(&record, judged, &Keyring::at(&cache)) {
                return Err(Refusal::of(match judged.backing {
                    Some(_) => "sealRevoked",
                    None => "sealTakenBack",
                }));
            }
            open.approved.close(id);
            if let Some(live) = open.live {
                live.close(id);
            }
            plugin_swap::swapped(&cache, &record, judged.backing.as_ref())
                .map_err(|why| failed(&why))?;
            let _ = crate::plugin_health::paused(&cache, id, false);
            Ok(())
        });
    let _ = std::fs::remove_dir_all(&part);
    done
}
