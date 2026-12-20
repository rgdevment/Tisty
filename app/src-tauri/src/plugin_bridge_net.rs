use std::collections::BTreeMap;
use std::future::Future;
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};

use reqwest::header::{HeaderMap, HeaderName, HeaderValue};
use reqwest::{Method as Verb, Url};
use serde::Serialize;
use serde_json::Value;
use tisty_plugin::bridge::{Method, holds};
use tisty_plugin::record::Installed;
use tisty_plugin::share;

use super::{Body, LONGEST_BODY, Refused, cut};
use crate::afar;

// For the whole call, its answer read included, and under the window's own limit: the plugin hears what happened.
const PATIENCE: Duration = Duration::from_secs(8);
// How often a call under way looks whether it was stopped or its permission taken back.
const GLANCE: Duration = Duration::from_millis(100);
const LONGEST_URL: usize = 4096;
const LONGEST_SENT: usize = 500_000;
const MOST_HEADERS: usize = 32;
const LONGEST_HEADER: usize = 4096;
// A character takes four bytes at most, so this never cuts what the body's own limit would keep.
const MOST_READ: usize = LONGEST_BODY * 4;

// Far fewer than the bridge's places: servers that never answer must leave room for the calls that stay here.
const MOST_SENDING: usize = 4;
// And one plugin never takes them all.
const MOST_SENDING_EACH: usize = 2;
static SENDING: Mutex<Vec<String>> = Mutex::new(Vec::new());

const VERBS: &[&str] = &["GET", "HEAD", "POST", "PUT", "PATCH", "DELETE"];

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
    pub verb: Verb,
    pub url: Url,
    pub headers: HeaderMap,
    pub body: Option<String>,
    pub hosts: Vec<String>,
}

#[derive(Debug, Serialize, PartialEq, Eq)]
pub struct Answered {
    status: u16,
    headers: BTreeMap<&'static str, String>,
    body: Body,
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

fn word<'a>(args: &'a Value, key: &str, longest: usize) -> Result<Option<&'a str>, Refused> {
    match args.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::String(said)) if said.len() <= longest => Ok(Some(said)),
        Some(_) => Err(Refused::Invalid),
    }
}

fn headers(args: &Value) -> Result<HeaderMap, Refused> {
    let said = match args.get("headers") {
        None | Some(Value::Null) => return Ok(HeaderMap::new()),
        Some(Value::Object(said)) if said.len() <= MOST_HEADERS => said,
        Some(_) => return Err(Refused::Invalid),
    };
    let mut headers = HeaderMap::new();
    for (name, value) in said {
        let name = HeaderName::from_bytes(name.as_bytes()).map_err(|_| Refused::Invalid)?;
        let kept = KEPT_BY_TISTY.contains(&name.as_str())
            || KEPT_BY_TISTY_AHEAD
                .iter()
                .any(|start| name.as_str().starts_with(start));
        let value = value
            .as_str()
            .filter(|value| !kept && value.len() <= LONGEST_HEADER)
            .and_then(|value| HeaderValue::from_str(value).ok())
            .ok_or(Refused::Invalid)?;
        headers.insert(name, value);
    }
    Ok(headers)
}

pub fn asked(record: &Installed, args: &Value) -> Result<Asked, Refused> {
    if !holds(record, Method::NetworkFetch.permission()) {
        return Err(Refused::Denied);
    }
    let url = word(args, "url", LONGEST_URL)?.ok_or(Refused::Invalid)?;
    let mut url = Url::parse(url).map_err(|_| Refused::Invalid)?;
    let hosts = share::hosts(record);
    if !within(&hosts, &url) {
        return Err(Refused::Denied);
    }
    url.set_fragment(None);
    let verb = word(args, "method", 16)?.unwrap_or("GET");
    if !VERBS.contains(&verb) {
        return Err(Refused::Invalid);
    }
    let body = word(args, "body", LONGEST_SENT)?.map(str::to_owned);
    if body.is_some() && matches!(verb, "GET" | "HEAD") {
        return Err(Refused::Invalid);
    }
    Ok(Asked {
        plugin: record.id.clone(),
        verb: Verb::from_bytes(verb.as_bytes()).map_err(|_| Refused::Invalid)?,
        url,
        headers: headers(args)?,
        body,
        hosts,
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

pub fn fetched(asked: Asked, stopped: &dyn Fn() -> bool) -> Result<Answered, Refused> {
    let _place = Place::taken(&SENDING, &asked.plugin)?;
    let hosts = asked.hosts.clone();
    let client = afar::client_kept_to(move |to| within(&hosts, to)).map_err(|_| Refused::Failed)?;
    until(PATIENCE, stopped, sent(client, asked))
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

async fn sent(client: reqwest::Client, asked: Asked) -> Result<Answered, Refused> {
    let mut request = client.request(asked.verb, asked.url).headers(asked.headers);
    if let Some(body) = asked.body {
        request = request.body(body);
    }
    let mut answer = request.send().await.map_err(|_| Refused::Failed)?;
    let status = answer.status().as_u16();
    let headers = TOLD
        .iter()
        .filter_map(|name| {
            let value = answer.headers().get(*name)?.to_str().ok()?;
            Some((*name, value.to_owned()))
        })
        .collect();
    let mut bytes = Vec::new();
    while bytes.len() <= MOST_READ {
        match answer.chunk().await.map_err(|_| Refused::Failed)? {
            Some(more) => bytes.extend_from_slice(&more),
            None => break,
        }
    }
    bytes.truncate(MOST_READ + 1);
    Ok(Answered {
        status,
        headers,
        body: cut(String::from_utf8_lossy(&bytes).into_owned()),
    })
}

#[cfg(test)]
#[path = "plugin_bridge_net_test.rs"]
mod tests;
