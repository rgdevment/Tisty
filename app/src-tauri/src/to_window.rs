use std::collections::BTreeMap;

use serde::Serialize;
use tauri::{Emitter, Runtime};
use tisty_plugin::calls::Partly;
use tisty_plugin::calls::changes::TaskChange;

use crate::answers::carrying::Afoot;
use crate::answers::freeing::Freeing;
use crate::answers::relocating::Wiping;
use crate::answers::storing::Bringing;
use crate::answers::updating::Underway;
use crate::moving::Along;
use crate::sealing::Told;
use crate::viewing::Stirred;

#[derive(Debug, Default, Serialize, PartialEq, Eq)]
pub(crate) struct Saved {
    pub kinds: Vec<&'static str>,
    pub tasks: BTreeMap<String, Partly<TaskChange>>,
    /// The plugins that reach a document or a folder of those saved.
    pub docs: Vec<String>,
}

// Untagged, so each word carries its payload alone, as `app/src/api/events.ts` reads it.
#[derive(Serialize)]
#[serde(untagged)]
pub(crate) enum ToWindow {
    /// The person let assistants in Tisty, or shut them out.
    AgentsDoor,
    AgentsTurned,
    Bringing(Bringing),
    Brought(Option<tisty_session::round::Stuck>),
    BlockWritten(crate::viewing::plugin_window::BlockWritten),
    BlockLeaving(u64),
    PluginCapture(crate::plugin_capture::Handed),
    PluginDoc(crate::plugin_docs::Told),
    /// The process of a frame ended, with the addresses the engine names, or none when it only knows that one is gone.
    PluginFell(Vec<String>),
    PluginItems,
    PluginTask(crate::plugin_tasks::Told),
    PluginTrees,
    PluginRuns(Vec<crate::plugin_bridge::process::going::Going>),
    PluginSettings(String),
    PluginPermission(Option<String>),
    PluginsChanged(crate::viewing::plugin_setup::Changed),
    PluginNotice(crate::plugin_bridge::NoticePressed),
    Calendar,
    Carried(&'static str),
    Carrying(Afoot),
    Chime(&'static str),
    Closing,
    Door {
        door: String,
        again: bool,
    },
    // Said only on one system or behind the relay flag, so unused on the others.
    #[allow(dead_code)]
    Ending(u64),
    Freeing(Freeing),
    /// The guide written after the welcome let the person in, by its cover.
    GuideReady(String),
    #[allow(dead_code)]
    Help,
    #[allow(dead_code)]
    Keeping,
    #[allow(dead_code)]
    PastePlainly,
    #[allow(dead_code)]
    Whole,
    Jotted,
    LinkQuestion,
    Material(bool),
    Moving(Along),
    Parting,
    Rung,
    Brain,
    // Said only behind the plugins flag, so unused while it is off.
    #[allow(dead_code)]
    Saved(Saved),
    #[allow(dead_code)]
    Relayed(&'static str),
    Sealing(Option<Told>),
    ShowDoc(String),
    ShowTask,
    Sow(Option<String>),
    Stirred(Option<Stirred>),
    Told,
    Unstuck,
    Updating(Underway),
    ViewEdit,
    Wiping(Wiping),
    Withdrawn,
}

impl ToWindow {
    pub(crate) const fn name(&self) -> &'static str {
        match self {
            Self::AgentsDoor => "agentsDoor",
            Self::AgentsTurned => "agentsTurned",
            Self::Bringing(_) => "bringing",
            Self::Brought(_) => "brought",
            Self::BlockWritten(_) => "blockWritten",
            Self::BlockLeaving(_) => "blockLeaving",
            Self::PluginCapture(_) => "pluginCapture",
            Self::PluginDoc(_) => "pluginDoc",
            Self::PluginFell(_) => "pluginFell",
            Self::PluginItems => "pluginItems",
            Self::PluginTask(_) => "pluginTask",
            Self::PluginTrees => "pluginTrees",
            Self::PluginRuns(_) => "pluginRuns",
            Self::PluginSettings(_) => "pluginSettings",
            Self::PluginPermission(_) => "pluginPermission",
            Self::PluginsChanged(_) => "pluginsChanged",
            Self::PluginNotice(_) => "pluginNotice",
            Self::Calendar => "calendar",
            Self::Carried(_) => "carried",
            Self::Carrying(_) => "carrying",
            Self::Chime(_) => "chime",
            Self::Closing => "closing",
            Self::Door { .. } => "door",
            Self::Ending(_) => "ending",
            Self::Freeing(_) => "freeing",
            Self::GuideReady(_) => "guideReady",
            Self::Help => "help",
            Self::Keeping => "keeping",
            Self::PastePlainly => "paste-plainly",
            Self::Whole => "whole",
            Self::Jotted => "jotted",
            Self::LinkQuestion => "linkquestion",
            Self::Material(_) => "material",
            Self::Moving(_) => "moving",
            Self::Parting => "parting",
            Self::Rung => "rung",
            Self::Brain => "brain",
            Self::Saved(_) => "saved",
            Self::Relayed(_) => "relayed",
            Self::Sealing(_) => "sealing",
            Self::ShowDoc(_) => "showdoc",
            Self::ShowTask => "showtask",
            Self::Sow(_) => "sow",
            Self::Stirred(_) => "stirred",
            Self::Told => "told",
            Self::Unstuck => "unstuck",
            Self::Updating(_) => "updating",
            Self::ViewEdit => "view-edit",
            Self::Wiping(_) => "wiping",
            Self::Withdrawn => "withdrawn",
        }
    }

    pub(crate) fn everywhere<R: Runtime>(&self, by: &impl Emitter<R>) -> tauri::Result<()> {
        by.emit(self.name(), self)
    }

    pub(crate) fn to<R: Runtime>(&self, by: &impl Emitter<R>, label: &str) -> tauri::Result<()> {
        by.emit_to(label, self.name(), self)
    }
}

#[cfg(test)]
#[path = "to_window_test.rs"]
mod tests;
