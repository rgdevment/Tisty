macro_rules! refusals {
    ($($name:ident = $number:literal, $word:literal, $when:literal;)*) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        pub enum Refused {
            $($name,)*
        }

        impl Refused {
            pub fn code(self) -> String {
                self.word().to_owned()
            }

            pub fn word(self) -> &'static str {
                match self {
                    $(Self::$name => $word,)*
                }
            }
        }

        #[cfg(feature = "contract")]
        impl Refused {
            pub const ALL: &'static [Self] = &[$(Self::$name,)*];

            pub fn number(self) -> i32 {
                match self {
                    $(Self::$name => $number,)*
                }
            }

            pub fn when(self) -> &'static str {
                match self {
                    $(Self::$name => $when,)*
                }
            }
        }
    };
}

refusals! {
    Unknown = -32601, "unknown", "Tisty has no such method.";
    Invalid = -32602, "invalid", "The arguments are not what the method takes.";
    Failed = -32603, "failed", "Tisty could not do it.";
    Denied = 1, "denied", "The plugin lacks the permission, or what it asks for is out of its reach.";
    Busy = 2, "busy", "Too many calls of the plugin are running, or it asks again too soon.";
    Cancelled = 3, "cancelled", "The window let the call go.";
    Closed = 5, "closed", "The person turned assistants off in Settings, Agents, so no plugin writes tasks either.";
    Full = 6, "full", "What the plugin may keep, or do in a day, is at its limit.";
    Unapproved = 7, "unapproved", "The person has not approved that file outside Tisty.";
    Missing = 8, "missing", "What it names is not there.";
    TooBig = 9, "too-big", "It is larger than Tisty takes.";
    Unfit = 10, "unfit", "What it names may not take that change.";
    Changed = 11, "changed", "It changed meanwhile, so nothing was written over it.";
}
