use serde::Serialize;
use serde::ser::{SerializeStruct, Serializer};
use serde_json::Value;

use super::asked::Wrong;
use super::{LacksData, Refused};

#[derive(Debug, Clone, PartialEq)]
pub struct Fault {
    pub why: Refused,
    pub data: Option<Value>,
}

impl Fault {
    pub fn with(why: Refused, data: Value) -> Self {
        Self {
            why,
            data: Some(data),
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

impl Fault {
    pub fn invalid(field: &str) -> Self {
        Self::from(Wrong::at(field))
    }

    pub fn changed(print: String) -> Self {
        Self {
            why: Refused::Changed,
            data: serde_json::to_value(ChangedData { print }).ok(),
        }
    }
}

impl From<Refused> for Fault {
    fn from(why: Refused) -> Self {
        match why {
            Refused::Lacks(lacks) => Self {
                why: lacks.why(),
                data: serde_json::to_value(LacksData { lacks }).ok(),
            },
            why => Self { why, data: None },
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
        let mut said = to.serialize_struct("Fault", 2 + usize::from(self.data.is_some()))?;
        said.serialize_field("code", &self.why.number())?;
        said.serialize_field("message", self.why.word())?;
        if let Some(data) = &self.data {
            said.serialize_field("data", data)?;
        }
        said.end()
    }
}
