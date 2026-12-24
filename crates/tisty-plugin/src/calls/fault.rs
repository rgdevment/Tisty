use serde::Serialize;
use serde::ser::{SerializeStruct, Serializer};
use serde_json::Value;

use super::asked::Wrong;
use super::{LacksData, Refused};

/// What Tisty itself would tell the person. The window makes the words of it, and the plugin only gets those.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Reason {
    pub code: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Fault {
    pub why: Refused,
    pub data: Option<Value>,
    pub reason: Option<Reason>,
}

impl Fault {
    pub fn with(why: Refused, data: Value) -> Self {
        Self {
            why,
            data: Some(data),
            reason: None,
        }
    }

    pub fn because(why: Refused, reason: Reason) -> Self {
        Self {
            reason: Some(reason),
            ..Self::from(why)
        }
    }

    pub fn invalid(field: &str) -> Self {
        Self::from(Wrong::at(field))
    }

    pub fn changed(print: String) -> Self {
        Self {
            data: serde_json::to_value(ChangedData { print }).ok(),
            ..Self::from(Refused::Changed)
        }
    }
}

#[derive(Debug, Serialize)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(description = "What comes with an invalid call.")
)]
pub struct InvalidData {
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "The argument that is missing, unknown, or not what the method takes."
        )
    )]
    pub field: String,
}

#[derive(Debug, Serialize)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(
        description = "What comes with a write on a document that says something else by now."
    )
)]
pub struct ChangedData {
    #[cfg_attr(
        feature = "contract",
        schemars(description = "Names what the document says now.")
    )]
    pub print: String,
}

#[derive(Debug, Serialize)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(description = "What a plugin says with words it did not keep.")
)]
pub struct UnfitData {
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "Why, on one line of up to 200 characters. Only a plugin sends it, in answer to capture.keep."
        )
    )]
    pub reason: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(description = "Why what a call names does not admit it.")
)]
#[serde(rename_all = "kebab-case")]
pub enum Cause {
    #[cfg_attr(
        feature = "contract",
        schemars(description = "Its text holds a password or a key Tisty knows.")
    )]
    Secret,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "A link lies on the way to the file.")
    )]
    Link,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "The file is not UTF-8 text.")
    )]
    NotText,
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "By what it is, or as it stands, it does not take it. Of a file outside Tisty that the plugin may not read, nothing else is told."
        )
    )]
    Change,
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "The person has saved no secret there, or saved it for another host. Tell them, and offer to open the plugin's settings."
        )
    )]
    Unset,
}

#[derive(Debug, Serialize)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(description = "What comes with a call Tisty finds unfit.")
)]
pub struct CauseData {
    #[cfg_attr(feature = "contract", schemars(description = "Which of them it is."))]
    pub cause: Cause,
}

#[cfg(feature = "contract")]
#[derive(schemars::JsonSchema)]
#[schemars(description = "What comes with every refusal.")]
#[allow(dead_code)]
pub struct SaidData {
    #[schemars(
        description = "Tisty's own words for it, in the person's language, to be shown as they are. Decide on the message, never on these: they change with the language and from one version to another."
    )]
    pub said: String,
}

impl From<Refused> for Fault {
    fn from(why: Refused) -> Self {
        match why {
            Refused::Lacks(lacks) => Self {
                why: lacks.why(),
                data: serde_json::to_value(LacksData { lacks }).ok(),
                reason: None,
            },
            Refused::For(cause) => Self {
                why: Refused::Unfit,
                data: serde_json::to_value(CauseData { cause }).ok(),
                reason: None,
            },
            Refused::Unfit => Self::from(Refused::For(Cause::Change)),
            why => Self {
                why,
                data: None,
                reason: None,
            },
        }
    }
}

impl From<Wrong> for Fault {
    fn from(wrong: Wrong) -> Self {
        Self {
            why: Refused::Invalid,
            data: wrong
                .field
                .and_then(|field| serde_json::to_value(InvalidData { field }).ok()),
            reason: None,
        }
    }
}

impl PartialEq<Refused> for Fault {
    fn eq(&self, why: &Refused) -> bool {
        let told = Self::from(*why);
        self.why == told.why && (told.data.is_none() || self.data == told.data)
    }
}

impl Serialize for Fault {
    fn serialize<S: Serializer>(&self, to: S) -> Result<S::Ok, S::Error> {
        let more = usize::from(self.data.is_some()) + usize::from(self.reason.is_some());
        let mut said = to.serialize_struct("Fault", 2 + more)?;
        said.serialize_field("code", &self.why.number())?;
        said.serialize_field("message", self.why.word())?;
        if let Some(data) = &self.data {
            said.serialize_field("data", data)?;
        }
        if let Some(reason) = &self.reason {
            said.serialize_field("reason", reason)?;
        }
        said.end()
    }
}
