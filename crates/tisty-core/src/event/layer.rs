use std::collections::BTreeSet;
use std::path::PathBuf;

use super::{Event, Op};
use crate::model::TaskId;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Layer {
    Tasks,
    Docs,
}

impl Layer {
    pub const fn name(self) -> &'static str {
        match self {
            Self::Tasks => "tasks",
            Self::Docs => "docs",
        }
    }
}

impl Op {
    /// Exhaustive on purpose: a new operation does not build until it says which layer it writes.
    pub const fn layer(&self) -> Option<Layer> {
        match self {
            Op::TaskAdd { .. }
            | Op::TaskUpdate { .. }
            | Op::TaskDone { .. }
            | Op::TaskReopen { .. }
            | Op::TaskDrop { .. }
            | Op::TaskDelete { .. }
            | Op::TaskHide { .. }
            | Op::TaskShow { .. }
            | Op::TaskMove { .. }
            | Op::TaskDescribe { .. }
            | Op::TaskLog { .. }
            | Op::TaskLogEdit { .. }
            | Op::TaskResolve { .. }
            | Op::TaskUnresolve { .. }
            | Op::TaskReopenAsk { .. }
            | Op::TaskReopenUnask { .. }
            | Op::TaskOwner { .. }
            | Op::TaskOwnerAsk { .. }
            | Op::TaskOwnerUnask { .. }
            | Op::StepAdd { .. }
            | Op::StepDone { .. }
            | Op::StepUndone { .. }
            | Op::StepSaid { .. }
            | Op::StepUnsaid { .. }
            | Op::StepText { .. }
            | Op::StepRemove { .. }
            | Op::TaskPaged { .. }
            | Op::StepReorder { .. }
            | Op::StepDrop { .. }
            | Op::StepUndrop { .. }
            | Op::TaskRecord { .. }
            | Op::RecordStage { .. }
            | Op::TaskMark { .. }
            | Op::ListAdd { .. }
            | Op::ListRename { .. }
            | Op::ListLook { .. }
            | Op::ListArchive { .. }
            | Op::ListUnarchive { .. }
            | Op::ListDelete { .. } => Some(Layer::Tasks),
            Op::FolderAdd { .. }
            | Op::FolderRename { .. }
            | Op::FolderLook { .. }
            | Op::FolderMove { .. }
            | Op::FolderDelete { .. }
            | Op::FolderArchive { .. }
            | Op::FolderUnarchive { .. }
            | Op::FolderGuard { .. }
            | Op::DocAdd { .. }
            | Op::DocMove { .. }
            | Op::DocSaid { .. }
            | Op::DocDelete { .. }
            | Op::DocArchive { .. }
            | Op::DocUnarchive { .. }
            | Op::DocTrash { .. }
            | Op::DocRestore { .. }
            | Op::DocPurge { .. }
            | Op::DocFlag { .. }
            | Op::DocUnflag { .. }
            | Op::IdeaFlag { .. }
            | Op::IdeaUnflag { .. }
            | Op::DocCompacted { .. }
            | Op::DocUncompacted { .. }
            | Op::DocGist { .. }
            | Op::DocProposal { .. }
            | Op::DocLock { .. }
            | Op::DocUnlock { .. }
            | Op::DocSigned { .. }
            | Op::DocTongue { .. } => Some(Layer::Docs),
            Op::AgentDraft { .. }
            | Op::DiaryAgents { .. }
            | Op::DocPolicy { .. }
            | Op::DocAsk { .. }
            | Op::RelayPass { .. }
            | Op::RelayShow { .. }
            | Op::DeviceJoin { .. }
            | Op::DeviceRemove { .. }
            | Op::DeviceHost { .. }
            | Op::DeviceKey { .. }
            | Op::DeviceRotate { .. }
            | Op::DeviceNamed { .. }
            | Op::Signed { .. }
            | Op::SharingKept { .. }
            | Op::SharingForgotten { .. }
            | Op::AttachKept { .. }
            | Op::AttachLetGo { .. }
            | Op::AttachRetire { .. }
            | Op::StoresJoined { .. }
            | Op::DeviceRelease { .. }
            | Op::CloudSealed { .. }
            | Op::ShareKey { .. }
            | Op::ShareRoot { .. }
            | Op::ShareCertified { .. }
            | Op::ShareRevoked { .. } => None,
        }
    }
}

const MOST_READ: u64 = 4 * 1024 * 1024;

fn lengths(print: &str) -> Vec<(PathBuf, u64)> {
    print
        .split('|')
        .filter_map(|part| {
            let (at, len) = part.rsplit_once(':')?;
            Some((PathBuf::from(at), len.parse().ok()?))
        })
        .collect()
}

/// What grew between two prints of the store, read only past where each segment stood.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Written {
    pub layers: BTreeSet<Layer>,
    pub tasks: BTreeSet<TaskId>,
    pub unnamed: bool,
}

impl Written {
    fn whole(&mut self) {
        self.layers.extend([Layer::Tasks, Layer::Docs]);
        self.unnamed = true;
    }

    fn took(&mut self, event: &Event) {
        let Some(layer) = event.op.layer() else {
            return;
        };
        self.layers.insert(layer);
        let of_a_list = matches!(
            event.op,
            Op::ListAdd { .. }
                | Op::ListRename { .. }
                | Op::ListLook { .. }
                | Op::ListArchive { .. }
                | Op::ListUnarchive { .. }
                | Op::ListDelete { .. }
        );
        match (layer, event.op.about_whom()) {
            (Layer::Tasks, Some(task)) if !of_a_list => {
                self.tasks.insert(task);
            }
            (Layer::Tasks, _) => self.unnamed = true,
            (Layer::Docs, _) => {}
        }
    }
}

pub fn written_between(before: &str, now: &str) -> Written {
    let was = lengths(before);
    let mut written = Written::default();
    let mut left = MOST_READ;
    for (at, len) in lengths(now) {
        let from = match was.iter().find(|(path, _)| *path == at) {
            Some((_, had)) if *had == len => continue,
            Some((_, had)) if *had < len => *had,
            _ => 0,
        };
        // A segment met whole, as from a machine first joined, is not parsed on the watch's thread: it wrote both.
        if len - from > left {
            written.whole();
            break;
        }
        left -= len - from;
        let Ok(events) = crate::store::read_tail(&at, from) else {
            written.whole();
            continue;
        };
        for event in &events {
            written.took(event);
        }
    }
    written
}

#[cfg(test)]
#[path = "layer_test.rs"]
mod tests;
