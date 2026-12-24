use serde::Serialize;

use crate::calls::tasks::Priority;

#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(description = "What a node of the links is.")
)]
pub enum NodeKind {
    #[cfg_attr(feature = "contract", schemars(description = "A document."))]
    Doc,
    #[cfg_attr(feature = "contract", schemars(description = "A page of a document."))]
    Page,
    #[cfg_attr(feature = "contract", schemars(description = "A task."))]
    Task,
    #[cfg_attr(feature = "contract", schemars(description = "A tag."))]
    Tag,
    #[cfg_attr(feature = "contract", schemars(description = "A file kept in Tisty."))]
    File,
}

#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(description = "How a task or a document stands.")
)]
pub enum NodeState {
    #[cfg_attr(
        feature = "contract",
        schemars(description = "A task still to do, or a document in use.")
    )]
    Open,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "A task an assistant says is done, waiting for the person.")
    )]
    SaidDone,
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "A task an assistant says is not to be done, waiting for the person."
        )
    )]
    SaidDropped,
    #[cfg_attr(feature = "contract", schemars(description = "A task that was done."))]
    Done,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "A task that was dropped.")
    )]
    Dropped,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "A document that was archived.")
    )]
    Archived,
}

#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(description = "How the days of an open task stand today.")
)]
pub enum Due {
    #[cfg_attr(
        feature = "contract",
        schemars(description = "They are still to come.")
    )]
    Ahead,
    #[cfg_attr(feature = "contract", schemars(description = "It is for today."))]
    Today,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "Its day passed and it has no deadline.")
    )]
    Late,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "Its day came and its deadline is still far.")
    )]
    Underway,
    #[cfg_attr(feature = "contract", schemars(description = "Its deadline is near."))]
    DueSoon,
    #[cfg_attr(feature = "contract", schemars(description = "Its deadline passed."))]
    Overdue,
}

#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(description = "What made Tisty guess that two things go together.")
)]
pub enum GuessedBy {
    #[cfg_attr(feature = "contract", schemars(description = "Words they share."))]
    Words,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "Words they share, one of them misspelt.")
    )]
    Typo,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "Words that mean the same.")
    )]
    Dictionary,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(description = "A node of the links.")
)]
pub struct Node {
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "The id of the node: that of its task, its document or its file, or the name of its tag after a #."
        )
    )]
    pub id: String,
    #[cfg_attr(feature = "contract", schemars(description = "What it is."))]
    pub kind: NodeKind,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "Its title, or its name for a tag or a file.")
    )]
    pub title: String,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "The id of the folder or the list it is in, or null.")
    )]
    pub group: Option<String>,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "How it stands, or null for a tag or a file.")
    )]
    pub state: Option<NodeState>,
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "The day it was last touched, as 2026-12-21, or null when that is not known."
        )
    )]
    pub day: Option<String>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(description = "A folder or a list some node is in.")
)]
pub struct LinkGroup {
    #[cfg_attr(
        feature = "contract",
        schemars(description = "The id of the folder or the list.")
    )]
    pub id: String,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "Its name, as the person sees it.")
    )]
    pub name: String,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "The name of its colour, or null.")
    )]
    pub color: Option<String>,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "Whether it holds what assistants read of themselves.")
    )]
    pub agents: bool,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(description = "How much did not fit.")
)]
pub struct LeftOut {
    #[cfg_attr(feature = "contract", schemars(description = "How many nodes."))]
    pub nodes: usize,
    #[cfg_attr(feature = "contract", schemars(description = "How many links."))]
    pub edges: usize,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(description = "Two nodes Tisty guesses go together, though nobody linked them.")
)]
pub struct Guess {
    #[cfg_attr(
        feature = "contract",
        schemars(description = "The place of one of them in nodes.")
    )]
    pub from: u32,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "The place of the other in nodes.")
    )]
    pub to: u32,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "How sure the guess is, from 0 to 1.")
    )]
    pub score: f64,
    #[cfg_attr(feature = "contract", schemars(description = "The words they share."))]
    pub shared: Vec<String>,
}

#[cfg(feature = "contract")]
#[derive(schemars::JsonSchema)]
#[schemars(inline)]
#[allow(dead_code)]
struct Edge(#[schemars(length(min = 3))] Vec<u32>);

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(description = "The links between what the plugin reaches.")
)]
pub struct Network {
    #[cfg_attr(feature = "contract", schemars(description = "What is linked."))]
    pub nodes: Vec<Node>,
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "The links, each as numbers. The first three are the places in nodes of what links and of what is linked, and the kind, which is 0 for a citation, 1 for a mention, 2 for what holds what, 3 for a tag and 4 for a file it uses. More numbers may follow them in a later version, and a kind you do not know may come: leave them.",
            with = "Vec<Edge>"
        )
    )]
    pub edges: Vec<[u32; 3]>,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "The place in nodes of the one to start beside, or null.")
    )]
    pub near: Option<u32>,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "How much did not fit, or null when all did.")
    )]
    pub left_out: Option<LeftOut>,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "What Tisty guesses goes together.")
    )]
    pub guessed: Vec<Guess>,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "The folders and the lists the nodes are in.")
    )]
    pub groups: Vec<LinkGroup>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(description = "Something beside a task or a document.")
)]
pub struct Near {
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "The id of the node: that of its task, its document or its file, or the name of its tag after a #."
        )
    )]
    pub id: String,
    #[cfg_attr(feature = "contract", schemars(description = "What it is."))]
    pub kind: NodeKind,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "Its title, or its name for a tag or a file.")
    )]
    pub title: String,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "How it stands, or null for a tag or a file.")
    )]
    pub state: Option<NodeState>,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(description = "Something Tisty guesses goes with it.")
)]
pub struct Guessed {
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "The id of the node: that of its task, its document or its file, or the name of its tag after a #."
        )
    )]
    pub id: String,
    #[cfg_attr(feature = "contract", schemars(description = "What it is."))]
    pub kind: NodeKind,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "Its title, or its name for a tag or a file.")
    )]
    pub title: String,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "How it stands, or null.")
    )]
    pub state: Option<NodeState>,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "How sure the guess is, from 0 to 1.")
    )]
    pub score: f64,
    #[cfg_attr(feature = "contract", schemars(description = "The words they share."))]
    pub shared: Vec<String>,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "What made Tisty guess it.")
    )]
    pub method: GuessedBy,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(description = "A file it uses.")
)]
pub struct UsedFile {
    #[cfg_attr(feature = "contract", schemars(description = "The id of the file."))]
    pub id: String,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "The words that show it, or null.")
    )]
    pub shows: Option<String>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(description = "The same document in another language.")
)]
pub struct Tongue {
    #[cfg_attr(feature = "contract", schemars(description = "The language."))]
    pub language: String,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "The id of that document.")
    )]
    pub doc: String,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(description = "From one place to another.")
)]
pub struct Span {
    #[cfg_attr(feature = "contract", schemars(description = "Where it begins."))]
    pub from: usize,
    #[cfg_attr(feature = "contract", schemars(description = "Where it ends."))]
    pub to: usize,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(description = "A heading and what is under it.")
)]
pub struct Section {
    #[cfg_attr(feature = "contract", schemars(description = "What the heading says."))]
    pub title: String,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "How deep it is, from 1.")
    )]
    pub level: usize,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "Its first and its last line, from 1.")
    )]
    pub lines: Span,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "Its first byte, and the one past its last.")
    )]
    pub bytes: Span,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(description = "A line that says something was decided.")
)]
pub struct Decision {
    #[cfg_attr(feature = "contract", schemars(description = "The line, from 1."))]
    pub line: usize,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "What it says. Past 100 characters it is cut and ends in …")
    )]
    pub said: String,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "Whether it is struck out.")
    )]
    pub replaced: bool,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(description = "How many steps a task has.")
)]
pub struct StepsCount {
    #[cfg_attr(feature = "contract", schemars(description = "How many are done."))]
    pub done: usize,
    #[cfg_attr(feature = "contract", schemars(description = "How many there are."))]
    pub total: usize,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "How many an assistant says are done, waiting for the person.")
    )]
    pub said_done: usize,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(
        description = "A task or a document with what is beside it, naming only what the plugin reaches."
    )
)]
pub struct LinkCard {
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "The id of the node: that of its task, its document or its file, or the name of its tag after a #."
        )
    )]
    pub id: String,
    #[cfg_attr(feature = "contract", schemars(description = "What it is."))]
    pub kind: NodeKind,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "Its title, or its name for a tag or a file.")
    )]
    pub title: String,
    #[cfg_attr(feature = "contract", schemars(description = "How it stands."))]
    pub state: NodeState,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "The name of the folder or the list it is in, or null.")
    )]
    pub place: Option<String>,
    // Null here: the window writes it on the way to the plugin.
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "The tisty:// link of a task, a document or a page, as Tisty copies it for the person. Null for a tag or a file, and when it could not be known."
        )
    )]
    pub address: Option<String>,
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "How the days of a task stand today, or null for a document, a task with none and one that is not open."
        )
    )]
    pub standing: Option<Due>,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "How much a task asks of the person, or null.")
    )]
    pub priority: Option<Priority>,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "The day a task is for, as 2026-12-21, or null.")
    )]
    pub day: Option<String>,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "The day a task is due by, as 2026-12-21, or null.")
    )]
    pub deadline: Option<String>,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "How many steps a task has, or null when it has none.")
    )]
    pub steps: Option<StepsCount>,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "Where a task came from, or null.")
    )]
    pub source: Option<String>,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "The addresses a task keeps.")
    )]
    pub links: Vec<String>,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "The task it is part of, or null.")
    )]
    pub part_of: Option<Near>,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "The tasks that are part of it.")
    )]
    pub parts: Vec<Near>,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "What a task was made from, or null.")
    )]
    pub origin: Option<Near>,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "The tasks made from it.")
    )]
    pub born: Vec<Near>,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "The sheet of ideas it came from, or null.")
    )]
    pub ideas_from: Option<Near>,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "What came from its ideas.")
    )]
    pub ideas: Vec<Near>,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "The language a document is written in, or null.")
    )]
    pub language: Option<String>,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "How many bytes a document has, or null.")
    )]
    pub bytes: Option<u64>,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "How many lines a document has, or null.")
    )]
    pub lines: Option<usize>,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "How many words a document has, or null.")
    )]
    pub words: Option<usize>,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "When a document was made, or null.")
    )]
    pub created_at: Option<String>,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "When a document was last written, or null.")
    )]
    pub changed_at: Option<String>,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "The document it is a page of, or null.")
    )]
    pub page_of: Option<Near>,
    #[cfg_attr(feature = "contract", schemars(description = "Its pages."))]
    pub pages: Vec<Near>,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "The same document in other languages.")
    )]
    pub languages: Vec<Tongue>,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "The headings of a document, in order.")
    )]
    pub sections: Vec<Section>,
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "The lines of a document that say something was decided, up to 60."
        )
    )]
    pub decisions: Vec<Decision>,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "How many more of them there are.")
    )]
    pub decisions_more: usize,
    #[cfg_attr(feature = "contract", schemars(description = "Its tags."))]
    pub tags: Vec<String>,
    #[cfg_attr(feature = "contract", schemars(description = "The files it uses."))]
    pub files: Vec<UsedFile>,
    #[cfg_attr(feature = "contract", schemars(description = "What it cites."))]
    pub cites: Vec<Near>,
    #[cfg_attr(feature = "contract", schemars(description = "What it mentions."))]
    pub mentions: Vec<Near>,
    #[cfg_attr(feature = "contract", schemars(description = "What cites it."))]
    pub cited_by: Vec<Near>,
    #[cfg_attr(feature = "contract", schemars(description = "What mentions it."))]
    pub mentioned_by: Vec<Near>,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "What Tisty guesses goes with it.")
    )]
    pub guessed: Vec<Guessed>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(description = "What Tisty knows of a file.")
)]
pub struct FileFacts {
    #[cfg_attr(feature = "contract", schemars(description = "How many bytes it has."))]
    pub bytes: u64,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "When it last changed, or null when it is not on this computer.")
    )]
    pub changed_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(description = "A small picture of a file.")
)]
pub struct Preview {
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "The picture as a data: address, made anew and no wider than 640 pixels."
        )
    )]
    pub image: String,
}

impl LinkCard {
    pub fn bare(id: String, kind: NodeKind, title: String, state: NodeState) -> Self {
        Self {
            id,
            kind,
            title,
            state,
            place: None,
            address: None,
            standing: None,
            priority: None,
            day: None,
            deadline: None,
            steps: None,
            source: None,
            links: Vec::new(),
            part_of: None,
            parts: Vec::new(),
            origin: None,
            born: Vec::new(),
            ideas_from: None,
            ideas: Vec::new(),
            language: None,
            bytes: None,
            lines: None,
            words: None,
            created_at: None,
            changed_at: None,
            page_of: None,
            pages: Vec::new(),
            languages: Vec::new(),
            sections: Vec::new(),
            decisions: Vec::new(),
            decisions_more: 0,
            tags: Vec::new(),
            files: Vec::new(),
            cites: Vec::new(),
            mentions: Vec::new(),
            cited_by: Vec::new(),
            mentioned_by: Vec::new(),
            guessed: Vec::new(),
        }
    }
}
