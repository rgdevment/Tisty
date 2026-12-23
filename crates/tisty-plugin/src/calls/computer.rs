use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::docs::Body;
use super::{Call, Listed, Maybe, Text};

pub const LONGEST_URL: usize = 4_096;
pub const LONGEST_SENT: usize = 500_000;
pub const MOST_HEADERS: usize = 32;

#[derive(Debug, Deserialize)]
#[cfg_attr(feature = "contract", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub struct SyncCheck {}

#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(description = "How this computer syncs.")
)]
#[serde(rename_all = "kebab-case")]
pub enum SyncMode {
    #[cfg_attr(feature = "contract", schemars(description = "Through nothing."))]
    Off,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "Through a folder the person chose.")
    )]
    Folder,
    #[cfg_attr(feature = "contract", schemars(description = "Through the cloud."))]
    Cloud,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(description = "How this computer syncs, and when it last did.")
)]
#[serde(rename_all = "camelCase")]
pub struct SyncState {
    #[cfg_attr(feature = "contract", schemars(description = "How it syncs."))]
    pub mode: SyncMode,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "When it last did, or null when it never has or does not sync.")
    )]
    pub last_at: Option<String>,
}

#[derive(Debug, Deserialize)]
#[cfg_attr(feature = "contract", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub struct PlatformListWsl {}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(description = "A Linux the person has on Windows.")
)]
pub struct WslDistro {
    #[cfg_attr(
        feature = "contract",
        schemars(description = "Its id, which stays when it is renamed.")
    )]
    pub id: String,
    #[cfg_attr(feature = "contract", schemars(description = "What it is called."))]
    pub name: String,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "Whether it is running now. Asking never starts it.")
    )]
    pub running: bool,
}

#[derive(Debug, Clone, Copy, Deserialize, PartialEq, Eq)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(description = "What a request does.")
)]
#[serde(rename_all = "UPPERCASE")]
pub enum Verb {
    Get,
    Head,
    Post,
    Put,
    Patch,
    Delete,
}

#[derive(Debug, Deserialize)]
#[cfg_attr(feature = "contract", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub struct NetworkFetch {
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "An https address, on its own port and with no user in it, of a host the person approved."
        )
    )]
    pub url: Text<LONGEST_URL>,
    #[serde(default)]
    #[cfg_attr(
        feature = "contract",
        schemars(description = "What the request does. Left out, it is GET.")
    )]
    pub method: Maybe<Verb>,
    #[serde(default)]
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "Up to 32 headers. Cookies, the host, the origin, the user agent and how the body travels are Tisty's to say, never the plugin's."
        )
    )]
    pub headers: Maybe<BTreeMap<String, String>>,
    #[serde(default)]
    #[cfg_attr(
        feature = "contract",
        schemars(description = "What to send, up to 500 KB of text. GET and HEAD take none.")
    )]
    pub body: Maybe<String>,
}

#[derive(Debug, Serialize, PartialEq, Eq)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(description = "What a server answered.")
)]
pub struct Fetched {
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "The status it gave. One that says something went wrong there is an answer too, not an error."
        )
    )]
    pub status: u16,
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "Of its headers, only content-type, etag, last-modified, link, location and retry-after."
        )
    )]
    pub headers: BTreeMap<String, String>,
    #[cfg_attr(feature = "contract", schemars(description = "What it said, as text."))]
    pub body: Body,
}

impl Call for SyncCheck {
    const NAME: &'static str = "sync.check";
    type Value = SyncState;
}

impl Call for PlatformListWsl {
    const NAME: &'static str = "platform.listWsl";
    type Value = Listed<WslDistro>;
}

impl Call for NetworkFetch {
    const NAME: &'static str = "network.fetch";
    type Value = Fetched;
}

#[cfg(feature = "contract")]
mod told;
