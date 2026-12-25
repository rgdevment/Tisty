use serde::Serialize;

use super::Refused;

pub const FOLDERS: &str = "folders";
pub const HOSTS: &str = "hosts";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(description = "Whose yes is missing.")
)]
#[serde(rename_all = "kebab-case")]
pub enum By {
    #[cfg_attr(
        feature = "contract",
        schemars(description = "The person did not give the plugin this permission.")
    )]
    Person,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "The system does not let Tisty through.")
    )]
    System,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "This system has no such thing.")
    )]
    Nowhere,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(description = "Whether it can still be given.")
)]
#[serde(rename_all = "kebab-case")]
pub enum Ask {
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "Tisty can still ask for it. A gesture, the person gives by pressing something."
        )
    )]
    Now,
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "It was said no to, and changes only in Tisty's settings or in the system's own."
        )
    )]
    Settings,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "Nothing the person is asked would give it.")
    )]
    Never,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(description = "What a refused call lacks. Tisty asks for it, never the plugin.")
)]
pub struct Lacks {
    #[cfg_attr(feature = "contract", schemars(description = "Whose yes is missing."))]
    pub by: By,
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "The permission as the manifest names it or one of four others: hosts, a site the person did not approve for the plugin; gesture, a click or a key of the person or a command they ran, right before the call; folders, the files outside Tisty the system keeps to the person; and notifications, the notices of Tisty, turned off by the system or by the person."
        )
    )]
    pub permission: &'static str,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "Whether it can still be given.")
    )]
    pub ask: Ask,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(description = "What comes with a call refused for something it lacks.")
)]
pub struct LacksData {
    #[cfg_attr(feature = "contract", schemars(description = "What it lacks."))]
    pub lacks: Lacks,
}

impl Lacks {
    pub const fn why(self) -> Refused {
        match self.by {
            By::Person => Refused::Denied,
            By::System => Refused::Barred,
            By::Nowhere => Refused::Absent,
        }
    }

    pub const fn system(ask: Ask) -> Self {
        Self {
            by: By::System,
            permission: FOLDERS,
            ask,
        }
    }

    pub const fn host() -> Self {
        Self {
            by: By::Person,
            permission: HOSTS,
            ask: Ask::Never,
        }
    }

    pub const fn nowhere(permission: &'static str) -> Self {
        Self {
            by: By::Nowhere,
            permission,
            ask: Ask::Never,
        }
    }
}
