// What a plugin may know of Tisty, types alone. Written by scripts/plugin-kit.mjs from packages/tisty-api: do not edit.
// SPDX-License-Identifier: AGPL-3.0-only

export type AgentKind = "rule" | "skill" | "memory" | "hook";

export type Said =
  | { state: "synced" }
  | { state: "pending" }
  | { state: "unled" }
  | { state: "held" }
  | { state: "unproven" }
  | { state: "outside"; mine: boolean; gone: boolean }
  | { state: "both" }
  | { state: "off" }
  | { state: "noConsent" }
  | { state: "empty" }
  | { state: "linked" }
  | { state: "broken"; why: string }
  | { state: "fronted" }
  | { state: "unreadable"; why: string };

export interface Backup {
  readonly n: number;
  readonly bytes: number;
  readonly pinned: boolean;
}

export interface Place {
  readonly assistant: string;
  readonly named: string;
  readonly at: string;
  readonly said: Said;
  readonly shared: number;
  readonly changed: string | null;
  readonly bytes: number | null;
  readonly kept: readonly Backup[];
  readonly heldBy: readonly string[];
  readonly clash: boolean;
  readonly theirs: Theirs | null;
  readonly readers: readonly string[];
  readonly folder: string;
  readonly lines?: readonly Line[];
  readonly cut?: boolean;
  readonly filePrint?: string | null;
}

export interface Theirs {
  readonly unit: string;
  readonly kept: boolean;
}

export type Here =
  | "applied"
  | "waiting"
  | "approvedWaiting"
  | "declined"
  | "notAgreed"
  | "placedByAgent"
  | "otherMemory"
  | "otherComputer"
  | "apart"
  | "contested"
  | "aside"
  | "away"
  | "hookWaiting"
  | "hookRegistered"
  | "newer";

export interface Proposal {
  readonly print: string;
  readonly via: string | null;
  readonly at: string;
  readonly stale: boolean;
  readonly unfit: "agentProposalRetargeted" | "agentProposalUnfit" | null;
  readonly lines: readonly Line[];
  /** On a hook, what the lines are compared against; null on any other document. */
  readonly against: "registered" | "approved" | null;
  /** On a hook, the script signals the proposal adds over what it is compared against; never a clean bill. */
  readonly signals: readonly Signal[];
  /** On a hook whose trigger the proposal changes: its front lines before and after. */
  readonly retimed?: readonly [string, string] | null;
}

export type Hand = "here" | "elsewhere" | "agent" | "earlier" | "outside";

export interface Agreeing {
  readonly hand: Hand;
  readonly approved: "never" | "kept" | "elsewhere";
  readonly lines: readonly Line[];
}

export interface Wrote {
  readonly hand: Hand;
  readonly via: string | null;
  readonly at: string | null;
}

export interface OwnFront {
  readonly about: string | null;
  readonly fields: readonly (readonly [string, string])[];
  readonly raw: string | null;
}

export type Whose = { is: "everyone" } | { is: "mine" } | { is: "other"; name: string };

export interface NamedDoc {
  readonly title: string;
  readonly of: Whose;
}

export interface AgentDoc {
  readonly kind: AgentKind;
  readonly level: string;
  readonly named: string | null;
  readonly name: string;
  readonly label: string;
  readonly code: boolean;
  readonly folderOff: boolean;
  readonly called: NamedDoc;
  readonly rivals: readonly NamedDoc[];
  readonly here: Here;
  readonly print: string;
  readonly places: readonly Place[];
  readonly proposal: Proposal | null;
  readonly agreeing?: Agreeing | null;
  /** Whose hand wrote the document's side when the file changed too. */
  readonly wrote?: Wrote | null;
  readonly own: OwnFront;
  readonly missed: readonly string[];
  readonly unasked: readonly string[];
  readonly absent: readonly string[];
  readonly copyTo: readonly string[];
  readonly clipboard: boolean;
}

export interface Line {
  side: "same" | "tisty" | "file";
  text: string;
}

// A document of the AGENTS folder that carries an agent's rule, skill, memory or hook, read from its first lines.
export interface AgentRow {
  readonly file: string;
  // Outside every computer's own folder, so it is for all of them.
  readonly everyone: boolean;
  readonly kind: "rule" | "skill" | "memory" | "hook";
  readonly level: string;
  readonly name: string;
  readonly label: string;
  readonly skill: string | null;
}

// Whether Agents is on in this computer, and which assistants it found here.
export interface AgentsState {
  readonly folder: string | null;
  readonly held: number;
  readonly consented: boolean;
  readonly allOn: boolean;
  readonly assistants: readonly {
    readonly id: string;
    readonly name: string;
    readonly on: boolean;
  }[];
}

// A folder a skill would be written to: new, as it is now, or left.
export interface PlanRow {
  readonly folder: string;
  readonly readers: readonly string[];
  readonly change: "+" | "=" | "-";
}

// A skill of every assistant that only some of those found here read.
export interface Short {
  readonly name: string;
  readonly file: string;
  readonly readers: readonly string[];
}

export type Whom = "global" | "claude" | "codex";

export interface SkillReader {
  id: string;
  named: string;
  folder: string;
  said: "unasked" | "yes" | "notNow";
  clashes: string[];
}

// All under "agents.read". They say how the rules, skills and hooks stand on this computer and never what a file
// outside Tisty says. Every skill and hook named is one whose document "docs.read" reaches: with "root": "agents", all
// of them. A place on the disk is told from `~`, the person's own folder.
export interface AgentsMethods {
  "agents.state": { args: Record<string, never>; value: AgentsState };
  // `only` names files.
  "agents.rows": { args: { only?: readonly string[] }; value: AgentRow[] };
  // What could still come into the folder: `files` is null until the person says yes to Agents on this computer, and
  // `memories` names the folders whose memories have not been brought.
  "agents.waiting": {
    args: Record<string, never>;
    value: { readonly files: readonly string[] | null; readonly memories: readonly string[] };
  };
  "agents.readers": {
    args: Record<string, never>;
    value: { readonly readers: readonly SkillReader[]; readonly short: readonly Short[] };
  };
  // Where a skill of that name would be written for `to`, against where it is for `from`. It writes nothing.
  "agents.plan": { args: { name: string; from?: Whom; to: Whom }; value: PlanRow[] };
  // How often each hook and skill ran in the last month. `countsSkills` is false when the person turned that count off.
  // A hook's `seats` name WSL distributions, so they come empty without "platform.wsl".
  "agents.meters": {
    args: Record<string, never>;
    value: {
      readonly hooks: readonly Meter[];
      readonly skills: readonly SkillMeter[];
      readonly countsSkills: boolean;
    };
  };
  // How a document stands in each file it is written to here; null when it carries nothing of an agent. A place's `lines`
  // come empty and its `filePrint` null: what a file outside Tisty says takes "agents.resolve". The `lines` and
  // `signals` of a proposal, and the `lines` of what waits for approval, come empty too.
  "agents.get": { args: { id: string }; value: AgentDoc | null };
}

// Under "agents.resolve", over the files a document of Agents is written to. `at` is a place as "agents.get" tells it.
// Nothing with a secret in it is told.
export interface AgentsResolveMethods {
  // What the file says now against what Tisty would write there; empty when both agree.
  "agents.getDiff": {
    args: { id: string; at: string };
    value: { readonly items: readonly Line[] };
  };
  // The whole text of the file, or of one of the copies kept of it.
  "agents.getCopy": {
    args: { id: string; at: string; copy?: number };
    value: { readonly body: Body };
  };
  // Tisty shows the person what would change, and only their yes does it: the document takes what the file says, the
  // file takes what the document says, or a kept copy goes back over the file.
  // Only within a second of a click or a key in the view that asks, or while one of its commands runs, and "denied"
  // otherwise. Each click or key brings one question, and a yes makes room for one more.
  "agents.keep": {
    args: { id: string; at: string; keep: "file" | "tisty" | "copy"; copy?: number };
    value: { readonly answer: "done" | "declined" };
  };
}

// Under "agents.write". Each shows the person every document and file that would change, and only their yes does it,
// for what was shown alone. "docs.read" has to reach every document it touches. A document with words the person has
// not approved is "unfit", a locked one "locked", and with Agents or that assistant off here the call is "closed".
// Only within a second of a click or a key in the view that asks, or while one of its commands runs, and "denied"
// otherwise. Each click or key brings one question, and a yes makes room for one more.
export interface AgentsWriteMethods {
  // Whether a rule or a skill applies on this computer. With `here` false its file is left as it is, not deleted.
  "agents.setHere": {
    args: { id: string; here: boolean };
    value: { readonly answer: "done" | "declined" };
  };
  // Puts back the line Gemini reads the shared rules through, and writes the files that waited for it.
  "agents.addLead": {
    args: Record<string, never>;
    value: { readonly answer: "done" | "declined" };
  };
  // An empty rule: `to` is an assistant's id, or "global" for all of them. `id` is null unless it was made.
  "agents.createRule": {
    args: { to: string };
    value: { readonly answer: "done" | "declined"; readonly id: string | null };
  };
  // Adds the words of a shared rule at the end of that assistant's own rule. `id` is the rule they went into.
  "agents.copyRule": {
    args: { id: string; to: string };
    value: { readonly answer: "done" | "declined"; readonly id: string | null };
  };
  // A skill for all the person's computers, with its name and one line of up to 1,000 characters for what it does.
  // "unfit" for a name taken in Agents or on this disk, and for "tisty" and the names Tisty ships.
  "agents.createSkill": {
    args: { name: string; about: string; to: Whom };
    value: { readonly answer: "done" | "declined"; readonly id: string | null };
  };
  // Changes whom a skill is for, all its files at once or none of them. `ids` holds one document of it: one skill for
  // each call. The copies in the folders it leaves stay there, and so does a file already in its new place with other
  // words: the person is told of both.
  "agents.moveSkill": {
    args: { ids: readonly [string]; to: Whom };
    value: { readonly answer: "done" | "declined" };
  };
}

// Written by scripts/plugin-kit.mjs from what crates/tisty-plugin/src/calls declares: do not edit.

export interface CaptureKeepArgs {
  /** The id of the mode, as the manifest names it. */
  readonly mode: string;
  /** What the person wrote. */
  readonly text: string;
}

export interface CardChangedArgs {
  /** The id of the document the card is over. */
  readonly doc: string;
  /** Whether the person is writing in it now. */
  readonly editing: boolean;
  /** Whether the document is locked or archived, so nothing the card asks to write will be. */
  readonly locked: boolean;
}

export interface CardOpenMenuArgs {
  /** The place of the document the menu is of, as agents.get tells it in at. */
  readonly at: string;
  /** How far from the left of the page it opens, in pixels, such as where the button pressed is. */
  readonly x: number;
  /** How far from the top of the page it opens, in pixels. */
  readonly y: number;
}

export interface CardResizeArgs {
  /**
   * How tall what the card says is, in pixels. With 0 it takes no room, as when it has nothing to
   * say.
   */
  readonly height: number;
}

export interface CommandRunArgs {
  /** The id of the command, as the manifest names it. */
  readonly command: string;
  /** The value of the option the person took in the + of a section of tree.show. */
  readonly choice?: string;
  /** The id of the document it was run on. It comes only when the plugin may read it. */
  readonly doc?: string;
  /** The id of the folder it was run on. It comes only when the plugin may read it. */
  readonly folder?: string;
  /** The id of the list it was run on. It comes only when the plugin may read it. */
  readonly list?: string;
  /** The id of the task it was run on. It comes only when the plugin may read it. */
  readonly task?: string;
  /** The id of the plugin's own view, when it was run on that entry of the sidebar. */
  readonly view?: string;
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

export interface EventsChangedArgs {
  /** The tasks that changed, of those the plugin may read. Empty for any other kind. */
  readonly items: readonly TaskChange[];
  /** What kind of thing changed. */
  readonly kind: EventKind;
  /** Whether more changed than is named: read again what you show. */
  readonly more: boolean;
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

export interface LookChangedArgs {
  /** Whether it is dark. */
  readonly dark: boolean;
  /** The colors a folder or a list can wear. */
  readonly hues: Hues;
  /** The language Tisty speaks: en, es or fr. */
  readonly language: string;
  /** The shadow of what floats, as CSS writes it. */
  readonly lift: string;
  /** The colors Tisty wears now. */
  readonly theme: Theme;
  /** The color of what is late. */
  readonly urgent: string;
}

export interface NetworkFetchArgs {
  /** An https address, on its own port and with no user in it, of a host the person approved. */
  readonly url: string;
  /** What to send, up to 500 KB of text. GET and HEAD take none. */
  readonly body?: string;
  /**
   * Up to 32 headers. Cookies, the host, the origin, the user agent and how the body travels are
   * Tisty's to say, never the plugin's.
   */
  readonly headers?: Readonly<Record<string, string>>;
  /** What the request does. Left out, it is GET. */
  readonly method?: Verb;
}

export interface NoticesShowArgs {
  /** What it says, shown on one line. The heading is the plugin's name, which Tisty writes. */
  readonly text: string;
  /** Where it takes the person when it is pressed. Left out, it brings Tisty to the front. */
  readonly open?: NoticeOpens;
}

export type PingArgs = Record<string, never>;

export type PlatformListWslArgs = Record<string, never>;

export interface ProcessesRunArgs {
  /** The name of the script. It ends in .ps1, .sh, .py or .js, and that says what runs it. */
  readonly name: string;
  /** The script, whole, up to 64 KB of UTF-8. The person reads all of it before they say yes. */
  readonly script: string;
  /** How long it may run, from 1,000 to 600,000 milliseconds. Left out, it is 60,000. */
  readonly timeoutMs?: number;
}

export type SettingsChangedArgs = Record<string, never>;

export type SettingsGetArgs = Record<string, never>;

export interface StoreDeleteArgs {
  /** The name it was kept under. */
  readonly key: string;
}

export interface StoreGetArgs {
  /** The name it was kept under. */
  readonly key: string;
}

export type StoreListArgs = Record<string, never>;

export interface StoreSetArgs {
  /** A name the plugin chooses, with no control characters. It is never a path. */
  readonly key: string;
  /** Any JSON, up to 64 KB once written. */
  readonly value: unknown;
}

export type SyncCheckArgs = Record<string, never>;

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

export interface TreeShowArgs {
  /** The whole tree, every time: what the last call said and this one does not is gone. */
  readonly rows: readonly TreeRow[];
  /** The id of the tree in the manifest. */
  readonly tree: string;
}

export type UiCopyArgs =
  | {
      /** The id of the task. */
      readonly task: string;
      readonly doc?: never;
    }
  | {
      /** The id of the document, as docs.list or the links give it. */
      readonly doc: string;
      readonly task?: never;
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

export interface UiSetItemsArgs {
  /** The entries that change, each named once. All of them change, or none. */
  readonly items: readonly ItemChange[];
}

// Written by scripts/plugin-kit.mjs from what crates/tisty-plugin/src/calls declares: do not edit.

export interface RefusalData {
  readonly absent: LacksData;
  readonly barred: LacksData;
  readonly changed: ChangedData;
  readonly denied: LacksData;
  readonly invalid: InvalidData;
  readonly unfit: UnfitData;
}

export interface TistyMethods {
  /**
   * Lists the documents the plugin reaches. Up to 500 at a time, oldest first, without their words.
   * A locked or archived one comes only with docs.locked. A folder that is not there, or out of its
   * reach, gives none. Permission `docs.read` (minimal) or `docs.private` (risky). Since 1.0.
   */
  "docs.list": { args: DocsListArgs; value: ListOfDocCard };
  /**
   * Reads one document the plugin reaches. A locked or archived document is read only with
   * docs.locked. Permission `docs.read` (minimal) or `docs.private` (risky). Since 1.0.
   */
  "docs.get": { args: DocsGetArgs; value: DocRead };
  /**
   * Lists the folders the plugin reaches. In the person's order. They come all at once. Permission
   * `docs.read` (minimal). Since 1.0.
   */
  "docs.listFolders": { args: DocsListFoldersArgs; value: ListOfFolderCard };
  /**
   * Puts a text in place of all a document says. Only while print names what it says now. Tisty
   * keeps what it said before in its history, and tells the person unless the entry is their own.
   * Permission `docs.write` (medium). Since 1.0.
   */
  "docs.update": { args: DocsUpdateArgs; value: DocWritten };
  /**
   * Adds a text at the end of a document. Tisty keeps what it said before in its history, and tells
   * the person unless the entry is their own. Permission `docs.write` (medium). Since 1.0.
   */
  "docs.append": { args: DocsAppendArgs; value: DocWritten };
  /**
   * Adds an entry to a type, the way that type is written. Under today for a type written by days,
   * or one more for a type written by entries. The type says whose word an entry is: the person's
   * own, through an official plugin, or the plugin's. An idea or a note holds up to 140 characters.
   * Permission `docs.write` (medium). Since 1.0.
   */
  "docs.addEntry": { args: DocsAddEntryArgs; value: DocWritten };
  /**
   * Creates a document in a folder the plugin reaches, or loose. Tisty tells the person. Permission
   * `docs.write` (medium). Since 1.0.
   */
  "docs.create": { args: DocsCreateArgs; value: DocWritten };
  /**
   * Lifts the mark an assistant left on an idea. The words stay as they are. Permission
   * `docs.write` (medium). Since 1.0.
   */
  "docs.unflag": { args: DocsUnflagArgs; value: DocWritten };
  /**
   * Moves an entry from a document written by entries, such as the ideas, to a task, another
   * document or the diary. It is written there first and taken off here next, so it may be in both
   * places, never in none: removed says which. A task also needs tasks.write. Through an official
   * plugin it stays the person's own word, and in the diary it always is. Another plugin may take
   * it only to a document that already has ideas. Permission `docs.write` (medium). Since 1.0.
   */
  "docs.moveEntry": { args: DocsMoveEntryArgs; value: EntryMoved };
  /**
   * Searches the documents the plugin reads, best match first. It looks in titles and words with
   * Tisty's own search, and never says that something out of reach matched. A locked or archived
   * document is found only with docs.locked. Permission `docs.read` (minimal) or `docs.private`
   * (risky). Since 1.0.
   */
  "docs.search": { args: DocsSearchArgs; value: SomeOfDocFound };
  /**
   * Finds the plugin's own blocks in the documents it reads. The mermaid and mmd blocks are the
   * plugin's own only while it draws them. An archived document is never looked at, and a locked
   * one only with docs.locked. Permission `docs.read` (minimal) or `docs.private` (risky), and also
   * `ui.blocks` (minimal). Since 1.0.
   */
  "docs.listBlocks": { args: DocsListBlocksArgs; value: SomeOfBlockFound };
  /**
   * Reads the links between the tasks and the documents the plugin reaches. With the tags and the
   * files beside them. It is null while Tisty has not read the links yet. Permission `links.read`
   * (minimal). Since 1.0.
   */
  "links.getNetwork": { args: LinksGetNetworkArgs; value: Network | null };
  /**
   * Reads what is beside one task or document. It names only what the plugin reaches. It is null
   * for a tag or a file, and while Tisty has not read the links yet. Permission `links.read`
   * (minimal). Since 1.0.
   */
  "links.getCard": { args: LinksGetCardArgs; value: LinkCard | null };
  /**
   * Reads the size of a file beside something the plugin reaches.  Permission `links.read`
   * (minimal). Since 1.0.
   */
  "links.getFile": { args: LinksGetFileArgs; value: FileFacts };
  /**
   * Reads a small picture of a file beside something the plugin reaches. It is null for what is no
   * picture, or is not on this computer. Permission `links.read` (minimal). Since 1.0.
   */
  "links.getPreview": { args: LinksGetPreviewArgs; value: Preview | null };
  /**
   * Opens Tisty's own menu of one place of the document, to pause or resume it. It opens once for a
   * click or a key in the card, within a second, and never out of the card. Tisty draws it, names
   * the place and does what the person chooses. It answers the same whatever they choose, or if
   * there is nothing to choose there. Permission `ui.cards` (minimal). Since 1.0.
   */
  "card.openMenu": { args: CardOpenMenuArgs; value: null };
  /**
   * Says how tall the plugin's card over a document is. Say it once the card is drawn and after
   * each card.changed. A page with no height is one the browser slows down, so measure it there and
   * then, not when it is told of a new size. Tisty keeps the height for each document and opens it
   * so the next time. Permission `ui.cards` (minimal). Since 1.0.
   */
  "card.resize": { args: CardResizeArgs; value: null };
  /**
   * Sends a request to a host the person approved. Tisty sends it, since a frame reaches nothing by
   * itself. A redirect is followed only to another approved host. Permission `network` (risky).
   * Since 1.0.
   */
  "network.fetch": { args: NetworkFetchArgs; value: Fetched };
  /**
   * Shows a notice of the system under the plugin's own name. None goes out while the person writes
   * in focus mode. A newer one of the plugin takes the place of the last. Permission `notices.show`
   * (medium). Since 1.0.
   */
  "notices.show": { args: NoticesShowArgs; value: Shown };
  /**
   * Lists every Linux the person has on Windows. It reads what is registered and what runs, and
   * starts none. They come all at once. Permission `platform.wsl` (critical). Since 1.0.
   */
  "platform.listWsl": { args: PlatformListWslArgs; value: ListOfWslDistro };
  /**
   * Asks the person to run a script once on this computer. They read it whole every time, and a yes
   * is never remembered. It reads no input and runs in an empty folder of its own. When it ends, or
   * the plugin or Tisty does, Tisty ends what it started too, but for what steps out on purpose.
   * Permission `processes.run` (critical). Since 1.0.
   */
  "processes.run": { args: ProcessesRunArgs; value: ProcessEnded };
  /**
   * Reads what the person chose for this plugin. Every setting its manifest names, each with its
   * default where nothing was chosen. Only the person writes them. When one changes, Tisty calls
   * the plugin with settings.changed. Permission `settings.own` (minimal). Since 1.0.
   */
  "settings.get": {
    args: SettingsGetArgs;
    value: Readonly<Record<string, boolean | string | number | null>>;
  };
  /**
   * Reads what the plugin kept under a name. What a plugin keeps is its own, stays on this computer
   * and leaves with the plugin. Permission `store.own` (minimal). Since 1.0.
   */
  "store.get": { args: StoreGetArgs; value: Stored };
  /**
   * Keeps something under a name, in place of what was there. It is never synced to the person's
   * other computers, so a plugin has to work with nothing kept. Permission `store.own` (minimal).
   * Since 1.0.
   */
  "store.set": { args: StoreSetArgs; value: null };
  /**
   * Lets go of what the plugin kept under a name. Every other name stays as it is. Permission
   * `store.own` (minimal). Since 1.0.
   */
  "store.delete": { args: StoreDeleteArgs; value: Deleted };
  /**
   * Lists the names the plugin kept something under. In alphabetical order. They come all at once.
   * Permission `store.own` (minimal). Since 1.0.
   */
  "store.list": { args: StoreListArgs; value: ListOfKey };
  /**
   * Tells how this computer syncs and when it last did. It never tells where, with whom or under
   * which account. Permission `sync.status` (medium). Since 1.0.
   */
  "sync.check": { args: SyncCheckArgs; value: SyncState };
  /**
   * Lists the tasks the plugin reaches. Up to 500 at a time, oldest first. One that was dropped, or
   * put out of sight, is never told. A list that is not there, or out of its reach, gives none.
   * Permission `tasks.read` (minimal). Since 1.0.
   */
  "tasks.list": { args: TasksListArgs; value: ListOfTaskCard };
  /**
   * Reads one task whole: its description, its steps and its page. An open one or a done one.
   * Permission `tasks.read` (minimal). Since 1.0.
   */
  "tasks.get": { args: TasksGetArgs; value: TaskRead };
  /**
   * Lists the lists of tasks the plugin reaches. In the person's order. They come all at once.
   * Permission `tasks.read` (minimal). Since 1.0.
   */
  "tasks.listLists": { args: TasksListListsArgs; value: ListOfListCard };
  /**
   * Creates a task in a list the plugin reaches. Tisty writes it as this computer's agent and tells
   * the person. Permission `tasks.write` (medium). Since 1.0.
   */
  "tasks.create": { args: TasksCreateArgs; value: TaskWritten };
  /**
   * Changes the title, the days or the list of a task an assistant owns. What is left out stays as
   * it was. Asking for what it already says writes nothing. Tisty writes it as this computer's
   * agent and tells the person. Permission `tasks.write` (medium). Since 1.0.
   */
  "tasks.update": { args: TasksUpdateArgs; value: TaskWritten };
  /**
   * Adds, ticks and unticks the steps of a task an assistant owns. All in one go, or nothing.
   * Permission `tasks.write` (medium). Since 1.0.
   */
  "tasks.updateSteps": { args: TasksUpdateStepsArgs; value: TaskWritten };
  /**
   * Leaves a note in a task's journal. Also on a task of the person's. Tisty writes it as this
   * computer's agent and tells the person. Permission `tasks.write` (medium). Since 1.0.
   */
  "tasks.addNote": { args: TasksAddNoteArgs; value: NoteWritten };
  /**
   * Lists the notes in a task's journal. Newest first, each cut past 10,000 characters. A secret
   * Tisty knows by its shape comes cut out. Permission `tasks.journal` (medium) and `tasks.read`
   * (minimal). Since 1.0.
   */
  "tasks.listNotes": { args: TasksListNotesArgs; value: ListOfTaskNote };
  /**
   * Lists the pull requests, issues and pending items filed on a task. They come all at once.
   * Permission `tasks.journal` (medium) and `tasks.read` (minimal). Since 1.0.
   */
  "tasks.listRecords": { args: TasksListRecordsArgs; value: ListOfTaskRecord };
  /**
   * Searches the tasks the plugin reads, open and done, in the order the window shows them. It
   * finds a task by what tasks.get tells of it: its title, description, tags, steps and, where
   * docs.read reaches it, its page. It never says that something out of reach matched. Permission
   * `tasks.read` (minimal). Since 1.0.
   */
  "tasks.search": { args: TasksSearchArgs; value: SomeOfTaskFound };
  /**
   * Says which rows a folder of Tisty's own shows in the sidebar. Tisty draws them. The words come
   * from the manifest: only the names of agents and skills are free. A row that names what the
   * plugin may not read, or what is not under the root, is left out without a word, and a document
   * of the folder that no row names goes at the end, so none is hidden. Tisty keeps the last tree
   * on this computer and shows it when it opens, until the plugin is turned off, removed or
   * updated. One plugin draws a folder at a time: Tisty's own first, and otherwise the first by its
   * id. Permission `ui.trees` (minimal). Since 1.0.
   */
  "tree.show": { args: TreeShowArgs; value: null };
  /**
   * Copies the link of a task or a document. It copies once for each click or key in the frame that
   * asks, within a second of it, and otherwise nothing. It answers the same whether or not it
   * copied, so a plugin learns nothing it could not read. Permission `ui.copy` (medium). Since 1.0.
   */
  "ui.copy": { args: UiCopyArgs; value: null };
  /**
   * Opens a task, a document, a tag, a file or the plugin's own settings in Tisty. It answers the
   * same whether or not there is such a thing, so a plugin learns nothing it could not read.
   * Permission `ui.open` (minimal). Since 1.0.
   */
  "ui.open": { args: UiOpenArgs; value: null };
  /**
   * Shows, hides, disables, marks or counts the plugin's own entries. Only what its manifest
   * declares, and never its words: titles and reasons come from the manifest. It lasts while the
   * plugin is on, so a plugin says it again when it starts. Permission `ui.bars` (minimal) or
   * `ui.views` (minimal). Since 1.0.
   */
  "ui.setItems": { args: UiSetItemsArgs; value: null };
}

export interface PluginMethods {
  /**
   * Tells the plugin that something changed, here or on another computer. It says how things ended,
   * not each step, and only while a page of the plugin is open: read once when it opens. While the
   * page has not answered one, the next ones of its kind are told together. Permission
   * `events.hear` (minimal). Since 1.0.
   */
  "events.changed": { args: EventsChangedArgs; value: null };
  /**
   * Hands the plugin what the person wrote in one of its modes of the quick capture. To answer is
   * to say the words are kept, so answer once they are written. With an error or no answer they
   * stay in the capture and the person may send them again: the same words can come twice, and are
   * never lost. A plugin with no commands has its page opened when the person chooses the mode and
   * closed a minute after its last answer: what is not written by then is lost. Permission
   * `ui.capture` (risky). Since 1.0.
   */
  "capture.keep": { args: CaptureKeepArgs; value: null };
  /**
   * Tells a card to look at its document again. It comes when any of these changes, and with the
   * same ones when the words or the files of the document did. The first ones come in the hello of
   * the page, as card. Another document is another page. Permission `ui.cards` (minimal). Since
   * 1.0.
   */
  "card.changed": { args: CardChangedArgs; value: null };
  /**
   * Runs one of the plugin's commands, which the person chose. Answer when it is done. Until then
   * the plugin may open and ask what a click of the person lets it. Permission `ui.commands`
   * (minimal). Since 1.0.
   */
  "command.run": { args: CommandRunArgs; value: null };
  /**
   * Tells the plugin that Tisty changed its colors or its language. The first ones come in the
   * hello a page starts with, in the same shape. No permission. Since 1.0.
   */
  "look.changed": { args: LookChangedArgs; value: null };
  /**
   * Asks the plugin whether it still answers. Any answer will do. A page that gives none stops, and
   * Tisty tells the person. No permission. Since 1.0.
   */
  ping: { args: PingArgs; value: null };
  /**
   * Tells the plugin that the person changed one of its settings. In whichever window they did.
   * Read them again with settings.get. Permission `settings.own` (minimal). Since 1.0.
   */
  "settings.changed": { args: SettingsChangedArgs; value: null };
}

// What a plugin adds to the window, as its manifest declares it and Tisty checked it.
// Where an option goes: the menu of a document, a task, a folder or a list, or that of the plugin's own entry in the
// sidebar. It goes last there, under the plugin's name, and only where the plugin may read what the menu opened on.
export type BarPlace = "doc" | "tasks" | "folder" | "list" | "view";

// What must hold for an option to show; Tisty judges it and the plugin is not asked. `types` are "doc", "diary", "ideas"
// or the plugin's own, and with `locked` goes only on a document. `archived` goes on a document, a folder or a list.
// A locked or archived document is read only with docs.locked, and a private one, as the diary is at first, only with
// docs.private: without it, an option for them never shows.
export interface BarWhen {
  readonly types?: readonly string[];
  readonly locked?: boolean;
  readonly archived?: boolean;
}

export interface PluginCommand {
  readonly id: string;
  readonly title: string;
}

export interface PluginView {
  readonly id: string;
  readonly title: string;
  readonly icon: string;
  readonly entry: string;
}

export interface PluginBarItem {
  readonly id: string;
  readonly title: string;
  readonly where: BarPlace;
  readonly command: string;
  // One of the icons a view takes; without it, a puzzle piece.
  readonly icon?: string;
  readonly when?: BarWhen;
  // Why it cannot be chosen, said while the plugin has it disabled with `ui.setItems`.
  readonly reason?: string;
}

export interface PluginBlock {
  readonly language: string;
  readonly title: string;
  readonly entry: string;
  // A page of its own where the block is worked on at length and written back to its fence.
  readonly window?: string;
  // A page never shown, asked with `block.picture` for the block as an SVG where no page runs: on paper and in Word.
  readonly picture?: string;
  readonly starter?: string;
}

export interface PluginChoice {
  readonly id: string;
  readonly title: string;
}

// The person's choices, drawn by Tisty in Settings, Plugins under settings.own; a folder is one of Tisty's, by its id.
export type PluginSetting = {
  readonly id: string;
  readonly title: string;
  readonly hint?: string;
} & (
  | { readonly type: "toggle"; readonly default: boolean }
  | { readonly type: "choice"; readonly options: readonly PluginChoice[]; readonly default: string }
  | { readonly type: "text"; readonly default: string }
  | {
      readonly type: "number";
      readonly min: number;
      readonly max: number;
      readonly step: number;
      readonly default: number;
    }
  | { readonly type: "folder" }
);

// A mode of the quick capture, beside Tisty's own, under ui.capture. The window, its keys and the field are Tisty's:
// the plugin hears nothing until the person keeps the words, and then only those kept in its own mode, sent to its main
// page as a `capture` call. `to` tells the person where they go. `most` holds them to that many characters.
export interface PluginCapture {
  readonly id: string;
  readonly title: string;
  readonly icon: string;
  readonly hint: string;
  readonly to: string;
  readonly most?: number;
}

// The page that shows the documents of a type: one the plugin declares, under ui.sheets, or one it does not, under the
// risky ui.sheets.others, which a loose package may not hold. Each kind is asked for by a permission of its own. With
// "own" the page draws the document; with "days", for a type written by days, Tisty draws them and the page sits above
// them and says its height with `sheet.resize`. Tisty always draws who shows it and a way out to the document as any other,
// and opens it so when the plugin may not read it, or write it where the type is not its own.
// `menu` names up to 3 of the plugin's commands for the entry the type has in the sidebar.
export interface PluginSheet {
  readonly kind: string;
  readonly entry: string;
  readonly layout: "own" | "days";
  readonly menu?: readonly string[];
}

export interface PluginStart {
  readonly id: string;
  readonly title: string;
  readonly source: string;
}

export interface PluginCreate {
  readonly id: string;
  readonly title: string;
  readonly language: string;
  readonly folder?: { readonly title: string; readonly icon?: string; readonly hue?: string };
  readonly starts: readonly PluginStart[];
}

// The rows of a folder of Tisty's own in the sidebar, under ui.trees. Tisty draws them as its own; the plugin says which go
// with `tree.show`, naming what is declared here, so every word that may appear there comes with the package. In a note,
// `{name}` stands for the name of an agent or a skill, said with the row. An action runs one of the plugin's commands,
// which asks for ui.commands too.
export interface PluginTree {
  readonly id: string;
  readonly root: "agents";
  readonly sections?: readonly PluginChoice[];
  readonly states?: readonly PluginTreeState[];
  readonly notes?: readonly PluginChoice[];
  readonly actions?: readonly PluginTreeAction[];
}

// The dot of a document: green, hollow amber, amber, red or hollow gray.
export type PluginTone = "ok" | "warns" | "waits" | "failed" | "off";

export interface PluginTreeState extends PluginChoice {
  readonly tone: PluginTone;
}

export interface PluginTreeAction extends PluginChoice {
  readonly command: string;
}

// A card over the text of each document in a folder Tisty itself knows, under ui.cards, for a plugin that reads that folder.
// Tisty always draws above it what the document is, whose, how it stands and all the person approves, and under the text its
// own buttons. The card of one of Tisty's own plugins takes the place of the rest; any other comes after it, under its name.
export interface PluginCard {
  readonly id: string;
  readonly title: string;
  readonly root: "agents";
  readonly entry: string;
}

export interface Contributes {
  readonly commands: readonly PluginCommand[];
  readonly views: readonly PluginView[];
  readonly bars: readonly PluginBarItem[];
  readonly blocks: readonly PluginBlock[];
  readonly settings?: readonly PluginSetting[];
  readonly captures?: readonly PluginCapture[];
  readonly sheets?: readonly PluginSheet[];
  readonly create?: readonly PluginCreate[];
  readonly trees?: readonly PluginTree[];
  readonly cards?: readonly PluginCard[];
}

export interface PluginSettingWords {
  readonly title?: string;
  readonly hint?: string;
  readonly options?: Readonly<Record<string, string>>;
}

export interface PluginCaptureWords {
  readonly title?: string;
  readonly hint?: string;
  readonly to?: string;
}

export interface PluginCreateWords {
  readonly title?: string;
  readonly folder?: string;
  readonly starts?: Readonly<Record<string, string>>;
}

export interface PluginTreeWords {
  readonly sections?: Readonly<Record<string, string>>;
  readonly states?: Readonly<Record<string, string>>;
  readonly notes?: Readonly<Record<string, string>>;
  readonly actions?: Readonly<Record<string, string>>;
}

// What Tisty shows of a plugin in one language, from the package's `locales/<language>.json`.
export interface PluginLocale {
  readonly name?: string;
  readonly description?: string;
  readonly commands?: Readonly<Record<string, string>>;
  readonly views?: Readonly<Record<string, string>>;
  readonly bars?: Readonly<Record<string, string>>;
  // Why an option is disabled, by the id of the option.
  readonly reasons?: Readonly<Record<string, string>>;
  // Keyed by the block's language, which is how a block is named.
  readonly blocks?: Readonly<Record<string, string>>;
  readonly settings?: Readonly<Record<string, PluginSettingWords>>;
  readonly captures?: Readonly<Record<string, PluginCaptureWords>>;
  readonly create?: Readonly<Record<string, PluginCreateWords>>;
  readonly trees?: Readonly<Record<string, PluginTreeWords>>;
  readonly cards?: Readonly<Record<string, string>>;
  // Keyed by the kind of a type of document the manifest declares. Settings shows it over the kind, never instead of it.
  readonly documents?: Readonly<Record<string, string>>;
}

export interface OpenPlugin {
  readonly id: string;
  // The mark of the installed package: with another one, its frames start again.
  readonly print?: string;
  readonly name: string;
  // Who answers for it: nobody, Tisty's directory, or Tisty after reviewing it.
  readonly provenance?: "loose" | "listed" | "reviewed" | "reviewedToChangeTisty";
  readonly contributes: Contributes;
  readonly granted: readonly string[];
  // What it asks for that the person left off and can turn on in Settings.
  readonly off?: readonly string[];
  // By language; the window falls back to "en", then to `name` and the manifest's titles.
  readonly locales?: Readonly<Record<string, PluginLocale>>;
  // It may draw the `mermaid` and `mmd` fences. Only the one the person has draw them carries those blocks.
  readonly drawsMermaid?: boolean;
  // The kinds of event the person let it hear; its frames are told of each, with no answer expected.
  readonly hears?: readonly string[];
  // Its colours, checked by Tisty: by mode, each token to its #hex. A mode it leaves out stays Tisty's.
  readonly theme?: PluginTheme;
}

export interface PluginTheme {
  readonly light: Readonly<Partial<Record<ThemeToken, string>>>;
  readonly dark: Readonly<Partial<Record<ThemeToken, string>>>;
}

export type CommandAsked = CommandRunArgs;
export type CaptureAsked = CaptureKeepArgs;

// What a plugin may read of the files outside Tisty the person approved on this computer, named from their base.
export interface LinkedFile {
  readonly path: string;
  readonly bytes: number;
}

export interface LinkedList {
  readonly items: readonly LinkedFile[];
  // Whether there are more than the 2,000 it goes through.
  readonly more: boolean;
  // The approved names the system keeps from Tisty, whole or in part: what they hold is missing from `items`. With
  // nothing left to list, the call is refused as "barred" instead.
  readonly barred?: readonly string[];
}

export interface LinkedText {
  readonly path: string;
  readonly body: Body;
}

// Where a file stands against what Tisty last wrote there for the plugin. A file it never wrote is
// "unwritten", whether or not there is one on disk. One the system keeps from Tisty is "unreadable" with "barred" for why.
export type LinkedSaid =
  | { state: "unwritten" }
  | { state: "synced" }
  | { state: "pending" }
  | { state: "outside"; mine: boolean; gone: boolean }
  | { state: "both" }
  | { state: "linked" }
  | { state: "unreadable"; why: string };

export interface LinkedBackup {
  readonly n: number;
  readonly bytes: number;
  readonly pinned: boolean;
  readonly savedAt: string | null;
}

export interface LinkedStatus {
  readonly path: string;
  readonly doc: string | null;
  readonly said: LinkedSaid;
  readonly kept: readonly LinkedBackup[];
}

// The names the plugin may use from now on, each as its manifest gives it. "declined" when the person said no to the
// question, now or before.
export interface LinkedApproved {
  readonly answer: "done" | "declined";
  readonly approved: readonly string[];
}

// "done" also when a file the plugin wrote already says so. "changed" when the file or its document moved while the
// person looked, "failed" when it could not be written. The others are why the person was never asked for that one.
export type LinkedAnswer =
  | "done"
  | "declined"
  | "changed"
  | "failed"
  | "unfit"
  | "too-big"
  | "missing"
  | "barred"
  | "denied";

// How each file ended. "done" when at least one was.
export interface LinkedChanged {
  readonly answer: "done" | "declined";
  readonly items: readonly { readonly path: string; readonly answer: LinkedAnswer }[];
}

// "write" takes the document whose words go there; "delete" takes away a file the plugin wrote.
export interface LinkedWrite {
  readonly path: string;
  readonly do: "write" | "delete";
  readonly doc?: string;
}

// "file" brings what the file says now into its document, which "docs.write" must reach; "copy" puts back the copy with
// that number in "linked.check"; "neither" leaves the file as it is and forgets the plugin wrote it, with nothing to ask.
export interface LinkedMove {
  readonly path: string;
  readonly keep: "file" | "copy" | "neither";
  readonly copy?: number;
}

// Up to 50 files, each named once, in one question: the person may leave out any of them, and one that cannot be
// written stops no other. A no to the question counts as one. A change alone is refused as a call when it cannot be asked
// for. With more than one, past 4 MB of documents in all the rest are "too-big", and a file of more than 256 KB is
// "unfit": each of those may still be asked for alone.
export interface LinkedMethods {
  // Asks the person for these names of the manifest, or for all of them, and waits for their answer.
  // Only within a second of a click or a key in the view that asks, or while one of its commands runs, and "denied"
  // otherwise. Each click or key brings one question, and a yes makes room for one more. A no stands until Tisty
  // opens again.
  "linked.ask": { args: { patterns?: readonly string[] }; value: LinkedApproved };
  // Asks the person to write a document's words into a file, or to take away one the plugin wrote. Tisty
  // works out the bytes and shows what changes; the plugin learns only how it ended. "unfit" when
  // the document may not go there or something is wrong with the file there, without saying what. It asks under
  // the same conditions as "linked.ask", and after three noes in a row it stops until Tisty opens again.
  "linked.propose": { args: { changes: readonly LinkedWrite[] }; value: LinkedChanged };
  // For a file the plugin wrote that moved outside, asked as "linked.propose" is. To write the document over it again,
  // propose it.
  "linked.resolve": { args: { changes: readonly LinkedMove[] }; value: LinkedChanged };
  "linked.list": { args: Record<string, never>; value: LinkedList };
  "linked.get": { args: { path: string }; value: LinkedText };
  // Every file the plugin wrote, or the one it names, under any of the linked permissions.
  "linked.check": { args: { path?: string }; value: Listed<LinkedStatus> };
}

export type ThemeToken = keyof Theme;
export type Look = LookChangedArgs;

// The document a sheet shows. Tisty sends it again as `sheet.changed` when any of it changes or the document says something else:
// read it then with docs.read. `book` is the title of the document it is a page of.
export interface SheetTold {
  // Null for a day the person closed: Tisty shows it under the page, which only takes today's words.
  readonly doc: string | null;
  readonly title: string | null;
  readonly book: string | null;
  readonly today: string;
  // With "days", whether today takes an entry, whatever page is on the screen.
  readonly writable: boolean;
}
// The document a card is over. It comes again as `card.changed`.
export type CardTold = CardChangedArgs;

export type PageKind = "main" | "view" | "block" | "block-window" | "block-picture" | "sheet" | "card";

export interface Hello {
  readonly tisty: number;
  readonly kind: "hello";
  readonly api: string;
  readonly page: PageKind;
  readonly permissions: readonly string[];
  readonly look: Look;
  // The task, document or tag a view was opened to show, as links.* names it.
  readonly near?: string;
  // Only in a page declared as a sheet.
  readonly sheet?: SheetTold;
  // Only in a page declared as a card.
  readonly card?: CardTold;
}

export type OpenAsked = UiOpenArgs;

// The tisty:// link of a task or a document the plugin reads, copied for the person.
export type CopyAsked = UiCopyArgs;

// The licences a plugin and each library it bundles may be under, as SPDX writes them.
export type PluginLicense =
  | "MIT"
  | "ISC"
  | "BSD-2-Clause"
  | "BSD-3-Clause"
  | "Apache-2.0"
  | "MPL-2.0"
  | `${"LGPL" | "GPL" | "AGPL"}-3.0${"" | "-only" | "-or-later"}`;

export type PluginPlatform = "windows" | "macos" | "linux";

export interface PluginPermission {
  readonly id: string;
  readonly required: boolean;
  // Why the plugin needs it, in up to 200 characters.
  readonly why: string;
  readonly class?: "minimal" | "medium" | "risky" | "critical";
  readonly list?: string;
  // The name of a folder to suggest: the person picks the real one. "diary" with `docs.write` is
  // the diary itself; to read it, `docs.private`.
  readonly folder?: string;
  // A folder Tisty itself knows, in place of `folder` and with nothing to pick: "agents" is the AGENTS folder, on
  // every computer, and never another one someone gives that name.
  readonly root?: "agents";
  readonly hosts?: readonly string[];
  readonly on?: "tasks" | "docs" | "links" | "sync";
  // The one type of document `docs.private` reads, `diary` or a plugin's `id/name`, or `ui.sheets` shows. Required there.
  readonly type?: string;
}

// A production library the package carries: each one in its lockfile, never a devDependency.
export interface BundledLibrary {
  readonly name: string;
  readonly version: string;
  readonly license: PluginLicense;
  // Changed by the plugin's own build. Only then may it be one Tisty brings, which is otherwise declared in `uses`.
  readonly modified?: boolean;
}

// The `manifest.json` of a plugin. One that leaves out a field without a `?` is refused, and so is a field not here.
// The package it comes in is at most 2 MB zipped; a shared library is not in it, so it never counts.
export interface PluginManifest {
  readonly id: string;
  readonly name: string;
  readonly version: string;
  readonly description: string;
  readonly author: { readonly name: string; readonly url: string };
  readonly repository: string;
  readonly license: PluginLicense;
  // The versions of Tisty it runs on; two bounds are parted by a comma: ">=1.60.0, <3.0.0".
  readonly tisty: string;
  readonly api: string;
  readonly platforms: readonly PluginPlatform[];
  readonly permissions: readonly PluginPermission[];
  readonly contributes: {
    readonly commands?: readonly PluginCommand[];
    readonly views?: readonly PluginView[];
    readonly bars?: readonly PluginBarItem[];
    readonly blocks?: readonly PluginBlock[];
    readonly settings?: readonly PluginSetting[];
    readonly captures?: readonly PluginCapture[];
    readonly sheets?: readonly PluginSheet[];
    readonly create?: readonly PluginCreate[];
    readonly trees?: readonly PluginTree[];
    readonly cards?: readonly PluginCard[];
  };
  // Libraries Tisty brings, as "name@major". Its frames load each from `@uses/<name@major>/` beside its own files.
  readonly uses?: readonly string[];
  // What it carries beyond those, which asks for the `libraries.bundled` permission as required.
  readonly bundles?: readonly BundledLibrary[];
  readonly linked?: readonly string[];
  readonly theme?: Partial<PluginTheme>;
  // The types of document it declares, which Tisty checks field by field.
  readonly documents?: readonly object[];
}

export type Outcome =
  | "ran"
  | "failed"
  | "timed-out"
  | "cut-by-agent"
  | "changed"
  | "unregistered"
  | "not-allowed"
  | "no-interpreter"
  | "not-started"
  | "distro-unread"
  | "turned-off";

export interface Times {
  readonly calls: number;
  readonly timed: number;
  readonly typicalMs: number | null;
  readonly slowMs: number | null;
  readonly slowShare: number | null;
  readonly timeoutS: number | null;
  readonly unchecked: number;
}

export interface Counts {
  readonly timedOut: number;
  readonly cutByAgent: number;
  readonly failed: number;
  readonly changed: number;
  readonly noInterpreter: number;
  readonly notStarted: number;
  readonly unregistered: number;
  readonly distroUnread: number;
  readonly notAllowed: number;
  readonly turnedOff: number;
  readonly published: number;
}

export interface Part extends Times {
  readonly name: string | null;
}

export interface Tool extends Part {
  readonly ran: number;
  readonly totalMs: number;
  readonly acted: number;
}

export interface Rest {
  readonly tools: number;
  readonly calls: number;
  readonly totalMs: number;
}

export interface Day {
  readonly day: string;
  readonly calls: number;
  readonly unchecked: number;
  readonly acted: number;
}

export interface Slow {
  readonly at: string;
  readonly tool: string | null;
  readonly tookMs: number;
  readonly acted: boolean;
}

export type PartKind = "reliable" | "effect" | "fast" | "fits";

export type Why =
  | "all"
  | "some"
  | "published"
  | "on"
  | "spread"
  | "never"
  | "early"
  | "unseen"
  | "said"
  | "few"
  | "narrow"
  | "silent"
  | "unasked"
  | "deaf"
  | "mute"
  | "speaks"
  | "beside";

export type Advice = "verify" | "narrow" | "faster" | "deadline" | "reason" | "leave";

export interface ScorePart {
  readonly kind: PartKind;
  readonly grade: number | null;
  readonly why: Why;
  readonly advice: Advice | null;
  readonly count?: number;
  readonly of?: number;
  readonly share?: number;
  readonly name?: string;
  readonly to?: string;
}

export type SignalKind = "secret" | "fetched" | "network" | "credentials" | "thirdParty";

export interface Signal {
  readonly kind: SignalKind;
  readonly level: "critical" | "high" | "medium";
}

export interface Wait {
  readonly hours: number;
  readonly ofHours: number;
  readonly calls: number;
  readonly ofCalls: number;
}

/** One version's grade: the running one's is the hook's own; an earlier one's, on its calls alone. */
export interface Graded {
  readonly version: string;
  readonly grade: number | null;
}

export interface Score {
  readonly grade: number | null;
  readonly wait: Wait | null;
  readonly before: number | null;
  readonly cap: "secret" | "fetched" | "weakest" | null;
  readonly since: string | null;
  readonly parts: readonly ScorePart[];
  readonly signals: readonly Signal[] | null;
  /** Latest call first; empty unless calls of two versions or more are in the window. */
  readonly versions: readonly Graded[];
}

export interface Warning {
  readonly slow: boolean;
  readonly unchecked: number;
  readonly most: Outcome | null;
  readonly last: string | null;
}

export interface Meter extends Times {
  readonly hook: string;
  readonly file: string | null;
  readonly counts: Counts;
  readonly ran: number;
  readonly totalMs: number;
  readonly acted: number;
  readonly first: string;
  readonly days: readonly Day[];
  readonly slowest: readonly Slow[];
  readonly tools: readonly Tool[];
  readonly toolsRest: Rest | null;
  readonly seats: readonly Part[];
  /** By the yes each call ran under; empty with one version or none known. */
  readonly versions: readonly Part[];
  /** The version the latest call that said one ran under. */
  readonly version: string | null;
  readonly last: string;
  readonly warning: Warning | null;
  readonly score: Score | null;
}

export interface SkillMeter {
  readonly skill: string;
  readonly uses: number;
  readonly byAgent: number;
  readonly byPerson: number;
  readonly last: string | null;
  readonly usedDays: number;
  readonly unseenIn: readonly string[];
  readonly alwaysTokens: number;
  readonly onUseTokens: number;
}

export type NoticeMethods = Pick<TistyMethods, "notices.show">;

export interface PermissionAsked {
  method: string;
  path?: string;
}

export interface PermissionMethods {
  // `lacks` is what a call of that method would lack, null when nothing, so an option can be left out or explained before
  // it is offered. It needs no permission and brings up no question. `path` is a file as the "linked." methods name it, or
  // a name as "linked.list" says it is barred; without one, it is null while any approved place is within reach.
  // "unknown" for a method Tisty does not have.
  "permissions.check": { args: PermissionAsked; value: { lacks: Lacks | null } };
  // Has Tisty ask the person for what that method lacks, in a dialog of its own, and answers with what is lacking after
  // it, null when nothing. Only within a second of a click or a key in the view that asks, or while one of its commands
  // runs, and "denied" otherwise. Each click or key brings one question, and a yes makes room for one more. Each thing
  // is asked for once until Tisty opens again, and so many in all: past that, as with "never" and with
  // "notifications", it answers what is lacking and asks nothing.
  "permissions.ask": { args: PermissionAsked; value: { lacks: Lacks | null } };
}

// Tisty calls a plugin's page with it when what the system lets through may have changed: check again.
export interface PermissionsChanged {
  "permissions.changed": { args: Record<string, never>; value: null };
}

export type PlatformMethods = Pick<TistyMethods, "platform.listWsl">;

// Up to 500 at a time, oldest first. While `next` is not null there are more: send it back as `after` for those that follow.
export interface Listed<Card> {
  readonly items: readonly Card[];
  readonly next: string | null;
}

// Who worked on a task, under agents.sessions and tasks.read both. `lead` is the last session that led it, known on this
// computer alone and for a week: when it last wrote the task's state, whether it is still open, and whether it still
// counts as leading. Nothing names a session: two of the same client on one computer are told as one in `items`.
export interface TaskSessions extends Listed<TaskClient> {
  readonly lead: { readonly at: string; readonly open: boolean; readonly leading: boolean } | null;
}

export interface TaskClient {
  readonly client: string | null;
  readonly firstAt: string;
  readonly lastAt: string;
  readonly notes: number;
  readonly records: number;
}

export interface SessionMethods {
  "agents.listSessions": { args: { task: string }; value: TaskSessions };
}

export interface ReadMethods {
  "tasks.list": TistyMethods["tasks.list"];
  "tasks.listLists": TistyMethods["tasks.listLists"];
  "tasks.get": TistyMethods["tasks.get"];
  "docs.list": TistyMethods["docs.list"];
  "docs.get": TistyMethods["docs.get"];
  "docs.listFolders": TistyMethods["docs.listFolders"];
  "tasks.search": TistyMethods["tasks.search"];
  "docs.search": TistyMethods["docs.search"];
  "docs.listBlocks": TistyMethods["docs.listBlocks"];
  "sync.check": TistyMethods["sync.check"];
}

export type SettingsMethods = Pick<TistyMethods, "settings.get">;

// A sync round the window sets out for the plugin, under sync.round, as Tisty's own and both ways, only while one of
// its commands runs or its view is in front, and only when Tisty itself would sync. It tells how it ended, never what
// moved; "busy" means a round was already under way, "off" that this computer syncs through nothing, and "held" that
// Tisty does not sync right now (paused, offline, a choice or a limit waiting), so no round set out. A second ask within a minute is refused "busy", past 30 in
// a day "full", and out of the back with no command running "denied".
export interface RoundMethods {
  "sync.round": {
    args: Record<string, never>;
    value: { carried: "came" | "sent" | "both" | "same" | "busy" | "off" | "held" };
  };
}

export type NetworkMethods = Pick<TistyMethods, "network.fetch">;

export type WriteMethods = Pick<
  TistyMethods,
  "tasks.create" | "tasks.update" | "tasks.updateSteps" | "tasks.addNote"
>;

export type DocWriteMethods = Pick<
  TistyMethods,
  "docs.update" | "docs.append" | "docs.addEntry" | "docs.create" | "docs.unflag" | "docs.moveEntry"
>;

export type LinkMethods = Pick<
  TistyMethods,
  "links.getNetwork" | "links.getCard" | "links.getFile" | "links.getPreview"
>;

export type JournalMethods = Pick<TistyMethods, "tasks.listNotes" | "tasks.listRecords">;

export interface BlockSource {
  readonly language: string;
  readonly source: string;
}

// What a block's page may ask for its own fence; `block.open` is there only when the block declares a window,
// and opens it once for each click or key in the block, within a second of it, and is "denied" otherwise.
export interface BlockMethods {
  "block.read": { args: Record<string, never>; value: BlockSource };
  "block.size": { args: { height: number }; value: null };
  "block.open": { args: Record<string, never>; value: null };
}

// What a sheet may ask. "sheet.resize", laid out by days: how tall it is. "sheet.hold", drawing the document itself: the
// whole text as it would write it, said at each change and before its docs.update, or null if there is nothing left. If the
// page goes before that write lands, Tisty makes it, under the same rules; refused, the words wait for the person.
export interface SheetMethods {
  "sheet.resize": { args: { height: number }; value: null };
  "sheet.hold": { args: { text: string | null }; value: null };
}

export type CardMethods = Pick<TistyMethods, "card.resize" | "card.openMenu">;

// What the window of a block may ask: to write the fence on its own needs blocks.write; a proposal only says
// it was heard, and the person's decision comes later as a `block.decided` call. One change at a time, "busy" past it.
export interface BlockWindowMethods {
  "block.read": { args: Record<string, never>; value: BlockSource };
  "block.write": { args: { source: string }; value: null };
  "block.propose": { args: { source: string }; value: null };
  "block.hold": { args: { source: string | null }; value: null };
}

// Tisty calls the block's window with it: `source` is what the fence says from then on.
export interface BlockDecided {
  readonly accepted: boolean;
  readonly source: string;
}

export interface BlockPictureAsked extends BlockSource {
  readonly width: number;
  readonly dark: boolean;
}

// What that page answers: one SVG that says its size in a viewBox or in pixels, with nothing it needs from outside.
// Told late, or said another way, the block leaves as its code. The root's own `style` is dropped.
export interface BlockPicture {
  readonly svg: string;
  readonly letters?: number;
  readonly whole?: boolean;
}

export type StoreMethods = Pick<
  TistyMethods,
  "store.get" | "store.set" | "store.delete" | "store.list"
>;

export type ProcessMethods = Pick<TistyMethods, "processes.run">;

// Written by scripts/plugin-kit.mjs from what crates/tisty-plugin/src/calls declares: do not edit.
/** What the person said when Tisty asked them. */
export type Answer = "done" | "declined";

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

/** Whether a name was let go. */
export interface Deleted {
  /** False when there was nothing under that name. */
  readonly deleted: boolean;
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

/** What a server answered. */
export interface Fetched {
  /** What it said, as text. */
  readonly body: Body;
  /** Of its headers, only content-type, etag, last-modified, link, location and retry-after. */
  readonly headers: Readonly<Record<string, string>>;
  /**
   * The status it gave. One that says something went wrong there is an answer too, not an error.
   */
  readonly status: number;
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

/** The colors a folder or a list can wear, each as CSS writes it. */
export interface Hues {
  readonly amber: string;
  readonly blue: string;
  readonly brown: string;
  /** The one Agents keep for their own. */
  readonly coral: string;
  readonly gray: string;
  readonly green: string;
  readonly indigo: string;
  readonly orange: string;
  readonly pink: string;
  readonly purple: string;
  readonly red: string;
  readonly teal: string;
}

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
  /** The name of the assistant that left it, as the person reads it, or null. */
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
export interface ListOfKey {
  /** What this page holds. */
  readonly items: readonly string[];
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

/** One page of a list that can be read to its end. */
export interface ListOfWslDistro {
  /** What this page holds. */
  readonly items: readonly WslDistro[];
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

/** What a notice opens when it is pressed. */
export type NoticeKind =
  /** A task. It needs ui.open. */
  | "task"
  /** A document. It needs ui.open. */
  | "doc"
  /** One of the plugin's own views. It needs ui.views. */
  | "view";

/** Where a notice takes the person. */
export interface NoticeOpens {
  /** Its id, or that of the view in the manifest. */
  readonly id: string;
  /** What it opens. */
  readonly kind: NoticeKind;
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

/** How a script ended. */
export interface ProcessEnded {
  /**
   * Done when they said yes and it ran, however it ended; declined when they said no, which is no
   * error.
   */
  readonly answer: Answer;
  /**
   * The code it ended with, or null when it was cut, by its time or by the person, or did not run.
   */
  readonly code: number | null;
  /**
   * What it wrote to its error output, cut at 64 KB, or null when it did not run. Its standard
   * output is not kept.
   */
  readonly error: string | null;
  /** Whether it was cut for running too long. */
  readonly timedOut: boolean;
  /** How long it ran, in milliseconds, or null when it did not. */
  readonly tookMs: number | null;
}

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

/** Whether a notice went out. */
export interface Shown {
  /** False when the person is in focus mode: say it in the plugin's own page. */
  readonly shown: boolean;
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

/** What the plugin kept under a name. */
export interface Stored {
  /** What was kept, or null when there is nothing. */
  readonly value: unknown;
}

/** How this computer syncs. */
export type SyncMode =
  /** Through nothing. */
  | "off"
  /** Through a folder the person chose. */
  | "folder"
  /** Through the cloud. */
  | "cloud";

/** How this computer syncs, and when it last did. */
export interface SyncState {
  /** When it last did, or null when it never has or does not sync. */
  readonly lastAt: string | null;
  /** How it syncs. */
  readonly mode: SyncMode;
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

/** The colors Tisty wears now, each as CSS writes it. */
export interface Theme {
  /** What can be pressed, and what is chosen. */
  readonly accent: string;
  /** Behind what is chosen. */
  readonly "accent-soft": string;
  /** Behind what is pressed. */
  readonly active: string;
  /** Behind everything. */
  readonly bg: string;
  /** Behind the sheet of a document. */
  readonly desk: string;
  /** Words that are barely there. */
  readonly faint: string;
  /** The thinnest line. */
  readonly hair: string;
  /** Behind what the pointer is over. */
  readonly hover: string;
  /** The words. */
  readonly ink: string;
  /** A line between two things. */
  readonly line: string;
  /** A panel that floats over the page. */
  readonly panel: string;
  /** The bar at the side. */
  readonly rail: string;
  /** The sheet of a document. */
  readonly sheet: string;
  /** Words that matter less. */
  readonly soft: string;
}

/**
 * What Tisty draws by itself in Agents: skill-readers, whether an agent may read another's skills;
 * skills-short, the skills some agents do not reach; skills-unused, the line that narrows its
 * section to the skills nobody used; and tisty-own, the section of Tisty's own skills and hooks.
 */
export type TistyRow = "skill-readers" | "skills-short" | "skills-unused" | "tisty-own";

/** The same document in another language. */
export interface Tongue {
  /** The id of that document. */
  readonly doc: string;
  /** The language. */
  readonly lang: string;
}

/** The + of a section, which runs one of the plugin's commands. */
export interface TreeAdd {
  /** The id of an action of the tree in the manifest. */
  readonly action: string;
  /** What the menu of the + offers, each value once. With one, the + takes it with no menu. */
  readonly choices?: readonly TreeChoice[];
}

/** One of the options the + of a section offers. */
export interface TreeChoice {
  /** What the person reads. */
  readonly name: string;
  /** What the command gets as choice. */
  readonly value: string;
}

/** The few words at the right of a document. */
export interface TreeNote {
  /** The id of a note of the tree in the manifest. */
  readonly id: string;
  /** What goes where the note says {name}: there when it says it, and only then. */
  readonly name?: string;
}

/**
 * A row of the sidebar, drawn by Tisty: a section, a folder, a name over some documents, a
 * document, or one Tisty draws by itself.
 */
export type TreeRow =
  | {
      /** What it holds. */
      readonly rows: readonly TreeRow[];
      /** The id of a section of the tree in the manifest, once in each place. */
      readonly section: string;
      /** The + beside it. */
      readonly add?: TreeAdd;
      readonly folder?: never;
      readonly name?: never;
      readonly doc?: never;
      readonly note?: never;
      readonly state?: never;
      readonly tisty?: never;
    }
  | {
      /** The id of a folder under the root, once in the whole tree. */
      readonly folder: string;
      /** What it holds. Whatever else is in it goes after, drawn as Tisty would. */
      readonly rows: readonly TreeRow[];
      readonly add?: never;
      readonly section?: never;
      readonly name?: never;
      readonly doc?: never;
      readonly note?: never;
      readonly state?: never;
      readonly tisty?: never;
    }
  | {
      /**
       * The name of an agent or a skill, on one line. Over the files of one skill it folds, as a
       * skill does.
       */
      readonly name: string;
      /** What goes under it. */
      readonly rows: readonly TreeRow[];
      readonly add?: never;
      readonly section?: never;
      readonly folder?: never;
      readonly doc?: never;
      readonly note?: never;
      readonly state?: never;
      readonly tisty?: never;
    }
  | {
      /**
       * The id of a document under the root, once in the whole tree. Its name, its menu and what
       * opens it are Tisty's.
       */
      readonly doc: string;
      /** The few words at its right. */
      readonly note?: TreeNote;
      /**
       * The id of a state of the tree in the manifest. Once the document changes, Tisty shows it as
       * not confirmed until the tree is said again.
       */
      readonly state?: string;
      readonly add?: never;
      readonly rows?: never;
      readonly section?: never;
      readonly folder?: never;
      readonly name?: never;
      readonly tisty?: never;
    }
  | {
      /** Which one, once in each place. */
      readonly tisty: TistyRow;
      readonly add?: never;
      readonly rows?: never;
      readonly section?: never;
      readonly folder?: never;
      readonly name?: never;
      readonly doc?: never;
      readonly note?: never;
      readonly state?: never;
    };

/** What a plugin says with words it did not keep. */
export interface UnfitData {
  /**
   * Why, on one line of up to 200 characters. Only a plugin sends it, in answer to capture.keep.
   */
  readonly reason: string;
}

/** A file it uses. */
export interface UsedFile {
  /** The id of the file. */
  readonly id: string;
  /** The words that show it, or null. */
  readonly shows: string | null;
}

/** What a request does. */
export type Verb = "GET" | "HEAD" | "POST" | "PUT" | "PATCH" | "DELETE";

/** A Linux the person has on Windows. */
export interface WslDistro {
  /** Its id, which stays when it is renamed. */
  readonly id: string;
  /** What it is called. */
  readonly name: string;
  /** Whether it is running now. Asking never starts it. */
  readonly running: boolean;
}

// Why a plugin would not share: `until` is when to try again, in milliseconds since 1970.
export interface NotShared {
  readonly refused: "tooBig" | "quota" | "slow" | "full" | "off";
  readonly until?: number;
}

// What Tisty asks of a plugin with share.provider, once the person picks it in the Share dialog, as the plugin's own
// methods. The text arrives as it reads: Tisty encrypts none of it. Each is answered within 60 seconds.
// `share` is the plugin's own name for the share, up to 200 characters; sent again, it comes back to take its place.
// `link` is https, without a port or a user, on a host approved under network: any other is refused.
export interface SharingMethods {
  "share.send": {
    args: { doc: string; title: string; text: string; ttlDays?: number; share?: string };
    value: { share: string; link: string } | NotShared;
  };
  "share.stop": { args: { share: string }; value: Record<string, never> | NotShared };
}
