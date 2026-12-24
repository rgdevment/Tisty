use serde::Serialize;

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(
        rename = "ListOf{T}",
        description = "One page of a list that can be read to its end."
    )
)]
pub struct Listed<T> {
    #[cfg_attr(feature = "contract", schemars(description = "What this page holds."))]
    pub items: Vec<T>,
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "What to send back as after for the page that follows, or null when this is the last. A call that takes no after gives its whole list, and this is null. If one ever comes in pages, it will be only for a plugin that asks for them."
        )
    )]
    pub next: Option<String>,
}

impl<T> Listed<T> {
    pub fn whole(items: Vec<T>) -> Self {
        Self { items, next: None }
    }
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(
        rename = "SomeOf{T}",
        description = "What fits of a list that is not read to its end."
    )
)]
pub struct Partly<T> {
    #[cfg_attr(feature = "contract", schemars(description = "What fits."))]
    pub items: Vec<T>,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "Whether there was more than fits; never how much.")
    )]
    pub more: bool,
}

#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(description = "What the person said when Tisty asked them.")
)]
#[serde(rename_all = "kebab-case")]
pub enum Answer {
    Done,
    Declined,
}

#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(description = "How a question to the person ended.")
)]
pub struct Answered {
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "Done when they said yes and it was done; declined when they said no, which is no error. Of a change in Agents, declined too when it could not be done, which Tisty has already told them."
        )
    )]
    pub answer: Answer,
}
