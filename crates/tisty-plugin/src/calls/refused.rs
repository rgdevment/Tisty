use serde::Serialize;

pub const FOLDERS: &str = "folders";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum By {
    Person,
    System,
    Nowhere,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Ask {
    Now,
    Settings,
    Never,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Lacks {
    pub by: By,
    pub permission: &'static str,
    pub ask: Ask,
}

impl Lacks {
    pub const fn code(self) -> &'static str {
        match self.by {
            By::Person => "denied",
            By::System => "barred",
            By::Nowhere => "absent",
        }
    }

    pub const fn system(ask: Ask) -> Self {
        Self {
            by: By::System,
            permission: FOLDERS,
            ask,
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

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Why {
    pub code: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Refused {
    Unknown,
    Denied,
    Invalid,
    Busy,
    Cancelled,
    Unapproved,
    Missing,
    TooBig,
    Unfit,
    Changed,
    Full,
    Failed,
    Closed,
    Locked,
    Behind,
    Lacks(Lacks),
    Told(&'static Refused, Why),
}

impl Refused {
    pub fn code(&self) -> String {
        self.word().to_owned()
    }

    pub fn word(&self) -> &'static str {
        match self {
            Self::Unknown => "unknown",
            Self::Denied => "denied",
            Self::Invalid => "invalid",
            Self::Busy => "busy",
            Self::Cancelled => "cancelled",
            Self::Unapproved => "unapproved",
            Self::Missing => "missing",
            Self::TooBig => "too-big",
            Self::Unfit => "unfit",
            Self::Changed => "changed",
            Self::Full => "full",
            Self::Failed => "failed",
            Self::Closed => "closed",
            Self::Locked => "locked",
            Self::Behind => "behind",
            Self::Lacks(lacks) => lacks.code(),
            Self::Told(refused, _) => refused.word(),
        }
    }
}
