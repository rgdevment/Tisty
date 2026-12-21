#[derive(Debug, Clone, Copy, PartialEq, Eq)]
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
}

impl Refused {
    pub fn code(self) -> String {
        self.word().to_owned()
    }

    pub fn word(self) -> &'static str {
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
        }
    }
}
