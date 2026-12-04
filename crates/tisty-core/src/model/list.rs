use serde::{Deserialize, Serialize};
use tisty_platform::{Current, Identity};
use ulid::Ulid;

pub type ListId = Ulid;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct List {
    pub id: ListId,
    pub name: String,
    pub order: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub archived: bool,
}

impl List {
    pub fn new(id: ListId, name: impl Into<String>, order: impl Into<String>) -> Self {
        Self {
            id,
            name: name.into(),
            order: order.into(),
            color: None,
            icon: None,
            archived: false,
        }
    }
}

pub const FIRST: [(&str, &str, &str); 6] = [
    ("work", "work", "blue"),
    ("personal", "star", "amber"),
    ("family", "family", "pink"),
    ("money", "coin", "green"),
    ("health", "health", "red"),
    ("learning", "study", "purple"),
];

pub fn first_lists(code: &str) -> [(&'static str, &'static str, &'static str); 6] {
    FIRST.map(|(key, icon, hue)| {
        (
            crate::i18n::t(code, &format!("core.lists.{key}")),
            icon,
            hue,
        )
    })
}

pub fn a_first_list_named(name: &str) -> Option<(&'static str, &'static str)> {
    FIRST
        .iter()
        .find(|(key, _, _)| crate::i18n::every(&format!("core.lists.{key}")).contains(&name))
        .map(|(_, icon, hue)| (*icon, *hue))
}

pub fn spoken(configured: Option<&str>) -> String {
    configured
        .map(str::to_string)
        .or_else(|| {
            ["LC_ALL", "LC_MESSAGES", "LANG"]
                .iter()
                .find_map(|key| std::env::var(key).ok())
        })
        .or_else(|| Current.language())
        .unwrap_or_default()
}

pub fn sown(code: &str) -> Vec<crate::event::Op> {
    let mut ops = Vec::new();
    let mut order = crate::order::first();
    for (name, icon, hue) in first_lists(code) {
        let id = Ulid::generate();
        ops.push(crate::event::Op::ListAdd {
            id,
            d: crate::event::ListAdd {
                name: name.to_string(),
                order: order.clone(),
                color: None,
            },
        });
        ops.push(crate::event::Op::ListLook {
            id,
            d: crate::event::Look {
                icon: Some(Some(icon.to_string())),
                color: Some(Some(hue.to_string())),
            },
        });
        order = crate::order::after(&order);
    }
    ops
}

#[cfg(test)]
#[path = "list_test.rs"]
mod tests;
