use jiff::civil::{Date, DateTime};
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

/// What takes a single line, as the title of a task.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Line<const MOST: usize>(Text<MOST>);

impl<const MOST: usize> Line<MOST> {
    pub fn as_str(&self) -> &str {
        self.0.as_str()
    }

    pub fn into_string(self) -> String {
        self.0.into_string()
    }
}

impl<'de, const MOST: usize> Deserialize<'de> for Line<MOST> {
    fn deserialize<D: Deserializer<'de>>(from: D) -> Result<Self, D::Error> {
        let said = Text::deserialize(from)?;
        match said.as_str().chars().any(char::is_control) {
            true => Err(D::Error::custom("line")),
            false => Ok(Self(said)),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sought<const MOST: usize>(String);

impl<const MOST: usize> Sought<MOST> {
    pub fn into_string(self) -> String {
        self.0
    }
}

impl<'de, const MOST: usize> Deserialize<'de> for Sought<MOST> {
    fn deserialize<D: Deserializer<'de>>(from: D) -> Result<Self, D::Error> {
        let said = String::deserialize(from)?;
        match said.chars().count() <= MOST {
            true => Ok(Self(said)),
            false => Err(D::Error::custom("long")),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Count<const MOST: usize>(pub usize);

impl<'de, const MOST: usize> Deserialize<'de> for Count<MOST> {
    fn deserialize<D: Deserializer<'de>>(from: D) -> Result<Self, D::Error> {
        let said = usize::deserialize(from)?;
        match (1..=MOST).contains(&said) {
            true => Ok(Self(said)),
            false => Err(D::Error::custom("count")),
        }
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
        let all = Vec::<T>::deserialize(from)?;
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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Day {
    Whole(Date),
    At(DateTime),
}

impl Day {
    pub fn read(said: &str) -> Option<Self> {
        if shaped(said, "0000-00-00") {
            return Date::strptime("%Y-%m-%d", said).ok().map(Self::Whole);
        }
        shaped(said, "0000-00-00T00:00")
            .then(|| DateTime::strptime("%Y-%m-%dT%H:%M", said).ok())?
            .map(Self::At)
    }
}

fn shaped(said: &str, like: &str) -> bool {
    said.len() == like.len()
        && said
            .bytes()
            .zip(like.bytes())
            .all(|(one, like)| match like {
                b'0' => one.is_ascii_digit(),
                _ => one == like,
            })
}

impl<'de> Deserialize<'de> for Day {
    fn deserialize<D: Deserializer<'de>>(from: D) -> Result<Self, D::Error> {
        let said = String::deserialize(from)?;
        Self::read(&said).ok_or_else(|| D::Error::custom("day"))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WholeDay(pub Date);

impl<'de> Deserialize<'de> for WholeDay {
    fn deserialize<D: Deserializer<'de>>(from: D) -> Result<Self, D::Error> {
        match Day::deserialize(from)? {
            Day::Whole(day) => Ok(Self(day)),
            Day::At(_) => Err(D::Error::custom("day")),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Mark(pub usize);

impl std::fmt::Display for Mark {
    fn fmt(&self, to: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(to)
    }
}

impl<'de> Deserialize<'de> for Mark {
    fn deserialize<D: Deserializer<'de>>(from: D) -> Result<Self, D::Error> {
        let said = String::deserialize(from)?;
        Some(said)
            .filter(|said| said.bytes().all(|one| one.is_ascii_digit()))
            .and_then(|said| said.parse().ok())
            .map(Self)
            .ok_or_else(|| D::Error::custom("mark"))
    }
}

#[cfg(feature = "contract")]
mod schema {
    use std::borrow::Cow;

    use schemars::{JsonSchema, Schema, SchemaGenerator, json_schema};

    use super::{Count, Day, Few, Id, Line, Mark, Sought, Text, WholeDay};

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

    impl<const MOST: usize> JsonSchema for Line<MOST> {
        fn inline_schema() -> bool {
            true
        }

        fn schema_name() -> Cow<'static, str> {
            format!("LineOf{MOST}").into()
        }

        fn json_schema(from: &mut SchemaGenerator) -> Schema {
            Text::<MOST>::json_schema(from)
        }
    }

    impl<const MOST: usize> JsonSchema for Sought<MOST> {
        fn inline_schema() -> bool {
            true
        }

        fn schema_name() -> Cow<'static, str> {
            format!("SoughtUpTo{MOST}").into()
        }

        fn json_schema(_: &mut SchemaGenerator) -> Schema {
            json_schema!({ "type": "string", "maxLength": MOST })
        }
    }

    impl<const MOST: usize> JsonSchema for Count<MOST> {
        fn inline_schema() -> bool {
            true
        }

        fn schema_name() -> Cow<'static, str> {
            format!("CountUpTo{MOST}").into()
        }

        fn json_schema(_: &mut SchemaGenerator) -> Schema {
            json_schema!({ "type": "integer", "minimum": 1, "maximum": MOST })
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

    impl JsonSchema for Day {
        fn inline_schema() -> bool {
            true
        }

        fn schema_name() -> Cow<'static, str> {
            "Day".into()
        }

        fn json_schema(_: &mut SchemaGenerator) -> Schema {
            json_schema!({
                "type": "string",
                "pattern": "^[0-9]{4}-[0-9]{2}-[0-9]{2}(T[0-9]{2}:[0-9]{2})?$",
            })
        }
    }

    impl JsonSchema for WholeDay {
        fn inline_schema() -> bool {
            true
        }

        fn schema_name() -> Cow<'static, str> {
            "WholeDay".into()
        }

        fn json_schema(_: &mut SchemaGenerator) -> Schema {
            json_schema!({ "type": "string", "pattern": "^[0-9]{4}-[0-9]{2}-[0-9]{2}$" })
        }
    }

    impl JsonSchema for Mark {
        fn inline_schema() -> bool {
            true
        }

        fn schema_name() -> Cow<'static, str> {
            "Mark".into()
        }

        fn json_schema(_: &mut SchemaGenerator) -> Schema {
            json_schema!({ "type": "string", "pattern": "^[0-9]{1,15}$" })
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
