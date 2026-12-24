use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Class {
    Minimal,
    Medium,
    Risky,
    Critical,
}

impl Class {
    pub fn named(said: &str) -> Option<Self> {
        match said {
            "minimal" => Some(Self::Minimal),
            "medium" => Some(Self::Medium),
            "risky" => Some(Self::Risky),
            "critical" => Some(Self::Critical),
            _ => None,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Minimal => "minimal",
            Self::Medium => "medium",
            Self::Risky => "risky",
            Self::Critical => "critical",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Narrowing {
    Nothing,
    OptionalList,
    OptionalFolder,
    RequiredHosts,
    RequiredEvent,
    RequiredType,
}

impl Narrowing {
    /// The field of a permission in the manifest that says what it is narrowed to.
    pub fn field(self) -> Option<&'static str> {
        match self {
            Self::Nothing => None,
            Self::OptionalList => Some("list"),
            Self::OptionalFolder => Some("folder"),
            Self::RequiredHosts => Some("hosts"),
            Self::RequiredEvent => Some("event"),
            Self::RequiredType => Some("kind"),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rule {
    pub id: &'static str,
    pub class: Class,
    pub changes_tisty: bool,
    pub optional_only: bool,
    pub narrowing: Narrowing,
}

const fn rule(id: &'static str, class: Class, narrowing: Narrowing) -> Rule {
    Rule {
        id,
        class,
        changes_tisty: false,
        optional_only: false,
        narrowing,
    }
}

const fn changes_tisty(id: &'static str) -> Rule {
    Rule {
        id,
        class: Class::Critical,
        changes_tisty: true,
        optional_only: false,
        narrowing: Narrowing::Nothing,
    }
}

// Tisty's table, not the author's: an id missing here is unknown and its plugin does not install.
pub const TABLE: &[Rule] = &[
    rule("tasks.read", Class::Minimal, Narrowing::OptionalList),
    rule("tasks.write", Class::Medium, Narrowing::OptionalList),
    rule("tasks.journal", Class::Medium, Narrowing::OptionalList),
    rule("docs.read", Class::Minimal, Narrowing::OptionalFolder),
    rule("docs.private", Class::Risky, Narrowing::RequiredType),
    rule("docs.write", Class::Medium, Narrowing::OptionalFolder),
    // Writes its own fence back with no diff shown first: only the block's text, judged in Rust against what was there.
    rule("blocks.write", Class::Medium, Narrowing::Nothing),
    Rule {
        optional_only: true,
        ..rule("docs.locked", Class::Medium, Narrowing::Nothing)
    },
    rule("links.read", Class::Minimal, Narrowing::Nothing),
    rule("events.hear", Class::Minimal, Narrowing::RequiredEvent),
    rule("store.own", Class::Minimal, Narrowing::Nothing),
    rule("settings.own", Class::Minimal, Narrowing::Nothing),
    rule("libraries.bundled", Class::Minimal, Narrowing::Nothing),
    rule("ui.commands", Class::Minimal, Narrowing::Nothing),
    rule("ui.views", Class::Minimal, Narrowing::Nothing),
    rule("ui.bars", Class::Minimal, Narrowing::Nothing),
    rule("ui.blocks", Class::Minimal, Narrowing::Nothing),
    rule("ui.open", Class::Minimal, Narrowing::Nothing),
    rule(crate::sheets::OWN, Class::Medium, Narrowing::RequiredType),
    rule(crate::sheets::OTHERS, Class::Risky, Narrowing::RequiredType),
    // The rows of a folder of Tisty's own: drawn by Tisty, with words the manifest declares.
    rule(crate::trees::PERMISSION, Class::Minimal, Narrowing::Nothing),
    rule("ui.copy", Class::Medium, Narrowing::Nothing),
    rule("ui.save", Class::Medium, Narrowing::Nothing),
    rule(crate::cards::PERMISSION, Class::Minimal, Narrowing::Nothing),
    // Handed the words the person confirmed in its own mode of the quick capture; the keys and the field stay Tisty's.
    rule("ui.capture", Class::Risky, Narrowing::Nothing),
    Rule {
        optional_only: true,
        ..rule("notices.show", Class::Medium, Narrowing::Nothing)
    },
    rule("sync.read", Class::Medium, Narrowing::Nothing),
    rule("sync.run", Class::Risky, Narrowing::Nothing),
    rule("sync.linked", Class::Critical, Narrowing::Nothing),
    rule("share.folio", Class::Risky, Narrowing::Nothing),
    rule("share.provider", Class::Risky, Narrowing::Nothing),
    rule("network.fetch", Class::Risky, Narrowing::RequiredHosts),
    rule("mcp.guide", Class::Risky, Narrowing::Nothing),
    rule("mcp.tools", Class::Risky, Narrowing::Nothing),
    rule("mcp.guard", Class::Critical, Narrowing::Nothing),
    rule("linked.status", Class::Medium, Narrowing::Nothing),
    rule("linked.read", Class::Critical, Narrowing::Nothing),
    rule("linked.write", Class::Critical, Narrowing::Nothing),
    rule("linked.resolve", Class::Critical, Narrowing::Nothing),
    rule("agents.read", Class::Medium, Narrowing::Nothing),
    rule("agents.resolve", Class::Critical, Narrowing::Nothing),
    rule("agents.write", Class::Critical, Narrowing::Nothing),
    rule("agents.hooks", Class::Critical, Narrowing::Nothing),
    rule("agents.import", Class::Medium, Narrowing::Nothing),
    Rule {
        optional_only: true,
        ..rule("agents.sessions", Class::Medium, Narrowing::Nothing)
    },
    rule("processes.run", Class::Critical, Narrowing::Nothing),
    rule("platform.wsl", Class::Critical, Narrowing::Nothing),
    rule("editor.inside", Class::Critical, Narrowing::Nothing),
    changes_tisty("settings.tisty"),
    changes_tisty("docs.protect"),
];

pub const EVENTS: &[&str] = &["tasks", "docs", "links", "sync"];

pub fn rule_of(id: &str) -> Option<&'static Rule> {
    TABLE.iter().find(|one| one.id == id)
}

#[cfg(test)]
#[path = "permission_test.rs"]
mod tests;
