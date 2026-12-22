import type { Body, DocRead, TistyMethods } from "./contract";
import type { SettingValue } from "./contributes";
import type { Lacks } from "./permissions";

// Why a call was refused. Tisty's own refusals (unknown, denied, invalid, busy, full, closed, unapproved, missing,
// too-big) never count against the plugin's health; closed: the person turned assistants off in Settings › Agents, so
// no plugin writes tasks either; full: its own store is at its limit; unapproved, missing and too-big: a file outside
// Tisty not approved, not there, or over what is read; unfit and changed: it may not take that change, or it moved
// meanwhile; locked: the document or its folder is locked or archived; behind: another computer of the person's may
// hold a newer diary, so none is made here yet; barred: the system does not let Tisty reach it; absent: this system has
// no such thing; timeout and stopped: the call ended unanswered.
export type Refusal =
  | "unknown"
  | "denied"
  | "invalid"
  | "timeout"
  | "busy"
  | "full"
  | "closed"
  | "failed"
  | "stopped"
  | "unapproved"
  | "missing"
  | "too-big"
  | "unfit"
  | "changed"
  | "locked"
  | "behind"
  | "barred"
  | "absent";

// What a refused call gets back. `lacks` comes with every "barred" and "absent", and with "denied" when the whole
// permission is missing; a "denied" without it is about what was asked for, and says no more on purpose.
export interface Refused {
  readonly ok: false;
  readonly error: Refusal;
  readonly lacks?: Lacks;
}

// What a plugin's reads give back: only what its approved reach lets it see.
export interface TaskCard {
  readonly id: string;
  readonly title: string;
  readonly done: boolean;
  readonly list: string | null;
  readonly day: string | null;
  readonly deadline: string | null;
  readonly priority: "do" | "decide" | "delegate" | "minor" | null;
  readonly tags: readonly string[];
  readonly partOf: string | null;
  readonly closedAt: string | null;
  readonly owner: "person" | "agent";
}

export interface ListCard {
  readonly id: string;
  readonly name: string;
  readonly color: string | null;
  readonly archived: boolean;
}

export interface FolderCard {
  readonly id: string;
  readonly name: string;
  readonly parent: string | null;
  readonly icon: string | null;
  readonly color: string | null;
}

export interface StepCard {
  readonly id: string;
  readonly text: string;
  readonly done: boolean;
}

export interface TaskRead extends TaskCard {
  readonly description: string | null;
  readonly steps: readonly StepCard[];
  readonly page: Body | null;
}

// A document without its words.
export type DocCard = Omit<DocRead, "body" | "next" | "print" | "ideasFlagged">;

export interface DocWritten {
  readonly id: string;
  readonly print: string;
}

// Writes on documents, under docs.write and within its folder, each kept in the document's history and told to the person.
// "docs.update" puts `text` in place of the whole document, only if `print` still names what it says ("changed" if not).
// "docs.append" adds it at the end of one. "docs.create" makes one, in a folder or loose. "docs.unflag" lifts the mark an
// assistant left on an idea.
// "docs.addEntry" adds an entry to a type within reach, the way that type is written: under today for one written by days,
// or one more for one written by entries, on a sheet named by `title`, always asked for, if it is not made yet. `note` sticks
// a note under today. The type says whose word an entry is: the person's own, signed as theirs, or the plugin's, as whatever
// else it writes. The plugin never chooses.
// A text is up to 500 KB, and an idea or a note up to 140 characters ("invalid" past them). Refused as "unfit": a document
// that also lives outside Tisty, as an assistant's or one linked to a file, which changes only by a proposal the person
// accepts; one an assistant compacted, until the person keeps that or undoes it; one of a type that only takes entries, such
// as a month of the diary; and a text that turns a document into a diary, a sheet of ideas, an assistant's or another
// plugin's type, or back.
// "docs.moveEntry" takes one entry, named by its heading as docs.read gives it, off a document written by entries and
// into a task (`to` is its list, if any), at the end of a document (`to` is its id) or under today in a type written by
// days (`to` is the type). It lands first and leaves after, so it is never lost, and nothing moves if any of it would be
// refused. It keeps its day and colour. A task also asks for tasks.write. The answer names where it landed.
export interface DocWriteMethods {
  "docs.update": { args: { id: string; print: string; text: string }; value: DocWritten };
  "docs.append": { args: { id: string; text: string }; value: DocWritten };
  "docs.addEntry": {
    args: { type: string; text: string; title?: string; note?: boolean };
    value: DocWritten;
  };
  "docs.create": { args: { text: string; folder?: string }; value: DocWritten };
  "docs.unflag": { args: { id: string; heading: string; text: string }; value: DocWritten };
  "docs.moveEntry": {
    args: {
      id: string;
      entry: string;
      print: string;
      kind: "task" | "doc" | "entry";
      to?: string;
    };
    value: { id: string };
  };
}

// Up to 500 at a time, oldest first. While `next` is not null there are more: send it back as `after` for those that follow.
export interface Listed<Card> {
  readonly items: readonly Card[];
  readonly next: string | null;
}

// Tisty's own search, over what the plugin may read and nothing else, under the permission that reads it: tasks.read
// or docs.read. A task is found by what tasks.get gives (title, description, tags, steps and page), open or done; a document by
// its title and words, a locked or archived one only with docs.locked. The query is up to 200 characters, and every word
// of it must be there, a "quoted phrase" whole; `limit` goes from 1 to 50, 20 when left out. One search of each kind
// at a time and 20 every 10 seconds: past that it is refused "busy".
export interface Searching {
  readonly query: string;
  readonly limit?: number;
}

// The line that holds the words, or null when the title does.
export type Hit<Card> = Card & { readonly line: string | null };

export interface Found<Card> {
  readonly found: readonly Hit<Card>[];
  // Whether more of what the plugin may read matches; never how many.
  readonly more: boolean;
}

export interface TasksAsked {
  readonly list?: string;
  readonly after?: string;
  readonly status?: "open" | "closed";
  readonly from?: string;
  readonly to?: string;
}

export interface BlockFound {
  readonly doc: DocCard;
  readonly language: string;
  readonly section: string | null;
  readonly nth: number;
  readonly source: string;
  readonly cut: boolean;
}

export interface BlocksFound {
  readonly found: readonly BlockFound[];
  readonly more: boolean;
}

// Who wrote it: the person, an assistant or another plugin, with the client's name or the plugin's id where it is known.
// Never the computer it came from.
export interface Written {
  readonly at: string;
  readonly by: "person" | "agent" | "plugin";
  readonly client: string | null;
  readonly step: string | null;
}

// A "pr" with no url is a branch with no pull request yet.
export interface TaskRecord extends Written {
  readonly id: string;
  readonly kind: "pr" | "issue" | "pending";
  readonly stage: "open" | "failed" | "fixed" | "merged" | "solved" | "discarded";
  readonly title: string;
  readonly url: string | null;
  readonly repo: string | null;
  readonly branch: string | null;
  readonly commit: string | null;
  readonly why: string | null;
}

export interface TaskNote extends Written {
  readonly id: string;
  readonly body: Body;
  readonly replacedBy: string | null;
}

// What was written on a task, under tasks.journal and tasks.read both, each within its lists. A secret Tisty knows by its
// shape comes cut out, and a task the person put out of sight is refused. Notes come 50 at a time, newest first, each cut
// past 10,000 characters; records come all at once.
export interface JournalMethods {
  "tasks.listRecords": { args: { task: string }; value: Listed<TaskRecord> };
  "tasks.listNotes": { args: { task: string; after?: string }; value: Listed<TaskNote> };
}

export interface ReadMethods {
  "tasks.list": { args: TasksAsked; value: Listed<TaskCard> };
  "tasks.listLists": { args: Record<string, never>; value: Listed<ListCard> };
  "tasks.get": { args: { id: string }; value: TaskRead };
  "docs.list": { args: { folder?: string; after?: string }; value: Listed<DocCard> };
  "docs.read": TistyMethods["docs.read"];
  "docs.listFolders": { args: Record<string, never>; value: Listed<FolderCard> };
  "tasks.search": { args: Searching; value: Found<TaskCard> };
  "docs.search": { args: Searching; value: Found<DocCard> };
  "docs.blocks": { args: { language?: string }; value: BlocksFound };
  "sync.status": { args: Record<string, never>; value: SyncStatus };
}

// How this computer syncs and when it last did; never where, with whom or under which account.
export interface SyncStatus {
  readonly mode: "off" | "folder" | "cloud";
  readonly last: string | null;
}

// A request Tisty sends for the plugin, under network and only to the hosts approved: https on its own port, public
// addresses alone, and a redirect followed only to another approved host. A frame's own fetch reaches nothing.
// The url is up to 4 KB, the body 500 KB of text and only past GET and HEAD, and 32 headers; cookies, the host, the
// origin, the user agent and how the body travels are Tisty's, so a call that names them is refused as "invalid".
export interface Fetching {
  readonly url: string;
  readonly method?: "GET" | "HEAD" | "POST" | "PUT" | "PATCH" | "DELETE";
  readonly headers?: Readonly<Record<string, string>>;
  readonly body?: string;
}

// Any status the server gave, errors too; "failed" is no answer, body included, within 8 seconds, and "busy" a third
// request while two of the plugin's are under way. The body is text, cut past 200,000
// characters, and of the headers only content-type, etag, last-modified, link, location and retry-after are told.
export interface Fetched {
  readonly status: number;
  readonly headers: Readonly<Record<string, string>>;
  readonly body: Body;
}

// The person's choices for this plugin, each with its default where none was made; read only, never written by it.
// When the person changes one, the frame is told with a "settings" message and reads them again.
export interface SettingsMethods {
  "settings.get": {
    args: Record<string, never>;
    value: Readonly<Record<string, SettingValue>>;
  };
}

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

export interface NetworkMethods {
  "network.fetch": { args: Fetching; value: Fetched };
}

// Writes on tasks, under tasks.write and within its lists, held to the same door as an assistant over MCP.
// On a task of the person's it may only leave a note; never tick, close or delete. Each returns the task's id;
// "closed" means the person turned assistants off in Settings › Agents, so no plugin writes either.
// A title or step is up to 500 characters, 50 steps a call, a note 10,000; a day is
// YYYY-MM-DD, with THH:MM for an hour, or null to clear it.
export interface WriteMethods {
  "tasks.create": TistyMethods["tasks.create"];
  "tasks.update": {
    args: {
      id: string;
      title?: string;
      day?: string | null;
      deadline?: string | null;
      list?: string;
    };
    value: { id: string };
  };
  "tasks.steps": {
    args: { id: string; add?: string[]; tick?: string[]; untick?: string[] };
    value: { id: string };
  };
  "tasks.note": { args: { id: string; body: string }; value: { id: string } };
}

export interface BlockSource {
  readonly language: string;
  readonly source: string;
}

// What a block's page may ask for its own fence; `block.open` is there only when the block declares a window.
export interface BlockMethods {
  "block.read": { args: null; value: BlockSource };
  "block.size": { args: { height: number }; value: null };
  "block.open": { args: null; value: null };
}

// What a sheet may ask. "sheet.resize", laid out by days: how tall it is. "sheet.hold", drawing the document itself: the
// whole text as it would write it, said at each change and before its docs.update, or null if there is nothing left. If the
// page goes before that write lands, Tisty makes it, under the same rules; refused, the words wait for the person.
export interface SheetMethods {
  "sheet.resize": { args: { height: number }; value: null };
  "sheet.hold": { args: { text: string | null }; value: null };
}

// What the window of a block may ask: to write the fence on its own needs blocks.write; a proposal only says
// it was heard, and the person's decision comes later as a `block.decided` call. One change at a time, "busy" past it.
export interface BlockWindowMethods {
  "block.read": { args: null; value: BlockSource };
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

// The plugin's own keys and values, kept by Tisty under store.own: a key is up to 128 characters,
// a value any JSON up to 64 KB, and the store up to 1 MB and 1000 keys; past that a set is refused as "full".
export interface StoreMethods {
  "store.get": { args: { key: string }; value: unknown };
  "store.set": { args: { key: string; value: unknown }; value: null };
  "store.delete": { args: { key: string }; value: boolean };
  "store.keys": { args: Record<string, never>; value: string[] };
}
