use crate::manifest::{DIARY, Reach, Root};
use crate::record::{Grant, Installed};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Method {
    TasksList,
    TasksGet,
    DocsList,
    DocsGet,
    LinksGetNetwork,
    LinksGetCard,
    LinksGetFile,
    LinksGetPreview,
    StoreGet,
    StoreSet,
    StoreDelete,
    StoreList,
    PlatformListWsl,
    SyncCheck,
    NetworkFetch,
    TasksCreate,
    TasksAddNote,
    LinkedList,
    LinkedGet,
    LinkedCheck,
    LinkedAsk,
    LinkedPropose,
    LinkedResolve,
    ProcessesRun,
    SettingsGet,
    AgentsCheck,
    AgentsList,
    AgentsGetWaiting,
    AgentsGetReaders,
    AgentsPlanSkill,
    AgentsGetMeters,
    TasksSearch,
    TasksListLists,
    DocsListFolders,
    DocsSearch,
    DocsListBlocks,
    AgentsGet,
    AgentsGetDiff,
    AgentsGetCopy,
    AgentsKeep,
    AgentsSetHere,
    AgentsAddLead,
    AgentsCreateRule,
    AgentsCopyRule,
    AgentsCreateSkill,
    AgentsMoveSkill,
    AgentsListHooks,
    AgentsGetHook,
    AgentsCreateHook,
    AgentsSetHook,
    AgentsRunHook,
    AgentsSetHookEntry,
    AgentsOpenImport,
    DocsUpdate,
    DocsAppend,
    DocsAddEntry,
    DocsCreate,
    DocsUnflag,
    DocsMoveEntry,
    TasksListRecords,
    TasksListNotes,
    AgentsListSessions,
    NoticesShow,
    UiSetItems,
    TreeShow,
}

pub const METHODS: &[(&str, Method)] = &[
    ("tasks.list", Method::TasksList),
    ("tasks.get", Method::TasksGet),
    ("docs.list", Method::DocsList),
    ("docs.get", Method::DocsGet),
    ("links.getNetwork", Method::LinksGetNetwork),
    ("links.getCard", Method::LinksGetCard),
    ("links.getFile", Method::LinksGetFile),
    ("links.getPreview", Method::LinksGetPreview),
    ("store.get", Method::StoreGet),
    ("store.set", Method::StoreSet),
    ("store.delete", Method::StoreDelete),
    ("store.list", Method::StoreList),
    ("platform.listWsl", Method::PlatformListWsl),
    ("sync.check", Method::SyncCheck),
    ("network.fetch", Method::NetworkFetch),
    ("tasks.create", Method::TasksCreate),
    ("tasks.addNote", Method::TasksAddNote),
    ("linked.list", Method::LinkedList),
    ("linked.get", Method::LinkedGet),
    ("linked.check", Method::LinkedCheck),
    ("linked.ask", Method::LinkedAsk),
    ("linked.propose", Method::LinkedPropose),
    ("linked.resolve", Method::LinkedResolve),
    ("processes.run", Method::ProcessesRun),
    ("settings.get", Method::SettingsGet),
    ("agents.check", Method::AgentsCheck),
    ("agents.list", Method::AgentsList),
    ("agents.getWaiting", Method::AgentsGetWaiting),
    ("agents.getReaders", Method::AgentsGetReaders),
    ("agents.planSkill", Method::AgentsPlanSkill),
    ("agents.getMeters", Method::AgentsGetMeters),
    ("tasks.search", Method::TasksSearch),
    ("tasks.listLists", Method::TasksListLists),
    ("docs.listFolders", Method::DocsListFolders),
    ("docs.search", Method::DocsSearch),
    ("docs.listBlocks", Method::DocsListBlocks),
    ("agents.get", Method::AgentsGet),
    ("agents.getDiff", Method::AgentsGetDiff),
    ("agents.getCopy", Method::AgentsGetCopy),
    ("agents.keep", Method::AgentsKeep),
    ("agents.setHere", Method::AgentsSetHere),
    ("agents.addLead", Method::AgentsAddLead),
    ("agents.createRule", Method::AgentsCreateRule),
    ("agents.copyRule", Method::AgentsCopyRule),
    ("agents.createSkill", Method::AgentsCreateSkill),
    ("agents.moveSkill", Method::AgentsMoveSkill),
    ("agents.listHooks", Method::AgentsListHooks),
    ("agents.getHook", Method::AgentsGetHook),
    ("agents.createHook", Method::AgentsCreateHook),
    ("agents.setHook", Method::AgentsSetHook),
    ("agents.runHook", Method::AgentsRunHook),
    ("agents.setHookEntry", Method::AgentsSetHookEntry),
    ("agents.openImport", Method::AgentsOpenImport),
    ("docs.update", Method::DocsUpdate),
    ("docs.append", Method::DocsAppend),
    ("docs.addEntry", Method::DocsAddEntry),
    ("docs.create", Method::DocsCreate),
    ("docs.unflag", Method::DocsUnflag),
    ("docs.moveEntry", Method::DocsMoveEntry),
    ("tasks.listRecords", Method::TasksListRecords),
    ("tasks.listNotes", Method::TasksListNotes),
    ("agents.listSessions", Method::AgentsListSessions),
    ("notices.show", Method::NoticesShow),
    ("ui.setItems", Method::UiSetItems),
    (
        <crate::calls::trees::TreeShow as crate::calls::Call>::NAME,
        Method::TreeShow,
    ),
];

// What a frame may call that the window answers by itself, each with the permission that opens it.
pub const WINDOW_METHODS: &[(&str, &str)] = &[
    ("ui.open", "ui.open"),
    ("ui.copy", "ui.copy"),
    ("ui.save", "ui.save"),
    ("ui.leave", "ui.views"),
    ("sync.run", "sync.run"),
    ("block.get", "ui.blocks"),
    ("block.resize", "ui.blocks"),
    ("block.open", "ui.blocks"),
    ("block.setDrawing", "ui.blocks"),
    ("block.propose", "ui.blocks"),
    ("block.hold", "ui.blocks"),
    ("block.update", "blocks.write"),
    ("sheet.hold", crate::sheets::OWN),
    ("sheet.resize", crate::sheets::OWN),
    ("card.resize", "ui.cards"),
    ("card.openMenu", "ui.cards"),
    ("card.copyPath", "ui.cards"),
];

pub const FREE: &[&str] = &["permissions.check", "permissions.ask"];

pub const PLUGIN_METHODS: &[(&str, Option<&str>)] = &[
    ("ping", None),
    ("look.changed", None),
    ("settings.changed", Some("settings.own")),
    ("command.run", Some("ui.commands")),
    ("capture.keep", Some("ui.capture")),
    ("events.changed", Some("events.hear")),
    ("permissions.changed", None),
    ("block.changed", Some("ui.blocks")),
    ("block.decided", Some("ui.blocks")),
    ("block.draw", Some("ui.blocks")),
    ("sheet.changed", Some(crate::sheets::OWN)),
    ("card.changed", Some(crate::cards::PERMISSION)),
    ("share.create", Some("share.provider")),
    ("share.renew", Some("share.provider")),
    ("share.delete", Some("share.provider")),
    ("share.check", Some("share.provider")),
];

// Any of them may ask the person for the files it needs: none does anything before that yes.
pub const LINKED: &[&str] = &[
    "linked.status",
    "linked.read",
    "linked.write",
    "linked.resolve",
];

const READ: &str = "docs.read";
const WRITE: &str = "docs.write";
pub const LOCKED: &str = "docs.locked";
pub const PRIVATE: &str = "docs.private";

// Served by the window itself, never as bridge methods.
// A round a plugin asks for is set out by the window, so it is told and settled as any other.
pub const IN_WINDOW: &[&str] = &[
    "ui.commands",
    "ui.views",
    "ui.blocks",
    "ui.open",
    "ui.copy",
    crate::cards::PERMISSION,
    "sync.run",
];

// Served outside the bridge too: the window tells a plugin the saves it may hear and asks it to share what the person
// sends through it, the MCP reads its guide to agents, a block's own window writes its fence back and a frame saves
// a file, through commands that judge the grant themselves.
pub const ELSEWHERE: &[&str] = &[
    "events.hear",
    "mcp.guide",
    "blocks.write",
    "ui.save",
    "share.provider",
    // Judged where the capture hands the words over, before any frame sees them.
    crate::capture::PERMISSION,
    crate::sheets::OWN,
    crate::sheets::OTHERS,
    // Opens no call: it only tells the person what the package brings.
    "libraries.bundled",
];

pub const NOT_YET: &[&str] = &[
    "docs.protect",
    "sync.linked",
    "share.folio",
    "mcp.tools",
    "mcp.guard",
    "editor.inside",
    "settings.tisty",
];

pub fn served(permission: &str) -> bool {
    !NOT_YET.contains(&permission)
}

impl Method {
    pub fn named(said: &str) -> Option<Self> {
        METHODS
            .iter()
            .find(|(name, _)| *name == said)
            .map(|(_, method)| *method)
    }

    pub const fn permission(self) -> &'static str {
        match self {
            Self::TasksList | Self::TasksGet | Self::TasksListLists | Self::TasksSearch => {
                "tasks.read"
            }
            Self::DocsList
            | Self::DocsGet
            | Self::DocsListFolders
            | Self::DocsSearch
            | Self::DocsListBlocks => READ,
            // A file is seen only beside a task or a document the network shows.
            Self::LinksGetNetwork
            | Self::LinksGetCard
            | Self::LinksGetFile
            | Self::LinksGetPreview => "links.read",
            Self::StoreGet | Self::StoreSet | Self::StoreDelete | Self::StoreList => {
                crate::own::PERMISSION
            }
            Self::PlatformListWsl => "platform.wsl",
            Self::SyncCheck => "sync.read",
            Self::NetworkFetch => crate::share::NETWORK,
            Self::TasksCreate | Self::TasksAddNote => "tasks.write",
            Self::LinkedList | Self::LinkedGet => "linked.read",
            // The least of them: any linked permission opens it, as `holds_linked` judges.
            Self::LinkedCheck | Self::LinkedAsk => "linked.status",
            Self::LinkedPropose => "linked.write",
            Self::LinkedResolve => "linked.resolve",
            Self::ProcessesRun => "processes.run",
            Self::SettingsGet => crate::settings::PERMISSION,
            Self::TasksListRecords | Self::TasksListNotes => "tasks.journal",
            Self::AgentsListSessions => "agents.sessions",
            Self::AgentsCheck
            | Self::AgentsList
            | Self::AgentsGetWaiting
            | Self::AgentsGetReaders
            | Self::AgentsPlanSkill
            | Self::AgentsGetMeters
            | Self::AgentsGet => "agents.read",
            Self::AgentsGetDiff | Self::AgentsGetCopy | Self::AgentsKeep => "agents.resolve",
            Self::AgentsSetHere
            | Self::AgentsAddLead
            | Self::AgentsCreateRule
            | Self::AgentsCopyRule
            | Self::AgentsCreateSkill
            | Self::AgentsMoveSkill => "agents.write",
            Self::AgentsListHooks
            | Self::AgentsGetHook
            | Self::AgentsCreateHook
            | Self::AgentsSetHook
            | Self::AgentsRunHook
            | Self::AgentsSetHookEntry => "agents.hooks",
            Self::AgentsOpenImport => "agents.import",
            Self::DocsUpdate
            | Self::DocsAddEntry
            | Self::DocsAppend
            | Self::DocsCreate
            | Self::DocsUnflag
            | Self::DocsMoveEntry => "docs.write",
            Self::NoticesShow => "notices.show",
            Self::UiSetItems => "ui.bars",
            Self::TreeShow => crate::trees::PERMISSION,
        }
    }

    /// The permission it needs together with its own.
    pub const fn also(self) -> Option<&'static str> {
        match self {
            Self::AgentsOpenImport => None,
            Self::AgentsListSessions | Self::TasksListRecords | Self::TasksListNotes => {
                Some("tasks.read")
            }
            Self::AgentsCheck
            | Self::AgentsList
            | Self::AgentsGetWaiting
            | Self::AgentsGetReaders
            | Self::AgentsPlanSkill
            | Self::AgentsGetMeters
            | Self::AgentsGet
            | Self::AgentsGetDiff
            | Self::AgentsGetCopy
            | Self::AgentsKeep
            | Self::AgentsSetHere
            | Self::AgentsAddLead
            | Self::AgentsCreateRule
            | Self::AgentsCopyRule
            | Self::AgentsCreateSkill
            | Self::AgentsMoveSkill
            | Self::AgentsListHooks
            | Self::AgentsGetHook
            | Self::AgentsCreateHook
            | Self::AgentsSetHook
            | Self::AgentsRunHook
            | Self::AgentsSetHookEntry => Some(READ),
            Self::DocsListBlocks => Some("ui.blocks"),
            _ => None,
        }
    }

    pub fn beside(self) -> Option<&'static str> {
        match self {
            Self::DocsList
            | Self::DocsGet
            | Self::DocsListFolders
            | Self::DocsSearch
            | Self::DocsListBlocks => Some(PRIVATE),
            // An entry in the sidebar or an option in a menu: each is judged by its own.
            Self::UiSetItems => Some("ui.views"),
            _ => None,
        }
    }
}

/// What the person's policy lets other plugins see of a class of documents.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Seen {
    Visible,
    Own,
    Hidden,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Kind<'a> {
    pub seen: Seen,
    pub types: &'a [String],
}

impl Kind<'_> {
    pub const DOC: Self = Self {
        seen: Seen::Visible,
        types: &[],
    };
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Target<'a> {
    Task {
        list: Option<&'a str>,
    },
    Doc {
        folders: &'a [String],
        /// The folder of Tisty's own it is in, wherever the person's folders put it below that one.
        root: Option<Root>,
        held_back: bool,
        kind: Kind<'a>,
    },
}

// Judged on what was loaded, never on what the call said: a task read by id answers for the list it is in.
// The list or folder the person chose wins over the reach the plugin declared.
pub fn reaches(record: &Installed, permission: &str, target: Target<'_>) -> bool {
    let covers = |grant: &Grant| match (&grant.within, &grant.reach, target) {
        (_, Reach::Root(asked), Target::Doc { root, .. }) => root == Some(*asked),
        (Some(chosen), _, Target::Task { list: Some(at) }) => chosen == at,
        (Some(chosen), _, Target::Doc { folders, .. }) => folders.contains(chosen),
        (Some(_), _, _) => false,
        (None, Reach::Everything, _) => true,
        (None, Reach::List(list), Target::Task { list: Some(at) }) => list == at,
        (None, Reach::Folder(folder), Target::Doc { folders, .. }) => folders.contains(folder),
        _ => false,
    };
    let covered = || {
        record
            .granted
            .iter()
            .any(|grant| grant.id == permission && record.within_ceiling(grant) && covers(grant))
    };
    let named = |kind: &String| match permission {
        READ => reads_type(record, kind),
        WRITE => kind == DIARY && writes_the_diary(record),
        _ => false,
    };
    let granted = match target {
        Target::Doc { kind, .. } => match kind.seen {
            Seen::Hidden => false,
            Seen::Own => !kind.types.is_empty() && kind.types.iter().all(named),
            Seen::Visible => covered() || kind.types.iter().any(named),
        },
        Target::Task { .. } => covered(),
    };
    let open = match target {
        Target::Doc {
            held_back: true, ..
        } => unlocks(record),
        _ => true,
    };
    granted && open
}

fn reads_type(record: &Installed, kind: &str) -> bool {
    record.granted.iter().any(|grant| {
        grant.id == PRIVATE
            && record.within_ceiling(grant)
            && matches!(&grant.reach, Reach::Type(one) if one == kind)
    })
}

fn writes_the_diary(record: &Installed) -> bool {
    record.granted.iter().any(|grant| {
        grant.id == WRITE && grant.reach == Reach::Diary && record.within_ceiling(grant)
    })
}

// What the window checks is checked again here: a call reaches Rust only from a frame, and Rust trusts no frame.
pub fn holds(record: &Installed, permission: &str) -> bool {
    record
        .granted
        .iter()
        .any(|grant| grant.id == permission && record.within_ceiling(grant))
}

/// Whether a permission was granted over a folder of Tisty's own, so only then is one looked for.
pub fn reaches_root(record: &Installed, permission: &str) -> bool {
    record
        .granted
        .iter()
        .any(|grant| grant.id == permission && matches!(grant.reach, Reach::Root(_)))
}

pub fn holds_linked(record: &Installed) -> bool {
    LINKED.iter().any(|one| holds(record, one))
}

pub fn unlocks(record: &Installed) -> bool {
    record
        .granted
        .iter()
        .any(|grant| grant.id == LOCKED && record.within_ceiling(grant))
}

#[cfg(test)]
#[path = "bridge_test.rs"]
mod tests;
