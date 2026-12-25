use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::docs::Body;
use super::{Call, Listed, Maybe, Text};

pub const LONGEST_URL: usize = 4_096;
pub const LONGEST_SENT: usize = 500_000;
pub const MOST_HEADERS: usize = 32;
const LONGEST_SETTING: usize = 40;
const LONGEST_NAME: usize = 200;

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

// Closed: a server says back what it finds in other headers, in its errors above all, and the plugin would read it there.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(
        description = "A header that servers read a key from. In any other, one could tell it back."
    )
)]
#[serde(rename_all = "kebab-case")]
pub enum SecretHeader {
    Authorization,
    ApiKey,
    DdApiKey,
    OcpApimSubscriptionKey,
    PrivateToken,
    XAccessToken,
    XApiKey,
    XAuthToken,
    XFigmaToken,
    XGoogApiKey,
    XRapidapiKey,
    XRedmineApiKey,
    XShopifyAccessToken,
    XSubscriptionToken,
    XVaultToken,
    XiApiKey,
}

impl SecretHeader {
    pub const fn name(self) -> &'static str {
        match self {
            Self::Authorization => "authorization",
            Self::ApiKey => "api-key",
            Self::DdApiKey => "dd-api-key",
            Self::OcpApimSubscriptionKey => "ocp-apim-subscription-key",
            Self::PrivateToken => "private-token",
            Self::XAccessToken => "x-access-token",
            Self::XApiKey => "x-api-key",
            Self::XAuthToken => "x-auth-token",
            Self::XFigmaToken => "x-figma-token",
            Self::XGoogApiKey => "x-goog-api-key",
            Self::XRapidapiKey => "x-rapidapi-key",
            Self::XRedmineApiKey => "x-redmine-api-key",
            Self::XShopifyAccessToken => "x-shopify-access-token",
            Self::XSubscriptionToken => "x-subscription-token",
            Self::XVaultToken => "x-vault-token",
            Self::XiApiKey => "xi-api-key",
        }
    }
}

#[derive(Debug, Deserialize)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(
        description = "How Tisty sends a secret the person saved, in a header of its own. The plugin names it and never sees it."
    )
)]
#[serde(tag = "as", rename_all = "kebab-case", deny_unknown_fields)]
pub enum SecretSent {
    #[cfg_attr(
        feature = "contract",
        schemars(description = "In authorization, after the word Bearer.")
    )]
    Bearer {
        #[cfg_attr(
            feature = "contract",
            schemars(description = "The id of a secret in the manifest's settings.")
        )]
        setting: Text<LONGEST_SETTING>,
    },
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "In authorization, as the password of a user, after the word Basic."
        )
    )]
    Basic {
        #[cfg_attr(
            feature = "contract",
            schemars(description = "The id of a secret in the manifest's settings.")
        )]
        setting: Text<LONGEST_SETTING>,
        #[cfg_attr(
            feature = "contract",
            schemars(description = "Whose password it is, with no colon in it.")
        )]
        user: Text<LONGEST_NAME>,
    },
    #[cfg_attr(
        feature = "contract",
        schemars(description = "As the whole of a header.")
    )]
    Header {
        #[cfg_attr(
            feature = "contract",
            schemars(description = "The id of a secret in the manifest's settings.")
        )]
        setting: Text<LONGEST_SETTING>,
        name: SecretHeader,
    },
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
            description = "Up to 32 headers. Cookies, the host, the origin, the user agent and how the body travels are Tisty's to say, never the plugin's. Beside a secret, neither are Range and If-Range."
        )
    )]
    pub headers: Maybe<BTreeMap<String, String>>,
    #[serde(default)]
    #[cfg_attr(
        feature = "contract",
        schemars(description = "What to send, up to 500 KB of text. GET and HEAD take none.")
    )]
    pub body: Maybe<String>,
    #[serde(default)]
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "A secret of the plugin's settings to send with it. Only to the host that setting names, and a redirect to another is not followed. Where the answer repeats one of 20 characters or more, Tisty puts [secret] in its place."
        )
    )]
    pub secret: Maybe<SecretSent>,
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
