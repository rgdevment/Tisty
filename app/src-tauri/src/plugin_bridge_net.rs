use std::collections::BTreeMap;
use std::future::Future;
use std::path::Path;
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};

use base64::Engine;
use base64::prelude::BASE64_STANDARD;
use reqwest::Url;
use reqwest::header::{AUTHORIZATION, HeaderMap, HeaderName, HeaderValue};
use serde_json::Value;
use tisty_core::Paths;
use tisty_plugin::bridge::Method;
use tisty_plugin::calls::computer::{
    Fetched, LONGEST_SENT, MOST_HEADERS, NetworkFetch, SecretSent, Verb,
};
use tisty_plugin::calls::{Cause, Fault, Reason, read};
use tisty_plugin::record::Installed;
use tisty_plugin::settings::{Kind, LONGEST_SECRET, Setting};
use tisty_plugin::share;
use zeroize::Zeroizing;

use super::{LONGEST_BODY, Refused, admitted, cut, lacks};
use crate::afar;

// For the whole call, its answer read included, and under the window's own limit: the plugin hears what happened.
const PATIENCE: Duration = Duration::from_secs(8);
// How often a call under way looks whether it was stopped or its permission taken back.
const GLANCE: Duration = Duration::from_millis(100);
const LONGEST_HEADER: usize = 4096;
// A character takes four bytes at most, so this never cuts what the body's own limit would keep.
const MOST_READ: usize = LONGEST_BODY * 4;

// Far fewer than the bridge's places: servers that never answer must leave room for the calls that stay here.
const MOST_SENDING: usize = 4;
// And one plugin never takes them all.
const MOST_SENDING_EACH: usize = 2;
static SENDING: Mutex<Vec<String>> = Mutex::new(Vec::new());

// Who is asking, how it travels and what the body weighs are Tisty's to say, never the plugin's.
const KEPT_BY_TISTY: &[&str] = &[
    "accept-encoding",
    "connection",
    "content-length",
    "cookie",
    "expect",
    "forwarded",
    "host",
    "keep-alive",
    "origin",
    "referer",
    "te",
    "trailer",
    "transfer-encoding",
    "upgrade",
    "user-agent",
    "via",
];
const KEPT_BY_TISTY_AHEAD: &[&str] = &["proxy-", "sec-", "x-forwarded-"];

// With a secret, the answer comes whole or cut by Tisty, so what is hidden in it is always looked for in one piece.
const NEVER_BESIDE_A_SECRET: &[&str] = &["range", "if-range"];

const TOLD: &[&str] = &[
    "content-type",
    "etag",
    "last-modified",
    "link",
    "location",
    "retry-after",
];

#[derive(Debug)]
pub struct Asked {
    pub plugin: String,
    pub verb: reqwest::Method,
    pub url: Url,
    pub headers: HeaderMap,
    pub body: Option<String>,
    pub hosts: Vec<String>,
    /// Which secret goes with it, and how: never the secret.
    pub secret: Option<Sends>,
}

#[derive(Debug)]
pub struct Sends {
    record: Box<Installed>,
    setting: String,
    header: HeaderName,
    how: How,
}

#[derive(Debug)]
enum How {
    Bearer,
    Basic(String),
    Whole,
}

/// The header a secret goes in, and the one host it goes to.
pub struct Key {
    header: HeaderName,
    value: HeaderValue,
    host: String,
    hidden: Hidden,
}

const HIDDEN: &str = "[secret]";
// Hiding a shorter one would tell it: a plugin could ask for a page of common passwords and see which is missing.
const SHORTEST_HIDDEN: usize = 20;
// Past the longest way a secret can be written: with the longest user, in base64.
const LONGEST_HIDDEN: usize = LONGEST_SECRET * 6;

/// Each way a server could repeat the secret as it got it, longest first.
struct Hidden(Vec<Zeroizing<String>>);

impl Hidden {
    fn of(how: &How, secret: &str) -> Self {
        if secret.chars().count() < SHORTEST_HIDDEN {
            return Self(Vec::new());
        }
        let quoted = Zeroizing::new(Value::from(secret).to_string());
        let mut all = vec![
            Zeroizing::new(secret.to_owned()),
            Zeroizing::new(quoted[1..quoted.len() - 1].to_owned()),
        ];
        if let How::Basic(user) = how {
            all.push(paired(user, secret));
        }
        all.sort_by_key(|one| std::cmp::Reverse(one.len()));
        all.dedup();
        Self(all)
    }

    fn out_of(&self, said: String) -> String {
        self.0
            .iter()
            .filter(|one| said.contains(one.as_str()))
            .fold(said.clone(), |now, one| now.replace(one.as_str(), HIDDEN))
    }
}

// An answer stopped while it is read may end in the beginning of a secret, so as much always goes: anything that
// changed with the secret, or with what the plugin guessed of it, would tell it.
fn off_the_end(mut said: String) -> String {
    let mut upto = said.len().saturating_sub(LONGEST_HIDDEN);
    while !said.is_char_boundary(upto) {
        upto -= 1;
    }
    said.truncate(upto);
    said
}

// An approved name over https on its own port and nothing else, asked of the first address and of every redirect.
pub fn within(hosts: &[String], url: &Url) -> bool {
    url.scheme() == "https"
        && url.port().is_none()
        && url.username().is_empty()
        && url.password().is_none()
        && url
            .host_str()
            .is_some_and(|host| hosts.iter().any(|one| one == host))
}

// Without settings.own the person no longer sees what they saved, so nothing of it is sent either.
fn sends(record: &Installed, said: SecretSent, beside: &HeaderMap) -> Result<Sends, Fault> {
    crate::plugin_settings::asked(record)?;
    let wrong = || Fault::invalid("secret");
    let (setting, header, how) = match said {
        SecretSent::Bearer { setting } => (setting, AUTHORIZATION, How::Bearer),
        SecretSent::Basic { setting, user } => {
            let user = user.into_string();
            if user.contains(':') || user.chars().any(char::is_control) {
                return Err(wrong());
            }
            (setting, AUTHORIZATION, How::Basic(user))
        }
        SecretSent::Header { setting, name } => {
            (setting, HeaderName::from_static(name.name()), How::Whole)
        }
    };
    if beside.contains_key(&header) {
        return Err(wrong());
    }
    if NEVER_BESIDE_A_SECRET
        .iter()
        .any(|one| beside.contains_key(*one))
    {
        return Err(Fault::invalid("headers"));
    }
    Ok(Sends {
        record: Box::new(record.clone()),
        setting: setting.into_string(),
        header,
        how,
    })
}

/// Reads the secret a call names, once Tisty's own locks are let go: the system may stop to ask the person.
pub fn keyed(asked: &Asked, paths: Option<&Paths>) -> Result<Option<Key>, Fault> {
    let Some(sends) = &asked.secret else {
        return Ok(None);
    };
    let paths = paths.ok_or(Refused::Failed)?;
    let manifest = crate::plugin_open::approved_manifest(&paths.plugins(), &sends.record)
        .ok_or(Refused::Failed)?;
    key_of(
        asked,
        sends,
        &manifest.contributes.settings,
        &paths.private(),
    )
    .map(Some)
}

fn unsaved() -> Fault {
    Fault {
        reason: Some(Reason {
            code: "pluginSecretUnsaved",
            name: None,
        }),
        ..Refused::For(Cause::Unset).into()
    }
}

fn key_of(
    asked: &Asked,
    sends: &Sends,
    settings: &[Setting],
    private: &Path,
) -> Result<Key, Fault> {
    let host = settings
        .iter()
        .find(|one| one.id == sends.setting)
        .and_then(|one| match &one.kind {
            Kind::Secret { host } => Some(host),
            _ => None,
        })
        .filter(|host| asked.url.host_str() == Some(host))
        .ok_or_else(|| Fault::invalid("secret"))?;
    let value = crate::plugin_secrets::told_to(private, &asked.plugin, &sends.setting, host)
        .map_err(|_| Refused::Failed)?
        .ok_or_else(unsaved)?;
    Ok(Key {
        header: sends.header.clone(),
        value: header_of(&sends.how, &value).ok_or(Refused::Failed)?,
        host: host.clone(),
        hidden: Hidden::of(&sends.how, &value),
    })
}

fn paired(user: &str, secret: &str) -> Zeroizing<String> {
    let pair = Zeroizing::new(format!("{user}:{secret}"));
    Zeroizing::new(BASE64_STANDARD.encode(pair.as_bytes()))
}

fn header_of(how: &How, secret: &str) -> Option<HeaderValue> {
    let said = Zeroizing::new(match how {
        How::Bearer => format!("Bearer {secret}"),
        How::Basic(user) => format!("Basic {}", *paired(user, secret)),
        How::Whole => secret.to_owned(),
    });
    let mut value = HeaderValue::from_bytes(said.as_bytes()).ok()?;
    value.set_sensitive(true);
    Some(value)
}

fn headers(said: BTreeMap<String, String>) -> Result<HeaderMap, Fault> {
    let wrong = || Fault::invalid("headers");
    if said.len() > MOST_HEADERS {
        return Err(wrong());
    }
    let mut headers = HeaderMap::new();
    for (name, value) in said {
        let name = HeaderName::from_bytes(name.as_bytes()).map_err(|_| wrong())?;
        let kept = KEPT_BY_TISTY.contains(&name.as_str())
            || KEPT_BY_TISTY_AHEAD
                .iter()
                .any(|start| name.as_str().starts_with(start));
        if kept || value.len() > LONGEST_HEADER {
            return Err(wrong());
        }
        headers.insert(name, HeaderValue::from_str(&value).map_err(|_| wrong())?);
    }
    Ok(headers)
}

fn verb(said: Verb) -> reqwest::Method {
    match said {
        Verb::Get => reqwest::Method::GET,
        Verb::Head => reqwest::Method::HEAD,
        Verb::Post => reqwest::Method::POST,
        Verb::Put => reqwest::Method::PUT,
        Verb::Patch => reqwest::Method::PATCH,
        Verb::Delete => reqwest::Method::DELETE,
    }
}

pub fn asked(record: &Installed, args: &Value) -> Result<Asked, Fault> {
    admitted(record, Method::NetworkFetch)?;
    let said: NetworkFetch = read(args)?;
    let mut url = Url::parse(said.url.as_str()).map_err(|_| Fault::invalid("url"))?;
    let hosts = share::hosts(record);
    if !within(&hosts, &url) {
        return Err(Refused::Lacks(lacks::Lacks::host()).into());
    }
    url.set_fragment(None);
    let does = said.method.0.unwrap_or(Verb::Get);
    let bare = matches!(does, Verb::Get | Verb::Head);
    let body = said.body.0;
    if bare && body.is_some() {
        return Err(Fault::invalid("body"));
    }
    if body.as_ref().is_some_and(|body| body.len() > LONGEST_SENT) {
        return Err(Refused::TooBig.into());
    }
    let headers = headers(said.headers.0.unwrap_or_default())?;
    let secret = said
        .secret
        .0
        .map(|one| sends(record, one, &headers))
        .transpose()?;
    Ok(Asked {
        plugin: record.id.clone(),
        verb: verb(does),
        url,
        headers,
        body,
        hosts,
        secret,
    })
}

struct Place {
    of: &'static Mutex<Vec<String>>,
    plugin: String,
}

impl Place {
    fn taken(of: &'static Mutex<Vec<String>>, plugin: &str) -> Result<Self, Refused> {
        let mut sending = of.lock().unwrap_or_else(PoisonError::into_inner);
        let its = sending.iter().filter(|one| *one == plugin).count();
        if sending.len() >= MOST_SENDING || its >= MOST_SENDING_EACH {
            return Err(Refused::Busy);
        }
        sending.push(plugin.to_owned());
        Ok(Self {
            of,
            plugin: plugin.to_owned(),
        })
    }
}

impl Drop for Place {
    fn drop(&mut self) {
        let mut sending = self.of.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(at) = sending.iter().position(|one| *one == self.plugin) {
            sending.swap_remove(at);
        }
    }
}

// A header of a plugin's own goes along on every redirect, so a request with a secret never leaves the host it is for.
fn followed(hosts: Vec<String>, key: Option<&Key>) -> impl Fn(&Url) -> bool + Send + Sync + use<> {
    let hosts = match key {
        Some(key) => vec![key.host.clone()],
        None => hosts,
    };
    move |to| within(&hosts, to)
}

pub fn fetched(
    asked: Asked,
    key: Option<Key>,
    stopped: &dyn Fn() -> bool,
) -> Result<Fetched, Refused> {
    let _place = Place::taken(&SENDING, &asked.plugin)?;
    let follows = followed(asked.hosts.clone(), key.as_ref());
    let client = afar::client_kept_to(follows).map_err(|_| Refused::Failed)?;
    until(PATIENCE, stopped, sent(client, asked, key))
}

// Dropping the work is what ends it, wherever it was: greeting, sending, following a redirect or reading the answer.
fn until<T>(
    patience: Duration,
    stopped: &dyn Fn() -> bool,
    work: impl Future<Output = Result<T, Refused>>,
) -> Result<T, Refused> {
    let started = Instant::now();
    // Of its own, so nothing a far server does holds a thread the window or the cloud works on.
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(|_| Refused::Failed)?;
    let said = runtime.block_on(async {
        let mut work = std::pin::pin!(work);
        loop {
            if stopped() {
                return Err(Refused::Cancelled);
            }
            let left = patience.saturating_sub(started.elapsed());
            if left.is_zero() {
                return Err(Refused::Failed);
            }
            if let Ok(said) = tokio::time::timeout(left.min(GLANCE), &mut work).await {
                return said;
            }
        }
    });
    // A lookup under way cannot be ended, and is not waited for either.
    runtime.shutdown_background();
    said
}

async fn sent(client: reqwest::Client, asked: Asked, key: Option<Key>) -> Result<Fetched, Refused> {
    let mut request = client.request(asked.verb, asked.url).headers(asked.headers);
    let mut hidden = None;
    if let Some(key) = key {
        request = request.header(key.header, key.value);
        hidden = Some(key.hidden);
    }
    let told = |said: String| match &hidden {
        Some(hidden) => hidden.out_of(said),
        None => said,
    };
    if let Some(body) = asked.body {
        request = request.body(body);
    }
    let mut answer = request.send().await.map_err(|_| Refused::Failed)?;
    let status = answer.status().as_u16();
    let headers = TOLD
        .iter()
        .filter_map(|name| {
            let value = answer.headers().get(*name)?.to_str().ok()?;
            Some(((*name).to_owned(), told(value.to_owned())))
        })
        .collect();
    let mut bytes = Vec::new();
    while bytes.len() <= MOST_READ {
        match answer.chunk().await.map_err(|_| Refused::Failed)? {
            Some(more) => bytes.extend_from_slice(&more),
            None => break,
        }
    }
    let stopped = bytes.len() > MOST_READ;
    bytes.truncate(MOST_READ + 1);
    let mut said = told(String::from_utf8_lossy(&bytes).into_owned());
    if stopped && hidden.is_some() {
        said = off_the_end(said);
    }
    let mut body = cut(said);
    body.cut |= stopped;
    Ok(Fetched {
        status,
        headers,
        body,
    })
}

#[cfg(test)]
#[path = "plugin_bridge_net_test.rs"]
mod tests;
