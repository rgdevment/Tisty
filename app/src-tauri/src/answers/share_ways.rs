use std::path::Path;
use std::sync::{Mutex, PoisonError};

use serde::Serialize;
use tisty_core::State;
use tisty_core::api::documents::policy;
use tisty_core::api::sharing::share_ways::{Chosen, Offered, Route, Sent, Way, Ways};
use tisty_plugin::share::{LONGEST_LINK, LONGEST_SHARE, LONGEST_TEXT, LONGEST_TITLE};
use tisty_sharing::{Desk, StaysHere, Words, words_alone};

use super::folio::{Secret, apart, file_of, folio_holds, secrets_in};
use super::sharing::{doc_id, refused, the_maker_here, turned};
use crate::{Answer, Refusal, Session, held};

pub(super) const ELSEWHERE: &str = "shareWayElsewhere";
pub(super) const UNAVAILABLE: &str = "shareWayUnavailable";
#[cfg(tisty_flag = "plugins")]
const KEPT_FROM_PLUGINS: &str = "shareWayKeptFromPlugins";
const GARBLED: &str = "shareWayGarbled";
const TOO_LONG: &str = "shareWayTooLong";

// The choices are read, changed and written whole, so one change at a time.
static CHOOSING: Mutex<()> = Mutex::new(());

// The plugins open now that may share, as the person approved them; with none, Folio is the only way.
#[cfg(tisty_flag = "plugins")]
pub(super) fn ways_here(app: &tauri::AppHandle) -> Ways {
    use tauri::Manager;
    app.try_state::<crate::plugin_bridge::Approved>()
        .map_or_else(Ways::folio_only, |approved| offered_by(&approved.records()))
}

#[cfg(not(tisty_flag = "plugins"))]
pub(super) fn ways_here(_: &tauri::AppHandle) -> Ways {
    Ways::folio_only()
}

#[cfg(tisty_flag = "plugins")]
fn offered_by(records: &[tisty_plugin::record::Installed]) -> Ways {
    let mut offered: Vec<Offered> = records
        .iter()
        .filter_map(|record| {
            let one = tisty_plugin::share::provider(record, tisty_plugin::api::SERVED).ok()?;
            Some(Offered {
                id: one.id,
                hosts: one.hosts,
            })
        })
        .collect();
    offered.sort_by(|one, other| one.id.cmp(&other.id));
    Ways::with(offered)
}

pub(super) fn through_folio(ways: &Ways, home: &Path, file: &str, folio_holds: bool) -> Answer<()> {
    match ways.route_for(&Chosen::read(home), file, folio_holds) {
        Route::Folio => Ok(()),
        Route::Plugin(_) => Err(Refusal::of(ELSEWHERE)),
        Route::Denied(_) => Err(Refusal::of(UNAVAILABLE)),
    }
}

// The only way a document's words leave for a plugin: it is the one the person chose, and it may share now.
fn through_plugin<'a>(
    ways: &'a Ways,
    chosen: &Chosen,
    file: &str,
    folio_holds: bool,
) -> Answer<&'a Offered> {
    match ways.route_for(chosen, file, folio_holds) {
        Route::Plugin(offered) => Ok(offered),
        Route::Folio | Route::Denied(_) => Err(Refusal::of(UNAVAILABLE)),
    }
}

// Handing a document to a plugin to share is handing it over: what Folio may not take, or a plugin may not read, stays.
fn handed_over(root: &Path, state: &State, file: &str, plugin: &str) -> Answer<()> {
    #[cfg(not(tisty_flag = "plugins"))]
    let _ = plugin;
    let kept = state
        .docs
        .values()
        .find(|one| one.file == file)
        .ok_or_else(|| Refusal::of("noSuchDoc"))?;
    if !policy::marked::held(root, state, kept).shared() {
        return Err(Refusal::of("documentsStayHere"));
    }
    // Without plugins there is none to hand it to, and their bridge is not built.
    #[cfg(tisty_flag = "plugins")]
    if crate::plugin_bridge::kept_from_plugins(root, state, plugin, kept) {
        return Err(Refusal::of(KEPT_FROM_PLUGINS));
    }
    Ok(())
}

#[derive(Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Standing {
    // The plugins that may share now, by id; Folio is always there besides.
    plugins: Vec<String>,
    // The plugin new shares go through, or nothing for Folio; it may no longer be among the ones above.
    usual: Option<String>,
    with_folio: bool,
    // No plugin may be handed this document, so only Folio is offered for it.
    kept_from_plugins: bool,
    // Told even when Folio holds the document too, which it may as another's citation or language: it can still be stopped.
    held: Option<HeldBy>,
}

#[derive(Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HeldBy {
    plugin: String,
    share: String,
    link: String,
}

fn plugin_of(way: Way) -> Option<String> {
    match way {
        Way::Folio => None,
        Way::Plugin(id) => Some(id),
    }
}

fn standing(
    ways: &Ways,
    chosen: &Chosen,
    file: &str,
    with_folio: bool,
    kept_from_plugins: bool,
) -> Standing {
    let held = chosen.held(file).and_then(|sent| {
        Some(HeldBy {
            plugin: plugin_of(sent.way.clone())?,
            share: sent.share.clone(),
            link: sent.link.clone(),
        })
    });
    Standing {
        plugins: ways.listed().into_iter().filter_map(plugin_of).collect(),
        usual: plugin_of(chosen.usual()),
        with_folio,
        kept_from_plugins,
        held,
    }
}

fn changed(home: &Path, change: impl FnOnce(&mut Chosen) -> Answer<()>) -> Answer<()> {
    let _one = CHOOSING.lock().unwrap_or_else(PoisonError::into_inner);
    let unwritten = |_| Refusal::of("shareWayUnwritten");
    let mut chosen = Chosen::to_change(home).map_err(unwritten)?;
    change(&mut chosen)?;
    chosen.write(home).map_err(unwritten)
}

fn choose(ways: &Ways, home: &Path, plugin: Option<String>) -> Answer<()> {
    let way = plugin.map_or(Way::Folio, Way::Plugin);
    if matches!(ways.route(&way), Route::Denied(_)) {
        return Err(Refusal::of(UNAVAILABLE));
    }
    changed(home, |chosen| {
        chosen.choose(way);
        Ok(())
    })
}

// A plugin hands back a link only to a host the person approved, and never one that hides who it opens as.
fn link_within(said: &str, hosts: &[String]) -> Option<String> {
    let link = (said.len() <= LONGEST_LINK)
        .then(|| url::Url::parse(said).ok())
        .flatten()?;
    let plain = link.scheme() == "https"
        && link.username().is_empty()
        && link.password().is_none()
        && link.port().is_none();
    let known = link
        .host_str()
        .is_some_and(|host| hosts.iter().any(|one| one == host));
    (plain && known).then(|| link.to_string())
}

fn came_back(
    ways: &Ways,
    home: &Path,
    file: &str,
    folio_holds: bool,
    back: HeldBy,
) -> Answer<String> {
    let mut kept = None;
    changed(home, |chosen| {
        let offered = through_plugin(ways, chosen, file, folio_holds)?;
        if offered.id != back.plugin {
            return Err(Refusal::of(UNAVAILABLE));
        }
        let named = !back.share.is_empty()
            && back.share.len() <= LONGEST_SHARE
            && !back.share.chars().any(char::is_control);
        let link = link_within(&back.link, &offered.hosts)
            .filter(|_| named)
            .ok_or_else(|| Refusal::of(GARBLED))?;
        kept = Some(link.clone());
        chosen.sent(
            file,
            Sent {
                way: Way::Plugin(back.plugin),
                share: back.share,
                link,
            },
        );
        Ok(())
    })?;
    kept.ok_or_else(|| Refusal::of(GARBLED))
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Parcel {
    plugin: String,
    hosts: Vec<String>,
    doc: String,
    title: String,
    text: String,
    // The plugin's own name for what it already holds of this document, so it takes the place of it.
    share: Option<String>,
    stays: StaysHere,
    secrets: Vec<Secret>,
}

fn packed(offered: &Offered, chosen: &Chosen, file: String, words: Words) -> Answer<Parcel> {
    if !fits(&words.text) {
        return Err(Refusal::of(TOO_LONG));
    }
    Ok(Parcel {
        plugin: offered.id.clone(),
        hosts: offered.hosts.clone(),
        secrets: secrets_in(&words.text),
        title: words.title.chars().take(LONGEST_TITLE).collect(),
        text: words.text,
        share: chosen.held(&file).map(|sent| sent.share.clone()),
        stays: words.stays,
        doc: file,
    })
}

fn fits(text: &str) -> bool {
    serde_json::to_string(text).is_ok_and(|said| said.encode_utf16().count() <= LONGEST_TEXT)
}

fn place(session: &Session, id: &str) -> Answer<(String, bool)> {
    let file = file_of(session, id)?;
    Ok((file, folio_holds(&session.state, doc_id(id)?)))
}

#[tauri::command(async)]
pub fn doc_share_ways(
    app: tauri::AppHandle,
    session: tauri::State<'_, Mutex<Session>>,
    id: String,
) -> Answer<Standing> {
    let ways = ways_here(&app);
    let session = held(&session);
    let (file, with_folio) = place(&session, &id)?;
    let chosen = Chosen::read(&session.paths.private());
    // No plugin is named yet: a type kept to whoever declares it counts as kept from every one.
    let kept = handed_over(&session.paths.docs(), &session.state, &file, "").is_err();
    Ok(standing(&ways, &chosen, &file, with_folio, kept))
}

#[tauri::command(async)]
pub fn share_way_chosen(
    app: tauri::AppHandle,
    session: tauri::State<'_, Mutex<Session>>,
    plugin: Option<String>,
) -> Answer<()> {
    let home = held(&session).paths.private();
    choose(&ways_here(&app), &home, plugin)
}

#[tauri::command]
pub async fn doc_share_parcel(
    app: tauri::AppHandle,
    session: tauri::State<'_, Mutex<Session>>,
    id: String,
) -> Answer<Parcel> {
    let ways = ways_here(&app);
    let doc = doc_id(&id)?;
    let (paths, state, device, also, file, with_folio) = {
        let session = held(&session);
        let (file, with_folio) = place(&session, &id)?;
        (
            session.paths.clone(),
            session.state.clone(),
            session.config.device_id.clone(),
            session.dest(),
            file,
            with_folio,
        )
    };
    apart(move || {
        let chosen = Chosen::read(&paths.private());
        let offered = through_plugin(&ways, &chosen, &file, with_folio)?;
        handed_over(&paths.docs(), &state, &file, &offered.id)?;
        let desk = Desk {
            paths: &paths,
            state: &state,
            also: also.as_deref(),
            turned: &turned,
            maker: the_maker_here(&paths, &state, &device),
        };
        let words = words_alone(&desk, doc).map_err(|wrong| refused(&wrong))?;
        packed(offered, &chosen, file, words)
    })
    .await
}

#[tauri::command(async)]
pub fn doc_shared_by_plugin(
    app: tauri::AppHandle,
    session: tauri::State<'_, Mutex<Session>>,
    id: String,
    plugin: String,
    share: String,
    link: String,
) -> Answer<String> {
    let ways = ways_here(&app);
    let (home, (file, with_folio)) = {
        let session = held(&session);
        (session.paths.private(), place(&session, &id)?)
    };
    let back = HeldBy {
        plugin,
        share,
        link,
    };
    came_back(&ways, &home, &file, with_folio, back)
}

// Once the plugin stopped the share, or the person gave up on a plugin that is no longer here.
#[tauri::command(async)]
pub fn doc_share_let_go(session: tauri::State<'_, Mutex<Session>>, id: String) -> Answer<()> {
    let (home, file) = {
        let session = held(&session);
        (session.paths.private(), file_of(&session, &id)?)
    };
    changed(&home, |chosen| {
        chosen.stopped(&file);
        Ok(())
    })
}

#[cfg(test)]
#[path = "share_ways_test.rs"]
mod tests;
