use std::path::Path;
use std::sync::{Arc, Mutex};

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use serde_json::Value;
use tisty_core::api::links::brainsty;
use tisty_core::api::syncing::holes;
use tisty_envelope::pictures;
use tisty_plugin::bridge::Method;
use tisty_plugin::calls::links::{FileFacts, LinksGetFile, LinksGetPreview, Preview};
use tisty_plugin::calls::{Fault, read};
use tisty_plugin::record::Installed;

use super::lacks::Doors;
use super::{Refused, admitted, json, sight};
use crate::answers::sharing::turned;
use crate::finding::{changed_at, where_it_lies};
use crate::{Session, held};

pub const THUMB_LONGEST: u32 = 640;
const READ_AT_MOST: u64 = 40 * 1024 * 1024;
const SENT_AS_IS_AT_MOST: usize = 1024 * 1024;

pub const fn answers(method: Method) -> bool {
    matches!(method, Method::LinksGetFile | Method::LinksGetPreview)
}

pub fn call(
    session: &Mutex<Session>,
    record: &Installed,
    method: Method,
    args: &Value,
    stopped: &dyn Fn() -> bool,
) -> Result<Value, Fault> {
    admitted(record, method)?;
    let id = match method {
        Method::LinksGetFile => read::<LinksGetFile>(args)?.id,
        _ => read::<LinksGetPreview>(args)?.id,
    };
    let id = id.into_string();
    let (state, paths, shared) = {
        let session = held(session);
        (
            Arc::clone(&session.state),
            session.paths.clone(),
            session.shared_now(),
        )
    };
    let bytes = state.kept.get(&id).map(|(_, bytes)| *bytes);
    let sight = sight(&state, record).in_the_brain(&paths.docs(), &state);
    drop(state);
    let bytes = bytes.ok_or(Refused::Missing)?;
    let seen = brainsty::file_seen(&paths, &id, |one| !stopped() && sight.shows(one));
    if stopped() {
        return Err(Refused::Cancelled.into());
    }
    if !seen {
        return Err(Refused::Missing.into());
    }
    let data = paths.data();
    match method {
        Method::LinksGetFile => Ok(json(&FileFacts {
            bytes,
            changed_at: changed_at(&id, data, shared.as_deref()),
        })?),
        _ => {
            let made = thumb(&id, data, shared.as_deref()).map(|image| Preview { image });
            match made
                .is_none()
                .then(|| kept_out(&id, &paths, shared.as_deref()))
            {
                Some(Some(lacks)) => Err(Refused::Lacks(lacks).into()),
                _ => Ok(json(&made)?),
            }
        }
    }
}

fn kept_out(
    id: &str,
    paths: &tisty_core::Paths,
    shared: Option<&Path>,
) -> Option<super::lacks::Lacks> {
    if where_it_lies(id, paths.data(), None).is_some() {
        return None;
    }
    shared_shut(&paths.private(), shared)
}

pub fn shared_shut(private: &Path, shared: Option<&Path>) -> Option<super::lacks::Lacks> {
    let shared = shared?;
    let why = std::fs::read_dir(shared).err()?;
    let home = tisty_platform::Folders::home(&tisty_platform::Current);
    Doors::here(private).refused(home.as_deref(), shared, &why)
}

// Made anew from its pixels, so only what it shows reaches the frame; a hole a cloud left is never fetched.
pub fn thumb(id: &str, data: &Path, shared: Option<&Path>) -> Option<String> {
    let at = where_it_lies(id, data, shared).filter(|at| !holes::a_hole(at))?;
    if std::fs::metadata(&at).ok()?.len() > READ_AT_MOST {
        return None;
    }
    let given = match ends_in_heic(id) {
        true => turned(&at)?,
        false => std::fs::read(&at).ok()?,
    };
    let (bytes, kind) = match pictures::shrunk(&given, THUMB_LONGEST) {
        Ok(made) => (made.bytes, made.kind.said()),
        Err(_) if given.len() <= SENT_AS_IS_AT_MOST => (given, drawn_as_is(id)?),
        Err(_) => return None,
    };
    Some(format!("data:{kind};base64,{}", STANDARD.encode(bytes)))
}

fn ends_in_heic(id: &str) -> bool {
    Path::new(id)
        .extension()
        .is_some_and(|one| one.eq_ignore_ascii_case("heic"))
}

fn drawn_as_is(id: &str) -> Option<&'static str> {
    let ending = Path::new(id).extension()?.to_str()?.to_ascii_lowercase();
    match ending.as_str() {
        "svg" => Some("image/svg+xml"),
        "avif" => Some("image/avif"),
        "webp" => Some("image/webp"),
        "gif" => Some("image/gif"),
        _ => None,
    }
}

#[cfg(test)]
#[path = "plugin_bridge_files_test.rs"]
mod tests;
