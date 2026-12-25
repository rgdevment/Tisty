use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::json;

use super::Call;
use super::changes::TaskChange;
use super::contract::{Described, Example, Text, Who};

const ANSWERED_WITHIN_MS: u64 = 10_000;

#[derive(Debug, Clone, Copy, Deserialize, JsonSchema)]
#[schemars(description = "What a plugin may hear of.")]
#[serde(rename_all = "kebab-case")]
pub enum EventKind {
    #[schemars(description = "Tasks, their steps, notes and records, and the lists.")]
    Tasks,
    #[schemars(description = "Documents and folders.")]
    Docs,
    #[schemars(description = "What links what.")]
    Links,
    #[schemars(
        description = "A round of the sync brought something, or the person let AI assistants in Tisty or shut them out, as doorOpen tells in agents.check."
    )]
    Sync,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct EventsChanged {
    #[schemars(description = "What kind of thing changed.")]
    pub kind: EventKind,
    #[schemars(
        description = "What changed, of what the plugin may read. With kind tasks they are tasks; with any other kind it comes empty, and a later version may name there what changed of that kind."
    )]
    pub items: Vec<TaskChange>,
    #[schemars(description = "Whether more changed than is named: read again what you show.")]
    pub more: bool,
}

impl Call for EventsChanged {
    const NAME: &'static str = "events.changed";
    type Value = ();
}

impl Described for EventsChanged {
    const TEXT: Text = Text {
        summary: "Tells the plugin that something changed, here or on another computer.",
        description: "It says how things ended, not each step, and it opens the page out of sight to say it, save to a plugin with views and no commands, trees, awake or sharing of its own, which hears only in the ones open. Read once when a page opens. Of a kind it may not read it hears nothing, and of documents and folders only when one it may read changed. While the page has not answered one, the next ones of its kind are told together.",
        who: Who::Plugin,
        since: "1.0",
        result: "nothing",
        refusals: &[],
        limits: &[("timeoutMs", ANSWERED_WITHIN_MS)],
    };

    fn examples() -> Vec<Example<()>> {
        vec![
            Example {
                name: "A task was closed",
                args: json!({
                    "kind": "tasks",
                    "items": [{ "id": "01JH2Z8Q4W3N7RV5KX0M9TCDEF", "change": "closed" }],
                    "more": false,
                }),
                value: (),
            },
            Example {
                name: "Some document changed",
                args: json!({ "kind": "docs", "items": [], "more": true }),
                value: (),
            },
        ]
    }
}
