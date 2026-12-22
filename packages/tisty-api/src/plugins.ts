import type { Body, DocRead, TaskCard, TistyMethods } from "./contract";
import type { SettingValue } from "./contributes";

// What a plugin's reads give back: only what its approved reach lets it see.
export interface FolderCard {
  readonly id: string;
  readonly name: string;
  readonly parent: string | null;
  readonly icon: string | null;
  readonly color: string | null;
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
export interface DocWriteMethods {
  "docs.update": { args: { id: string; print: string; text: string }; value: DocWritten };
  "docs.append": { args: { id: string; text: string }; value: DocWritten };
  "docs.addEntry": {
    args: { type: string; text: string; title?: string; note?: boolean };
    value: DocWritten;
  };
  "docs.create": { args: { text: string; folder?: string }; value: DocWritten };
  "docs.unflag": { args: { id: string; heading: string; text: string }; value: DocWritten };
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

export type WriteMethods = Pick<
  TistyMethods,
  "tasks.create" | "tasks.update" | "tasks.updateSteps" | "tasks.addNote"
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

// The plugin's own keys and values, kept by Tisty under store.own: a key is up to 128 characters,
// a value any JSON up to 64 KB, and the store up to 1 MB and 1000 keys; past that a set is refused as "full".
export interface StoreMethods {
  "store.get": { args: { key: string }; value: unknown };
  "store.set": { args: { key: string; value: unknown }; value: null };
  "store.delete": { args: { key: string }; value: boolean };
  "store.keys": { args: Record<string, never>; value: string[] };
}
