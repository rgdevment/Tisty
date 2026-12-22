#[cfg(feature = "contract")]
use serde::Deserialize;
use serde::Serialize;

pub const MOST_CHANGES: usize = 200;

#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq)]
#[cfg_attr(
    feature = "contract",
    derive(Deserialize, schemars::JsonSchema),
    schemars(description = "What became of a task, by how it stood and how it stands.")
)]
#[serde(rename_all = "kebab-case")]
pub enum Became {
    #[cfg_attr(
        feature = "contract",
        schemars(description = "A task the plugin may read is there now.")
    )]
    Created,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "Something of it changed: read it again.")
    )]
    Changed,
    #[cfg_attr(feature = "contract", schemars(description = "It was closed as done."))]
    Closed,
    #[cfg_attr(feature = "contract", schemars(description = "It is open again."))]
    Reopened,
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "It was deleted, hidden or dropped, or left what the plugin may read; never which."
        )
    )]
    Removed,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[cfg_attr(
    feature = "contract",
    derive(Deserialize, schemars::JsonSchema),
    schemars(description = "One task that changed.")
)]
pub struct TaskChange {
    #[cfg_attr(feature = "contract", schemars(description = "The id of the task."))]
    pub id: String,
    #[cfg_attr(feature = "contract", schemars(description = "What became of it."))]
    pub change: Became,
}
