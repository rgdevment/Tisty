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

impl Fault {
    pub fn invalid(field: &str) -> Self {
        Self::from(Wrong::at(field))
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
        match why {
            Refused::Lacks(_) => *self == Self::from(*why),
            _ => self.why == *why,
        }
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
