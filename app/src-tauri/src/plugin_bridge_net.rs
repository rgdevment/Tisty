use std::collections::BTreeMap;
use std::io::Read;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use reqwest::header::{HeaderMap, HeaderName, HeaderValue};
use reqwest::{Method as Verb, Url};
use serde::Serialize;
use serde_json::Value;
use tisty_plugin::bridge::{Method, holds};
use tisty_plugin::record::Installed;
use tisty_plugin::share;

use super::{Body, LONGEST_BODY, Refused, cut};
use crate::afar;

// Under the window's own limit for a call, so the plugin hears what happened and not a silence.
const PATIENCE: Duration = Duration::from_secs(8);
const LONGEST_URL: usize = 4096;
const LONGEST_SENT: usize = 500_000;
const MOST_HEADERS: usize = 32;
const LONGEST_HEADER: usize = 4096;
// A character takes four bytes at most, so this never cuts what the body's own limit would keep.
const MOST_READ: u64 = LONGEST_BODY as u64 * 4;

// Far fewer than the bridge's places: servers that never answer must leave room for the calls that stay here.
const MOST_SENDING: usize = 4;
static SENDING: AtomicUsize = AtomicUsize::new(0);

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
        verb: Verb::from_bytes(verb.as_bytes()).map_err(|_| Refused::Invalid)?,
        url,
        headers: headers(args)?,
        body,
        hosts,
    })
}

struct Place(&'static AtomicUsize);

impl Place {
    fn taken(of: &'static AtomicUsize) -> Result<Self, Refused> {
        // Held from here on, so one too many gives its place back as it is refused.
        let place = Self(of);
        match of.fetch_add(1, Ordering::AcqRel) < MOST_SENDING {
            true => Ok(place),
            false => Err(Refused::Busy),
        }
    }
}

impl Drop for Place {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::AcqRel);
    }
}

pub fn fetched(asked: Asked) -> Result<Answered, Refused> {
    let _place = Place::taken(&SENDING)?;
    let hosts = asked.hosts.clone();
    let client = afar::client_kept_to(PATIENCE, move |to| within(&hosts, to))
        .map_err(|_| Refused::Failed)?;
    sent(&client, asked)
}

fn sent(client: &reqwest::blocking::Client, asked: Asked) -> Result<Answered, Refused> {
    let mut request = client.request(asked.verb, asked.url).headers(asked.headers);
    if let Some(body) = asked.body {
        request = request.body(body);
    }
    let answer = request.send().map_err(|_| Refused::Failed)?;
    let status = answer.status().as_u16();
    let headers = TOLD
        .iter()
        .filter_map(|name| {
            let value = answer.headers().get(*name)?.to_str().ok()?;
            Some((*name, value.to_owned()))
        })
        .collect();
    let mut bytes = Vec::new();
    answer
        .take(MOST_READ + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| Refused::Failed)?;
    Ok(Answered {
        status,
        headers,
        body: cut(String::from_utf8_lossy(&bytes).into_owned()),
    })
}

#[cfg(test)]
#[path = "plugin_bridge_net_test.rs"]
mod tests;
