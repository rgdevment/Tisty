use serde::de::{Deserialize, Deserializer, Error};
use ulid::Ulid;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Text<const MOST: usize>(String);

impl<const MOST: usize> Text<MOST> {
    pub fn as_str(&self) -> &str {
        &self.0
    }

    pub fn into_string(self) -> String {
        self.0
    }
}

pub fn plain(said: &str) -> bool {
    !said
        .chars()
        .any(|c| c.is_control() && c != '\n' && c != '\t')
}

fn trimmed(said: &str, most: usize) -> Option<String> {
    let said = said.trim();
    (!said.is_empty() && said.chars().count() <= most && plain(said)).then(|| said.to_owned())
}

impl<'de, const MOST: usize> Deserialize<'de> for Text<MOST> {
    fn deserialize<D: Deserializer<'de>>(from: D) -> Result<Self, D::Error> {
        let said = String::deserialize(from)?;
        trimmed(&said, MOST)
            .map(Self)
            .ok_or_else(|| D::Error::custom("text"))
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Few<T, const MOST: usize>(Vec<T>);

impl<T, const MOST: usize> Default for Few<T, MOST> {
    fn default() -> Self {
        Self(Vec::new())
    }
}

impl<T, const MOST: usize> IntoIterator for Few<T, MOST> {
    type Item = T;
    type IntoIter = std::vec::IntoIter<T>;

    fn into_iter(self) -> Self::IntoIter {
        self.0.into_iter()
    }
}

impl<'de, T: Deserialize<'de>, const MOST: usize> Deserialize<'de> for Few<T, MOST> {
    fn deserialize<D: Deserializer<'de>>(from: D) -> Result<Self, D::Error> {
        let all = Option::<Vec<T>>::deserialize(from)?.unwrap_or_default();
        if all.len() > MOST {
            return Err(D::Error::custom("many"));
        }
        Ok(Self(all))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Id(pub Ulid);

impl<'de> Deserialize<'de> for Id {
    fn deserialize<D: Deserializer<'de>>(from: D) -> Result<Self, D::Error> {
        let said = String::deserialize(from)?;
        said.parse().map(Self).map_err(|_| D::Error::custom("id"))
    }
}

#[cfg(feature = "contract")]
mod schema {
    use std::borrow::Cow;

    use schemars::{JsonSchema, Schema, SchemaGenerator, json_schema};

    use super::{Few, Id, Text};

    impl<const MOST: usize> JsonSchema for Text<MOST> {
        fn inline_schema() -> bool {
            true
        }

        fn schema_name() -> Cow<'static, str> {
            format!("TextOf{MOST}").into()
        }

        fn json_schema(_: &mut SchemaGenerator) -> Schema {
            json_schema!({ "type": "string", "minLength": 1, "maxLength": MOST })
        }
    }

    impl<T: JsonSchema, const MOST: usize> JsonSchema for Few<T, MOST> {
        fn inline_schema() -> bool {
            true
        }

        fn schema_name() -> Cow<'static, str> {
            format!("{}UpTo{MOST}", T::schema_name()).into()
        }

        fn json_schema(made: &mut SchemaGenerator) -> Schema {
            json_schema!({ "type": "array", "maxItems": MOST, "items": made.subschema_for::<T>() })
        }
    }

    impl JsonSchema for Id {
        fn inline_schema() -> bool {
            true
        }

        fn schema_name() -> Cow<'static, str> {
            "Id".into()
        }

        fn json_schema(_: &mut SchemaGenerator) -> Schema {
            json_schema!({ "type": "string", "pattern": "^[0-7][0-9A-HJKMNP-TV-Za-hjkmnp-tv-z]{25}$" })
        }
    }
}
