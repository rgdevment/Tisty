use super::{Cause, Lacks};

macro_rules! refusals {
    ($($name:ident = $number:literal, $word:literal, $when:literal;)*) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        pub enum Refused {
            $($name,)*
            Lacks(Lacks),
            For(Cause),
        }

        impl Refused {
            pub fn code(self) -> String {
                self.word().to_owned()
            }

            pub fn word(self) -> &'static str {
                match self {
                    $(Self::$name => $word,)*
                    Self::Lacks(lacks) => lacks.why().word(),
                    Self::For(_) => Self::Unfit.word(),
                }
            }

            pub fn number(self) -> i32 {
                match self {
                    $(Self::$name => $number,)*
                    Self::Lacks(lacks) => lacks.why().number(),
                    Self::For(_) => Self::Unfit.number(),
                }
            }
        }

        #[cfg(feature = "contract")]
        impl Refused {
            pub const ALL: &'static [Self] = &[$(Self::$name,)*];

            pub fn when(self) -> &'static str {
                match self {
                    $(Self::$name => $when,)*
                    Self::Lacks(lacks) => lacks.why().when(),
                    Self::For(_) => Self::Unfit.when(),
                }
            }
        }
    };
}

refusals! {
    Unreadable = -32700, "unreadable", "The message is not JSON. Tisty lets the page go.";
    Malformed = -32600, "malformed", "The message is JSON, but no call: it has no method, or no id that serves.";
    Unknown = -32601, "unknown", "Tisty has no such method, or this page may not call it.";
    Invalid = -32602, "invalid", "The arguments are not what the method takes.";
    Failed = -32603, "failed", "Tisty could not do it.";
    Denied = 1, "denied", "A permission is missing, or a click of the person is: data.lacks tells which.";
    Busy = 2, "busy", "Too many calls of the plugin are running, or it asks again too soon.";
    Cancelled = 3, "timeout", "The call took longer than its limit.";
    Stopped = 4, "stopped", "The call was let go before its answer came: its page, its plugin or a permission it ran on is gone.";
    AgentsOff = 5, "agents-off", "The person turned assistants off in Settings, Agents, so no plugin writes tasks either.";
    Full = 6, "full", "What the plugin may keep, or do in a day, is at its limit.";
    Unapproved = 7, "unapproved", "The person has not approved that file outside Tisty.";
    Missing = 8, "missing", "What it names is not there, or is out of the reach of the plugin, which Tisty never tells apart.";
    TooBig = 9, "too-big", "It is larger than Tisty takes, or the whole message is.";
    Unfit = 10, "unfit", "What it names is in reach and does not admit it: data.cause tells why.";
    Changed = 11, "changed", "It changed meanwhile, so nothing was written over it.";
    Locked = 12, "locked", "It is locked, put away or closed.";
    Behind = 13, "behind", "Another computer may hold something newer, or the text has not come down from it yet.";
    Barred = 14, "barred", "The system does not let Tisty through.";
    Absent = 15, "absent", "This system has no such thing.";
    NotRunning = 16, "not-running", "What it names is not running, and Tisty does not start it only to read it.";
}
