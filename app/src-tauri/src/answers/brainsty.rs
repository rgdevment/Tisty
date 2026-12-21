use std::sync::Mutex;

use tisty_core::api::links::brainsty::{self, Network};
use tisty_core::api::links::links::Card;

use crate::finding::{FileFacts, changed_at};
use crate::{Answer, Session, elsewhere, held};

#[tauri::command]
pub async fn brain_network(
    session: tauri::State<'_, Mutex<Session>>,
    near: Option<String>,
) -> Answer<Option<Network>> {
    let (paths, hidden, touched, dates) = {
        let session = held(&session);
        let hidden = brainsty::kept_out(&session.paths.docs(), &session.state);
        let touched = brainsty::touched_last(&session.state, &hidden);
        (
            session.paths.clone(),
            hidden,
            touched,
            brainsty::dates(&session.state),
        )
    };
    let near: Vec<String> = near.into_iter().chain(touched).collect();
    elsewhere(move || {
        brainsty::network(&paths, |id| !hidden.contains(id), &near).map(|mut network| {
            network.dated(&dates);
            network
        })
    })
    .await
}

#[tauri::command]
pub async fn brain_card(
    session: tauri::State<'_, Mutex<Session>>,
    id: String,
) -> Answer<Option<Card>> {
    let (paths, hidden) = {
        let session = held(&session);
        (
            session.paths.clone(),
            brainsty::kept_out(&session.paths.docs(), &session.state),
        )
    };
    let today = jiff::ZonedDateTime::now().date();
    elsewhere(move || brainsty::card_of(&paths, &id, today, |one| !hidden.contains(one))).await
}

// Told only of a file the network shows, so one used by nothing in sight stays as if it were not there.
#[tauri::command]
pub async fn brain_file(
    session: tauri::State<'_, Mutex<Session>>,
    id: String,
) -> Answer<Option<FileFacts>> {
    let (paths, hidden, bytes, looking) = {
        let session = held(&session);
        let Some((_, bytes)) = session.state.kept.get(&id) else {
            return Ok(None);
        };
        (
            session.paths.clone(),
            brainsty::kept_out(&session.paths.docs(), &session.state),
            *bytes,
            (session.paths.data().to_path_buf(), session.shared_now()),
        )
    };
    elsewhere(move || {
        brainsty::file_seen(&paths, &id, |one| !hidden.contains(one)).then(|| FileFacts {
            bytes,
            changed: changed_at(&id, &looking.0, looking.1.as_deref()),
        })
    })
    .await
}

#[cfg(test)]
#[path = "brainsty_test.rs"]
mod tests;
