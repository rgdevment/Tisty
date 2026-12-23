// Written by scripts/plugin-kit.mjs from what crates/tisty-plugin/src/calls declares: do not edit.
/** What the person said when Tisty asked them. */
export type Answer = "done" | "declined";

/** How a question to the person ended. */
export interface Answered {
  /** Done when they said yes and it was done; declined when they said no, which is no error. */
  readonly answer: Answer;
}

/** Whether it can still be given. */
export type Ask =
  /** Tisty can still ask for it. */
  | "now"
  /** It was said no to, and changes only in Tisty's settings or in the system's own. */
  | "settings"
  /** Nothing the person is asked would give it. */
  | "never";

/** Who wrote something. Never the computer it came from. */
export type Author =
  /** The person. */
  | "person"
  /** An assistant. */
  | "agent"
  /** A plugin. */
  | "plugin";

/** What became of a task, by how it stood and how it stands. */
export type Became =
  /** A task the plugin may read is there now. */
  | "created"
  /** Something of it changed: read it again. */
  | "changed"
  /** It was closed as done. */
  | "closed"
  /** It is open again. */
  | "reopened"
  /** It was deleted, hidden or dropped, or left what the plugin may read; never which. */
  | "removed";

export interface BlockChangedArgs {
  /** What the block would say, not saved yet. */
  readonly source: string;
}

export interface BlockDecidedArgs {
  /** Whether the person accepted the change and it was written. */
  readonly accepted: boolean;
  /** What the fence says from now on. */
  readonly source: string;
}

export interface BlockDrawArgs {
  /** Whether it is drawn for a dark page. */
  readonly dark: boolean;
  /** The language its fence is written in. */
  readonly language: string;
  /** What the fence says. */
  readonly source: string;
  /** The room it has across, in pixels. */
  readonly width: number;
}

/** One block of the plugin's own in a document it reads. */
export interface BlockFound {
  /** Whether its source was longer than fits. */
  readonly cut: boolean;
  /** The document it is in. */
  readonly doc: DocCard;
  /** The language it is written with, which may be mmd for mermaid. */
  readonly language: string;
  /** Its place among the document's blocks of that language, from 0. */
  readonly nth: number;
  /** The heading it sits under, or null when there is none but the document's own title. */
  readonly section: string | null;
  /** What the block holds. */
  readonly source: string;
}

export type BlockGetArgs = Record<string, never>;

export interface BlockHoldArgs {
  /** What the window holds and has not saved, or null once nothing is left. */
  readonly source: string | null;
}

export interface BlockOpenArgs {
  /**
   * How many times the person pressed the block, when Tisty is to do what it does with its own
   * drawings: one looks at it large, or opens its words in place while the document is written; two
   * open its window. Without it, the window opens.
   */
  readonly clicks?: number;
}

export interface BlockProposeArgs {
  /** What the fence would say. */
  readonly source: string;
}

export interface BlockResizeArgs {
  /** How tall the block is, in pixels. */
  readonly height: number;
}

/** A block, as its document says it. */
export interface BlockSaid {
  /** The language its fence is written in. */
  readonly language: string;
  /** What the fence says. */
  readonly source: string;
  /**
   * Only in the block's own window: whether the plugin writes nothing here by itself, as in a page
   * of an agent's document. Then block.update is refused, and block.propose shows the change to the
   * person.
   */
  readonly asks?: boolean | null;
  /**
   * Only on a page of a document: whether the block has a window of its own that can be opened from
   * here.
   */
  readonly opens?: boolean | null;
}

export interface BlockSetDrawingArgs {
  /** How the block looks now, as an SVG with its size, or null for nothing to look at. */
  readonly svg: string | null;
}

export interface BlockUpdateArgs {
  /** What the fence says from now on. */
  readonly source: string;
}

/** Words that may be cut. */
export interface Body {
  /** Whether there was more than fits. */
  readonly cut: boolean;
  /** The words, up to 200,000 characters. */
  readonly text: string;
}

/** Whose yes is missing. */
export type By =
  /** The person did not give the plugin this permission. */
  | "person"
  /** The system does not let Tisty through. */
  | "system"
  /** This system has no such thing. */
  | "nowhere";

/** What comes with a write on a document that says something else by now. */
export interface ChangedData {
  /** Names what the document says now. */
  readonly print: string;
}

/** A line that says something was decided. */
export interface Decision {
  /** The line, from 1. */
  readonly line: number;
  /** Whether it is struck out. */
  readonly replaced: boolean;
  /** What it says, cut past 100 characters. */
  readonly said: string;
}

/** A document, without its words. */
export interface DocCard {
  /** Whether it is archived, by itself or by what holds it. */
  readonly archived: boolean;
  /** Whether an assistant left a mark on it that waits for the person. */
  readonly flagged: boolean;
  /** The id of the folder it is in, or null when it is loose. */
  readonly folder: string | null;
  /** The id of the document, the same the links and the other calls name it by. */
  readonly id: string;
  /**
   * One of doc, diary and ideas, or the plugin's own type as it declared it. Another plugin's reads
   * doc.
   */
  readonly kind: string;
  /** The language it is written in, or null when it says none. */
  readonly lang: string | null;
  /** Whether it is locked, by itself or by what holds it. */
  readonly locked: boolean;
  /** When it was made, or null when that is not known. */
  readonly madeAt: string | null;
  /**
   * The id of the document it is a page of, or null: it is none's, or the plugin may not read that
   * one.
   */
  readonly pageOf: string | null;
  /** Its tags. */
  readonly tags: readonly string[];
  /** Its title, or null when it has none. */
  readonly title: string | null;
  /** When it was last written, or null when that is not known. */
  readonly wroteAt: string | null;
}

/** A document that holds the words. */
export interface DocFound {
  /** Whether it is archived, by itself or by what holds it. */
  readonly archived: boolean;
  /** Whether an assistant left a mark on it that waits for the person. */
  readonly flagged: boolean;
  /** The id of the folder it is in, or null when it is loose. */
  readonly folder: string | null;
  /** The id of the document, the same the links and the other calls name it by. */
  readonly id: string;
  /**
   * One of doc, diary and ideas, or the plugin's own type as it declared it. Another plugin's reads
   * doc.
   */
  readonly kind: string;
  /** The language it is written in, or null when it says none. */
  readonly lang: string | null;
  /**
   * A line that holds at least one of the words, or null when there is none to show, as when the
   * title holds them all.
   */
  readonly line: string | null;
  /** Whether it is locked, by itself or by what holds it. */
  readonly locked: boolean;
  /** When it was made, or null when that is not known. */
  readonly madeAt: string | null;
  /**
   * The id of the document it is a page of, or null: it is none's, or the plugin may not read that
   * one.
   */
  readonly pageOf: string | null;
  /** Its tags. */
  readonly tags: readonly string[];
  /** Its title, or null when it has none. */
  readonly title: string | null;
  /** When it was last written, or null when that is not known. */
  readonly wroteAt: string | null;
}

/** A document with its words. */
export interface DocRead {
  /** Whether it is archived, by itself or by what holds it. */
  readonly archived: boolean;
  /** What the document says, in Markdown. */
  readonly body: Body;
  /** Whether an assistant left a mark on it that waits for the person. */
  readonly flagged: boolean;
  /** The id of the folder it is in, or null when it is loose. */
  readonly folder: string | null;
  /** The id of the document, the same the links and the other calls name it by. */
  readonly id: string;
  /** The ideas on it an assistant left a mark on, waiting for the person. */
  readonly ideasFlagged: readonly MarkedIdea[];
  /**
   * One of doc, diary and ideas, or the plugin's own type as it declared it. Another plugin's reads
   * doc.
   */
  readonly kind: string;
  /** The language it is written in, or null when it says none. */
  readonly lang: string | null;
  /** Whether it is locked, by itself or by what holds it. */
  readonly locked: boolean;
  /** When it was made, or null when that is not known. */
  readonly madeAt: string | null;
  /** What to send as after for the words that follow, or null when there are no more. */
  readonly next: string | null;
  /**
   * The id of the document it is a page of, or null: it is none's, or the plugin may not read that
   * one.
   */
  readonly pageOf: string | null;
  /**
   * Names these exact words, for docs.update to change them only while they stand. Null when they
   * are not the whole document.
   */
  readonly print: string | null;
  /** Its tags. */
  readonly tags: readonly string[];
  /** Its title, or null when it has none. */
  readonly title: string | null;
  /** When it was last written, or null when that is not known. */
  readonly wroteAt: string | null;
}

/** A document that was written. */
export interface DocWritten {
  /** The id of the document. */
  readonly id: string;
  /** Names what it says now, to send to docs.update. */
  readonly print: string;
}

export interface DocsAddEntryArgs {
  /** What the entry says. */
  readonly text: string;
  /** The type that takes the entry, such as diary or ideas. */
  readonly type: string;
  /**
   * In a type written by days, whether it is a short note stuck beside the day and not words of the
   * day.
   */
  readonly note?: boolean;
  /**
   * How to name the document of a type written by entries, if there is none yet. Such a type always
   * asks for it.
   */
  readonly title?: string;
}

export interface DocsAppendArgs {
  /** The id of the document, as docs.list gives it. */
  readonly id: string;
  /** What to add at its end, in Markdown. */
  readonly text: string;
}

export interface DocsCreateArgs {
  /** What the document says, in Markdown. Its first heading is its title. */
  readonly text: string;
  /** The id of the folder it goes in. Left out, it is loose. */
  readonly folder?: string;
}

export interface DocsGetArgs {
  /** The id of the document, as docs.list gives it. */
  readonly id: string;
  /** What next said, to go on from where the last answer was cut. */
  readonly after?: string;
}

export interface DocsListArgs {
  /** What next said, for the page that follows. */
  readonly after?: string;
  /** The id of a folder, for the documents in it and in those below it. */
  readonly folder?: string;
}

export interface DocsListBlocksArgs {
  /** One of the plugin's own languages. Left out, all those its manifest declares. */
  readonly language?: string;
}

export type DocsListFoldersArgs = Record<string, never>;

export interface DocsMoveEntryArgs {
  /** The heading of the entry, as the document writes it. */
  readonly entry: string;
  /** The id of the document the entry is on, as docs.list gives it. */
  readonly id: string;
  /** What it becomes. */
  readonly kind: EntryGoes;
  /**
   * The print docs.get or the last write gave: the entry goes only while it still names what the
   * document says.
   */
  readonly print: string;
  /**
   * What the entry says, to tell which one when several have that heading. Not needed when it is
   * the only one.
   */
  readonly text?: string;
  /**
   * The id of the document it goes to, which kind doc always asks for, or of the list a task goes
   * in. The diary takes none.
   */
  readonly to?: string;
}

export interface DocsSearchArgs {
  /**
   * The words to find, every one of them, with a "quoted phrase" whole. Blank, it finds nothing.
   */
  readonly query: string;
  /** How many to tell at most. Left out, 20. */
  readonly limit?: number;
}

export interface DocsUnflagArgs {
  /** The heading of the idea, as ideasFlagged gives it. */
  readonly heading: string;
  /** The id of the document, as docs.list gives it. */
  readonly id: string;
  /** What the idea says, as ideasFlagged gives it. */
  readonly text: string;
}

export interface DocsUpdateArgs {
  /** The id of the document, as docs.list gives it. */
  readonly id: string;
  /**
   * The print docs.get or the last write gave: the text goes in only while it still names what the
   * document says.
   */
  readonly print: string;
  /** What the whole document is to say, in Markdown. */
  readonly text: string;
}

/** A block as a drawing, for where no page runs. */
export interface Drawing {
  /**
   * One SVG that says its size in a viewBox or in pixels, with nothing it needs from outside. The
   * root's own style is dropped.
   */
  readonly svg: string;
  /**
   * How wide it is in the letters of the page around it, as CSS counts an em, so its words match
   * the page's on paper and on the web. One that says it may run over several sheets.
   */
  readonly letters?: number | null;
  /**
   * Whether it is read at once, as a chart is: a web page then fits it to a narrower room, and
   * scrolls across any other.
   */
  readonly whole?: boolean | null;
}

/** How the days of an open task stand today. */
export type Due =
  /** It has none. */
  | "undated"
  /** They are still to come. */
  | "ahead"
  /** It is for today. */
  | "today"
  /** Its day passed and it has no deadline. */
  | "late"
  /** Its day came and its deadline is still far. */
  | "underway"
  /** Its deadline is near. */
  | "due-soon"
  /** Its deadline passed. */
  | "overdue";

/** What an entry becomes when it is moved. */
export type EntryGoes =
  /** A task. */
  | "task"
  /** A note at the end of another document. */
  | "doc"
  /** A note under today in the diary. */
  | "diary";

/** Where an entry went. */
export interface EntryMoved {
  /** The id of the task or of the document that has it now. */
  readonly id: string;
  /**
   * Whether it was taken off where it was. When false, that document changed or was being written
   * meanwhile, and the entry is in both: do not move it again.
   */
  readonly removed: boolean;
  /**
   * The title of the task it became, once Tisty read the days and tags in its words, or null when
   * it went elsewhere.
   */
  readonly title: string | null;
}

/** What a plugin may hear of. */
export type EventKind =
  /** Tasks, their steps, notes and records, and the lists. */
  | "tasks"
  /** Documents and folders. */
  | "docs"
  /** What links what. */
  | "links"
  /** A round of the sync brought something. */
  | "sync";

export interface EventsChangedArgs {
  /** The tasks that changed, of those the plugin may read. Empty for any other kind. */
  readonly items: readonly TaskChange[];
  /** What kind of thing changed. */
  readonly kind: EventKind;
  /** Whether more changed than is named: read again what you show. */
  readonly more: boolean;
}

/** What Tisty knows of a file. */
export interface FileFacts {
  /** How many bytes it has. */
  readonly bytes: number;
  /** When it last changed, or null when it is not on this computer. */
  readonly changedAt: string | null;
}

/** A folder of documents. */
export interface FolderCard {
  /** The name of its colour, or null. */
  readonly color: string | null;
  /** The name of its icon, or null. */
  readonly icon: string | null;
  /** The id of the folder. */
  readonly id: string;
  /** Its name, as the person sees it. */
  readonly name: string;
  /** The id of the folder it is in, or null: it is in none, or in one out of reach. */
  readonly parent: string | null;
}

/** Two nodes Tisty guesses go together, though nobody linked them. */
export interface Guess {
  /** The place of one of them in nodes. */
  readonly from: number;
  /** How sure the guess is, from 0 to 1. */
  readonly score: number;
  /** The words they share. */
  readonly shared: readonly string[];
  /** The place of the other in nodes. */
  readonly to: number;
}

/** Something Tisty guesses goes with it. */
export interface Guessed {
  /**
   * The id of the node: that of its task, its document or its file, or the name of its tag after a
   * #.
   */
  readonly id: string;
  /** What it is. */
  readonly kind: NodeKind;
  /** What made Tisty guess it. */
  readonly method: GuessedBy;
  /** How sure the guess is, from 0 to 1. */
  readonly score: number;
  /** The words they share. */
  readonly shared: readonly string[];
  /** How it stands, or null. */
  readonly state: NodeState | null;
  /** Its title, or its name for a tag or a file. */
  readonly title: string;
}

/** What made Tisty guess that two things go together. */
export type GuessedBy =
  /** Words they share. */
  | "words"
  /** Words they share, one of them misspelt. */
  | "typo"
  /** Words that mean the same. */
  | "dictionary";

/** Why an assistant left a mark, waiting for the person. */
export interface IdeaMark {
  /** When it was left. */
  readonly at: string;
  /** What it points to in its place, or null. */
  readonly instead: string | null;
  /** Why it asks for a look, or null. */
  readonly reason: string | null;
  /** What the assistant said. */
  readonly said: string;
  /** The assistant that left it, or null. */
  readonly via: string | null;
}

/** What comes with an invalid call. */
export interface InvalidData {
  /** The argument that is missing, unknown, or not what the method takes. */
  readonly field: string;
}

/** What changes of one of the plugin's own entries. What is left out stays as it was. */
export interface ItemChange {
  /** Its id in the manifest. */
  readonly id: string;
  /** view for its entry in the sidebar, bar for its option in a menu. */
  readonly kind: ItemKind;
  /** Whether the option is marked as on. Only for a bar. */
  readonly active?: boolean;
  /** The number beside it. 0 or null shows none. */
  readonly count?: number | null;
  /**
   * Whether the option stays in its place and only says the reason the manifest gives. Only for a
   * bar that declares a reason.
   */
  readonly disabled?: boolean;
  /** Whether it is out of sight. The person can hide it too, and theirs wins. */
  readonly hidden?: boolean;
}

/** Where the plugin declares it: contributes.views or contributes.bars. */
export type ItemKind = "view" | "bar";

/** What a refused call lacks. Tisty asks for it, never the plugin. */
export interface Lacks {
  /** Whether it can still be given. */
  readonly ask: Ask;
  /** Whose yes is missing. */
  readonly by: By;
  /**
   * The permission as the manifest names it or one of two others: folders, the files outside Tisty
   * the system keeps to the person, and notifications, the notices of Tisty, turned off by the
   * system or by the person.
   */
  readonly permission: string;
}

/** What comes with a call refused for something it lacks. */
export interface LacksData {
  /** What it lacks. */
  readonly lacks: Lacks;
}

/** How much did not fit. */
export interface LeftOut {
  /** How many links. */
  readonly edges: number;
  /** How many nodes. */
  readonly nodes: number;
}

/** A task or a document with what is beside it, naming only what the plugin reaches. */
export interface LinkCard {
  /** Its tisty:// link, or null. */
  readonly address: string | null;
  /** The document it is a page of, or null. */
  readonly book: Near | null;
  /** The tasks made from it. */
  readonly born: readonly Near[];
  /** How many bytes a document has, or null. */
  readonly bytes: number | null;
  /** What cites it. */
  readonly citedBy: readonly Near[];
  /** What it cites. */
  readonly cites: readonly Near[];
  /** The day a task is for, as 2026-12-21, or null. */
  readonly day: string | null;
  /** The day a task is due by, as 2026-12-21, or null. */
  readonly deadline: string | null;
  /** The lines of a document that say something was decided, up to 60. */
  readonly decisions: readonly Decision[];
  /** How many more of them there are. */
  readonly decisionsMore: number;
  /** The files it uses. */
  readonly files: readonly UsedFile[];
  /** What Tisty guesses goes with it. */
  readonly guessed: readonly Guessed[];
  /**
   * The id of the node: that of its task, its document or its file, or the name of its tag after a
   * #.
   */
  readonly id: string;
  /** What came from its ideas. */
  readonly ideas: readonly Near[];
  /** The sheet of ideas it came from, or null. */
  readonly ideasFrom: Near | null;
  /** What it is. */
  readonly kind: NodeKind;
  /** The language a document is written in, or null. */
  readonly lang: string | null;
  /** The same document in other languages. */
  readonly languages: readonly Tongue[];
  /** How many lines a document has, or null. */
  readonly lines: number | null;
  /** The addresses a task keeps. */
  readonly links: readonly string[];
  /** When a document was made, or null. */
  readonly madeAt: string | null;
  /** What mentions it. */
  readonly mentionedBy: readonly Near[];
  /** What it mentions. */
  readonly mentions: readonly Near[];
  /** What a task was made from, or null. */
  readonly origin: Near | null;
  /** Its pages. */
  readonly pages: readonly Near[];
  /** The task it is part of, or null. */
  readonly partOf: Near | null;
  /** The tasks that are part of it. */
  readonly parts: readonly Near[];
  /** The name of the folder or the list it is in, or null. */
  readonly place: string | null;
  /** How much a task asks of the person, or null. */
  readonly priority: Priority | null;
  /** The headings of a document, in order. */
  readonly sections: readonly Section[];
  /** Where a task came from, or null. */
  readonly source: string | null;
  /**
   * How the days of a task stand today, or null for a document, a task with none and one that is
   * not open.
   */
  readonly standing: Due | null;
  /** How it stands. */
  readonly state: NodeState;
  /** How many steps a task has, or null when it has none. */
  readonly steps: StepsCount | null;
  /** Its tags. */
  readonly tags: readonly string[];
  /** Its title, or its name for a tag or a file. */
  readonly title: string;
  /** How many words a document has, or null. */
  readonly words: number | null;
  /** When a document was last written, or null. */
  readonly wroteAt: string | null;
}

/** A folder or a list some node is in. */
export interface LinkGroup {
  /** Whether it holds what assistants read of themselves. */
  readonly agents: boolean;
  /** The name of its colour, or null. */
  readonly color: string | null;
  /** The id of the folder or the list. */
  readonly id: string;
  /** Its name, as the person sees it. */
  readonly name: string;
}

export interface LinksGetCardArgs {
  /** The id of a task or a document, as the network gives it. */
  readonly id: string;
}

export interface LinksGetFileArgs {
  /** The id of the file, as the network gives it. */
  readonly id: string;
}

export interface LinksGetNetworkArgs {
  /** The id of the node to start beside. Left out, it is what was touched last. */
  readonly near?: string;
}

export interface LinksGetPreviewArgs {
  /** The id of the file, as the network gives it. */
  readonly id: string;
}

/** A list of tasks. */
export interface ListCard {
  /** Whether the person put it away. */
  readonly archived: boolean;
  /** Its color as Tisty names it, or null. */
  readonly color: string | null;
  /** The id of the list. */
  readonly id: string;
  /** Its name. */
  readonly name: string;
}

/** One page of a list that can be read to its end. */
export interface ListOfDocCard {
  /** What this page holds. */
  readonly items: readonly DocCard[];
  /** What to send back as after for the page that follows, or null when this is the last. */
  readonly next: string | null;
}

/** One page of a list that can be read to its end. */
export interface ListOfFolderCard {
  /** What this page holds. */
  readonly items: readonly FolderCard[];
  /** What to send back as after for the page that follows, or null when this is the last. */
  readonly next: string | null;
}

/** One page of a list that can be read to its end. */
export interface ListOfListCard {
  /** What this page holds. */
  readonly items: readonly ListCard[];
  /** What to send back as after for the page that follows, or null when this is the last. */
  readonly next: string | null;
}

/** One page of a list that can be read to its end. */
export interface ListOfTaskCard {
  /** What this page holds. */
  readonly items: readonly TaskCard[];
  /** What to send back as after for the page that follows, or null when this is the last. */
  readonly next: string | null;
}

/** One page of a list that can be read to its end. */
export interface ListOfTaskNote {
  /** What this page holds. */
  readonly items: readonly TaskNote[];
  /** What to send back as after for the page that follows, or null when this is the last. */
  readonly next: string | null;
}

/** One page of a list that can be read to its end. */
export interface ListOfTaskRecord {
  /** What this page holds. */
  readonly items: readonly TaskRecord[];
  /** What to send back as after for the page that follows, or null when this is the last. */
  readonly next: string | null;
}

/** An idea with a mark on it. */
export interface MarkedIdea {
  /** The heading of the idea. */
  readonly heading: string;
  /** The mark on it. */
  readonly mark: IdeaMark;
  /** What the idea says. */
  readonly text: string;
}

/** Something beside a task or a document. */
export interface Near {
  /**
   * The id of the node: that of its task, its document or its file, or the name of its tag after a
   * #.
   */
  readonly id: string;
  /** What it is. */
  readonly kind: NodeKind;
  /** How it stands, or null for a tag or a file. */
  readonly state: NodeState | null;
  /** Its title, or its name for a tag or a file. */
  readonly title: string;
}

/** The links between what the plugin reaches. */
export interface Network {
  /** What Tisty guesses goes together. */
  readonly alike: readonly Guess[];
  /**
   * The links, each as three numbers: the places in nodes of what links and of what is linked, and
   * the kind, which is 0 for a citation, 1 for a mention, 2 for what holds what, 3 for a tag and 4
   * for a file it uses.
   */
  readonly edges: readonly (readonly [number, number, number])[];
  /** The folders and the lists the nodes are in. */
  readonly groups: readonly LinkGroup[];
  /** How much did not fit, or null when all did. */
  readonly leftOut: LeftOut | null;
  /** The place in nodes of the one to start beside, or null. */
  readonly near: number | null;
  /** What is linked. */
  readonly nodes: readonly Neuron[];
}

/** A node of the links. */
export interface Neuron {
  /** The day it was last touched, as 2026-12-21, or null when that is not known. */
  readonly day: string | null;
  /** The id of the folder or the list it is in, or null. */
  readonly group: string | null;
  /**
   * The id of the node: that of its task, its document or its file, or the name of its tag after a
   * #.
   */
  readonly id: string;
  /** What it is. */
  readonly kind: NodeKind;
  /** How it stands, or null for a tag or a file. */
  readonly state: NodeState | null;
  /** Its title, or its name for a tag or a file. */
  readonly title: string;
}

/** What a node of the links is. */
export type NodeKind =
  /** A document. */
  | "doc"
  /** A page of a document. */
  | "page"
  /** A task. */
  | "task"
  /** A tag. */
  | "tag"
  /** A file kept in Tisty. */
  | "file";

/** How a task or a document stands. */
export type NodeState =
  /** A task still to do, or a document in use. */
  | "open"
  /** A task an assistant says is done, waiting for the person. */
  | "said-done"
  /** A task an assistant says is not to be done, waiting for the person. */
  | "said-dropped"
  /** A task that was done. */
  | "done"
  /** A task that was dropped. */
  | "dropped"
  /** A document that was archived. */
  | "archived";

/** The note that was written. */
export interface NoteWritten {
  /** The id of the note. */
  readonly id: string;
}

export type OwnWindow = "settings";

/** Whose task it is. */
export type Owner =
  /** The person's. */
  | "person"
  /** An assistant's. */
  | "agent";

/** A small picture of a file. */
export interface Preview {
  /** The picture as a data: address, made anew and no wider than 640 pixels. */
  readonly image: string;
}

/** How much a task asks of the person. */
export type Priority =
  /** Do it first. */
  | "do"
  /** Plan when to do it. */
  | "decide"
  /** Let someone else do it. */
  | "delegate"
  /** It can wait. */
  | "minor";

/** What a record keeps. */
export type RecordKind =
  /** A pull request. With no url, a branch that has none yet. */
  | "pr"
  /** An issue. */
  | "issue"
  /** Something left to do. */
  | "pending";

/** Where a record stands. */
export type RecordStage =
  /** It is under way. */
  | "open"
  /** A check or a review failed. */
  | "failed"
  /** What failed was fixed. */
  | "fixed"
  /** It was merged. */
  | "merged"
  /** It was solved. */
  | "solved"
  /** It was given up. */
  | "discarded";

/** Why a call was refused. None of them counts against the plugin. */
export type Refusal =
  /** The message is not JSON, or weighs more than fits. Tisty lets the page go. */
  | "unreadable"
  /** The message is JSON, but no call: it has no method, or no id that serves. */
  | "malformed"
  /** Tisty has no such method. */
  | "unknown"
  /** The arguments are not what the method takes. */
  | "invalid"
  /** Tisty could not do it. */
  | "failed"
  /** The plugin lacks the permission, or what it asks for is out of its reach. */
  | "denied"
  /** Too many calls of the plugin are running, or it asks again too soon. */
  | "busy"
  /** The call took longer than its limit. */
  | "timeout"
  /** The page that called was let go before the answer came. */
  | "stopped"
  /** The person turned assistants off in Settings, Agents, so no plugin writes tasks either. */
  | "closed"
  /** What the plugin may keep, or do in a day, is at its limit. */
  | "full"
  /** The person has not approved that file outside Tisty. */
  | "unapproved"
  /** What it names is not there. */
  | "missing"
  /** It is larger than Tisty takes. */
  | "too-big"
  /** What it names may not take that change. */
  | "unfit"
  /** It changed meanwhile, so nothing was written over it. */
  | "changed"
  /** It is locked or put away. */
  | "locked"
  /** Another computer may hold something newer. */
  | "behind"
  /** The system does not let Tisty through. */
  | "barred"
  /** This system has no such thing. */
  | "absent";

/** The kinds of file a plugin may save: none that a system runs. */
export type SaveKind = "png" | "jpg" | "svg" | "csv" | "txt" | "md";

/** A heading and what is under it. */
export interface Section {
  /** Its first byte, and the one past its last. */
  readonly bytes: Span;
  /** How deep it is, from 1. */
  readonly level: number;
  /** Its first and its last line, from 1. */
  readonly lines: Span;
  /** What the heading says. */
  readonly title: string;
}

/** What fits of a list that is not read to its end. */
export interface SomeOfBlockFound {
  /** What fits. */
  readonly items: readonly BlockFound[];
  /** Whether there was more than fits; never how much. */
  readonly more: boolean;
}

/** What fits of a list that is not read to its end. */
export interface SomeOfDocFound {
  /** What fits. */
  readonly items: readonly DocFound[];
  /** Whether there was more than fits; never how much. */
  readonly more: boolean;
}

/** What fits of a list that is not read to its end. */
export interface SomeOfTaskFound {
  /** What fits. */
  readonly items: readonly TaskFound[];
  /** Whether there was more than fits; never how much. */
  readonly more: boolean;
}

/** From one place to another. */
export interface Span {
  /** Where it begins. */
  readonly from: number;
  /** Where it ends. */
  readonly to: number;
}

/** A step of a task. */
export interface StepCard {
  /** Whether it is ticked. */
  readonly done: boolean;
  /** The id of the step. */
  readonly id: string;
  /** What the step says. */
  readonly text: string;
}

/** How many steps a task has. */
export interface StepsCount {
  /** How many are done. */
  readonly done: number;
  /** How many an assistant says are done, waiting for the person. */
  readonly saidDone: number;
  /** How many there are. */
  readonly total: number;
}

/** A task, without what it holds. */
export interface TaskCard {
  /** When it was done, or null while it is open. */
  readonly closedAt: string | null;
  /** The day it is for, or null. With an hour, it is in this computer's zone. */
  readonly day: string | null;
  /** The day it is due by, or null, written as day is. */
  readonly deadline: string | null;
  /** Whether it is done. */
  readonly done: boolean;
  /** The id of the task. */
  readonly id: string;
  /** The id of its list, or null when it is in none. */
  readonly list: string | null;
  /** Whose task it is. */
  readonly owner: Owner;
  /**
   * The id of the task it is a part of, or null. Null too when the plugin does not reach that one.
   */
  readonly partOf: string | null;
  /** Its priority, or null when the person gave it none. */
  readonly priority: Priority | null;
  /** Its tags, without their #. */
  readonly tags: readonly string[];
  /** What the task says. */
  readonly title: string;
}

/** One task that changed. */
export interface TaskChange {
  /** What became of it. */
  readonly change: Became;
  /** The id of the task. */
  readonly id: string;
}

/** A task that holds the words. */
export interface TaskFound {
  /** When it was done, or null while it is open. */
  readonly closedAt: string | null;
  /** The day it is for, or null. With an hour, it is in this computer's zone. */
  readonly day: string | null;
  /** The day it is due by, or null, written as day is. */
  readonly deadline: string | null;
  /** Whether it is done. */
  readonly done: boolean;
  /** The id of the task. */
  readonly id: string;
  /**
   * A line that holds at least one of the words, or null when there is none to show, as when the
   * title holds them all.
   */
  readonly line: string | null;
  /** The id of its list, or null when it is in none. */
  readonly list: string | null;
  /** Whose task it is. */
  readonly owner: Owner;
  /**
   * The id of the task it is a part of, or null. Null too when the plugin does not reach that one.
   */
  readonly partOf: string | null;
  /** Its priority, or null when the person gave it none. */
  readonly priority: Priority | null;
  /** Its tags, without their #. */
  readonly tags: readonly string[];
  /** What the task says. */
  readonly title: string;
}

/** A note in a task's journal. */
export interface TaskNote {
  /** When it was written. */
  readonly at: string;
  /** What the note says. A secret Tisty knows by its shape comes cut out. */
  readonly body: Body;
  /** Who wrote it. */
  readonly by: Author;
  /**
   * The assistant's name or the plugin's id, or null when it is not known or the person wrote it.
   */
  readonly client: string | null;
  /** The id of the note. */
  readonly id: string;
  /** The id of the note that took its place, or null. */
  readonly replacedBy: string | null;
  /** The id of the step it is about, or null when it is about the whole task. */
  readonly step: string | null;
}

/** A task with what it holds. */
export interface TaskRead {
  /** When it was done, or null while it is open. */
  readonly closedAt: string | null;
  /** The day it is for, or null. With an hour, it is in this computer's zone. */
  readonly day: string | null;
  /** The day it is due by, or null, written as day is. */
  readonly deadline: string | null;
  /** What was written to describe it, or null. */
  readonly description: string | null;
  /** Whether it is done. */
  readonly done: boolean;
  /** The id of the task. */
  readonly id: string;
  /** The id of its list, or null when it is in none. */
  readonly list: string | null;
  /** Whose task it is. */
  readonly owner: Owner;
  /**
   * What its page says, or null when it has none. Null too when docs.read does not reach it, which
   * a plugin kept to one folder never does.
   */
  readonly page: Body | null;
  /**
   * The id of the task it is a part of, or null. Null too when the plugin does not reach that one.
   */
  readonly partOf: string | null;
  /** Its priority, or null when the person gave it none. */
  readonly priority: Priority | null;
  /** Its steps, in order. */
  readonly steps: readonly StepCard[];
  /** Its tags, without their #. */
  readonly tags: readonly string[];
  /** What the task says. */
  readonly title: string;
}

/** A pull request, an issue or something pending, filed on a task. */
export interface TaskRecord {
  /** When it was written. */
  readonly at: string;
  /** Its branch, or null. */
  readonly branch: string | null;
  /** Who wrote it. */
  readonly by: Author;
  /**
   * The assistant's name or the plugin's id, or null when it is not known or the person wrote it.
   */
  readonly client: string | null;
  /** Its last commit, or null. */
  readonly commit: string | null;
  /** The id of the record. */
  readonly id: string;
  /** What it is. */
  readonly kind: RecordKind;
  /** Its repository, or null. */
  readonly repo: string | null;
  /** Where it stands. */
  readonly stage: RecordStage;
  /** The id of the step it is about, or null when it is about the whole task. */
  readonly step: string | null;
  /** Its title. */
  readonly title: string;
  /** Its address, or null. */
  readonly url: string | null;
  /** Why it stands where it does, or null. */
  readonly why: string | null;
}

/** Which tasks to list. */
export type TaskStatus =
  /** Those still to do. */
  | "open"
  /** Those done. One that was dropped is never told. */
  | "closed";

/** The task that was written. */
export interface TaskWritten {
  /** The id of the task. */
  readonly id: string;
}

export interface TasksAddNoteArgs {
  /** The id of the task. */
  readonly task: string;
  /** What the note says. */
  readonly text: string;
}

export interface TasksCreateArgs {
  /** What the task says, with no control characters. */
  readonly title: string;
  /** The day it is for, as 2026-12-21, or 2026-12-21T09:30 with an hour in this computer's zone. */
  readonly day?: string;
  /** The day it is due by, written as day is. */
  readonly deadline?: string;
  /** The id of the list it goes in. Left out, the task goes in no list. */
  readonly list?: string;
  /** Its first steps, in order. */
  readonly steps?: readonly string[];
}

export interface TasksGetArgs {
  /** The id of the task. */
  readonly id: string;
}

export interface TasksListArgs {
  /** What next said, for the page that follows. */
  readonly after?: string;
  /** With status closed, the first day they were done on, that day too. */
  readonly from?: string;
  /** The id of a list, for the tasks in it alone. */
  readonly list?: string;
  /** Which ones to list. Left out, the open ones. */
  readonly status?: TaskStatus;
  /** With status closed, the last day they were done on, that day too. */
  readonly to?: string;
}

export type TasksListListsArgs = Record<string, never>;

export interface TasksListNotesArgs {
  /** The id of the task. */
  readonly task: string;
  /** What next said, for the notes before those. */
  readonly after?: string;
}

export interface TasksListRecordsArgs {
  /** The id of the task. */
  readonly task: string;
}

export interface TasksSearchArgs {
  /**
   * The words to find, every one of them, with a "quoted phrase" whole. Blank, it finds nothing.
   */
  readonly query: string;
  /** How many to tell at most. Left out, 20. */
  readonly limit?: number;
}

export interface TasksUpdateArgs {
  /** The id of the task. */
  readonly id: string;
  /**
   * The day it is for, as 2026-12-21, or 2026-12-21T09:30 with an hour in this computer's zone.
   * Null takes it off.
   */
  readonly day?: string | null;
  /** The day it is due by, written as day is. Null takes it off. */
  readonly deadline?: string | null;
  /** The id of the list to move it to. */
  readonly list?: string;
  /** What the task is to say. */
  readonly title?: string;
}

export interface TasksUpdateStepsArgs {
  /** The id of the task. */
  readonly task: string;
  /** Steps to add at the end, in order. */
  readonly add?: readonly string[];
  /** The ids of the steps to tick. */
  readonly tick?: readonly string[];
  /** The ids of the steps to open again. */
  readonly untick?: readonly string[];
}

/** The same document in another language. */
export interface Tongue {
  /** The id of that document. */
  readonly doc: string;
  /** The language. */
  readonly lang: string;
}

export type UiCopyArgs =
  | {
      /** The id of a task the plugin reads, to copy its link. */
      readonly task: string;
      readonly doc?: never;
      readonly text?: never;
      readonly png?: never;
    }
  | {
      /** The id of a document the plugin reads, to copy its link. */
      readonly doc: string;
      readonly task?: never;
      readonly text?: never;
      readonly png?: never;
    }
  | {
      /** Words to copy as plain text, never as HTML and without control characters. */
      readonly text: string;
      readonly task?: never;
      readonly doc?: never;
      readonly png?: never;
    }
  | {
      /** One SVG that says its size, which Tisty paints and copies as a PNG image. */
      readonly png: string;
      readonly task?: never;
      readonly doc?: never;
      readonly text?: never;
    };

export type UiOpenArgs =
  | {
      /**
       * The plugin's own window where the person sets it up, and never another plugin's. It opens
       * once for a click or a key in the frame that asks, within a second, or once for a command
       * they ran while it runs; otherwise nothing opens.
       */
      readonly kind: OwnWindow;
      readonly task?: never;
      readonly doc?: never;
      readonly tag?: never;
      readonly file?: never;
      readonly folder?: never;
    }
  | {
      /** The id of the task. */
      readonly task: string;
      readonly kind?: never;
      readonly doc?: never;
      readonly tag?: never;
      readonly file?: never;
      readonly folder?: never;
    }
  | {
      /** The id of the document, as docs.list or the links give it. */
      readonly doc: string;
      readonly kind?: never;
      readonly task?: never;
      readonly tag?: never;
      readonly file?: never;
      readonly folder?: never;
    }
  | {
      /** The name of the tag, without its #. */
      readonly tag: string;
      readonly kind?: never;
      readonly task?: never;
      readonly doc?: never;
      readonly file?: never;
      readonly folder?: never;
    }
  | {
      /** The id the links give the file. */
      readonly file: string;
      /** Whether to open the folder that holds the file instead of the file. */
      readonly folder?: boolean;
      readonly kind?: never;
      readonly task?: never;
      readonly doc?: never;
      readonly tag?: never;
    };

export interface UiSaveArgs {
  /** What kind of file it is, which is also its ending. */
  readonly kind: SaveKind;
  /** What the file says. For a png, a jpg or an svg, one SVG that says its size. */
  readonly text: string;
  /**
   * The name the dialog comes up with, without its ending. Without it, the title of the document
   * the block is in and its order there, or the plugin's own name in a view.
   */
  readonly name?: string;
}

export interface UiSetItemsArgs {
  /** The entries that change, each named once. All of them change, or none. */
  readonly items: readonly ItemChange[];
}

/** A file it uses. */
export interface UsedFile {
  /** The id of the file. */
  readonly id: string;
  /** The words that show it, or null. */
  readonly shows: string | null;
}

export interface RefusalData {
  readonly absent: LacksData;
  readonly barred: LacksData;
  readonly changed: ChangedData;
  readonly denied: LacksData;
  readonly invalid: InvalidData;
}
