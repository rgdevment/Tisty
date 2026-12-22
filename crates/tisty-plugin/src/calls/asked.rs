use std::fmt;

use serde::de::{DeserializeSeed, Deserializer, Error, IntoDeserializer, MapAccess, Visitor};
use serde::forward_to_deserialize_any;
use serde_json::{Map, Value};

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Wrong {
    pub field: Option<String>,
}

impl Wrong {
    pub fn at(field: &str) -> Self {
        Self {
            field: Some(field.to_owned()),
        }
    }
}

impl fmt::Display for Wrong {
    fn fmt(&self, to: &mut fmt::Formatter<'_>) -> fmt::Result {
        to.write_str(self.field.as_deref().unwrap_or("arguments"))
    }
}

impl std::error::Error for Wrong {}

impl Error for Wrong {
    fn custom<T: fmt::Display>(_: T) -> Self {
        Self::default()
    }

    fn unknown_field(field: &str, _: &'static [&'static str]) -> Self {
        Self::at(field)
    }

    fn missing_field(field: &'static str) -> Self {
        Self::at(field)
    }
}

pub struct Asked<'a> {
    left: serde_json::map::Iter<'a>,
    at: Option<(&'a str, &'a Value)>,
}

impl<'a> Asked<'a> {
    pub fn of(args: &'a Map<String, Value>) -> Self {
        Self {
            left: args.iter(),
            at: None,
        }
    }
}

impl<'de> Deserializer<'de> for Asked<'de> {
    type Error = Wrong;

    fn deserialize_any<V: Visitor<'de>>(self, to: V) -> Result<V::Value, Wrong> {
        to.visit_map(self)
    }

    forward_to_deserialize_any! {
        bool i8 i16 i32 i64 i128 u8 u16 u32 u64 u128 f32 f64 char str string bytes byte_buf option
        unit unit_struct newtype_struct seq tuple tuple_struct map struct enum identifier ignored_any
    }
}

impl<'de> MapAccess<'de> for Asked<'de> {
    type Error = Wrong;

    fn next_key_seed<K: DeserializeSeed<'de>>(&mut self, to: K) -> Result<Option<K::Value>, Wrong> {
        self.at = self.left.next().map(|(name, value)| (name.as_str(), value));
        self.at
            .map(|(name, _)| to.deserialize(name.into_deserializer()))
            .transpose()
    }

    fn next_value_seed<V: DeserializeSeed<'de>>(&mut self, to: V) -> Result<V::Value, Wrong> {
        let (name, value) = self.at.take().ok_or_else(Wrong::default)?;
        to.deserialize(value).map_err(|_| Wrong::at(name))
    }
}
