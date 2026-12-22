// Written by scripts/plugin-kit.mjs from what crates/tisty-plugin/src/calls declares: do not edit.
/**
 * What comes with something that is not here: what Tisty lacks, or when a plugin can share again.
 */
export interface AbsentData {
  /** What Tisty lacks, when it is Tisty that refuses. */
  readonly lacks?: Lacks;
  /** The instant to try again, as 2026-12-21T18:08:00Z, when it is the plugin that refuses. */
  readonly untilAt?: string;
}

/** Whether it can still be given. */
export type Ask =
  /** Tisty can still ask for it. */
  | "now"
  /** It was said no to, and changes only in Tisty's settings or in the system's own. */
  | "settings"
  /** Nothing the person is asked would give it. */
  | "never";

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
  readonly made: string | null;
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
  readonly wrote: string | null;
}

export interface DocsReadArgs {
  /** The id of the document, as docs.list gives it. */
  readonly id: string;
  /** What next said, to go on from where the last answer was cut. */
  readonly after?: string;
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

/** What a plugin tells when a limit keeps it from sharing. */
export interface FullData {
  /** Which limit it is. */
  readonly kind: FullKind;
  /** The instant to try again, as 2026-12-21T18:08:00Z. */
  readonly untilAt?: string;
}

/** Which limit was reached. */
export type FullKind =
  /** What the person may share in a while. */
  | "quota"
  /** What the service holds. */
  | "full";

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

/** What a refused call lacks. Tisty asks for it, never the plugin. */
export interface Lacks {
  /** Whether it can still be given. */
  readonly ask: Ask;
  /** Whose yes is missing. */
  readonly by: By;
  /**
   * The permission as the manifest names it or, by the system, folders: the files outside Tisty it
   * keeps to the person.
   */
  readonly permission: string;
}

/** What comes with a call refused for something it lacks. */
export interface LacksData {
  /** What it lacks. */
  readonly lacks: Lacks;
}

/** What a plugin tells when it cannot share for now. */
export interface LaterData {
  /** The instant to try again, as 2026-12-21T18:08:00Z. */
  readonly untilAt?: string;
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

export interface ShareCheckArgs {
  /** The share, as the plugin named it. */
  readonly share: string;
}

export interface ShareCreateArgs {
  /** The id of the document, as docs.list gives it. */
  readonly doc: string;
  /** The document as Markdown, not encrypted by Tisty. */
  readonly text: string;
  /** What the document is called. */
  readonly title: string;
  /** The share the plugin already holds of this document, which this one takes the place of. */
  readonly share?: string;
  /** How many days the person wants it to last. Left out, the plugin decides. */
  readonly ttlDays?: number;
}

export interface ShareDeleteArgs {
  /** The share, as the plugin named it. */
  readonly share: string;
}

/** What the plugin shared. */
export interface ShareMade {
  /**
   * An https address with no port and no user, on a host approved under network. Tisty refuses any
   * other.
   */
  readonly link: string;
  /** The plugin's own name for the share, which Tisty gives back in the other calls. */
  readonly share: string;
}

export interface ShareRenewArgs {
  /** The share, as the plugin named it. */
  readonly share: string;
}

/** Where a share is now. */
export interface ShareRenewed {
  /** An address held to the same as the one of share.create. */
  readonly link: string;
}

/** How a share stands. */
export interface ShareStanding {
  /** Whether its link still opens the document. */
  readonly live: boolean;
}

/** One task that changed. */
export interface TaskChange {
  /** What became of it. */
  readonly change: Became;
  /** The id of the task. */
  readonly id: string;
}

/** The task that was written. */
export interface TaskWritten {
  /** The id of the task. */
  readonly id: string;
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

export type UiOpenArgs =
  | {
      /** The id of the task. */
      readonly task: string;
      readonly doc?: never;
      readonly tag?: never;
      readonly file?: never;
      readonly folder?: never;
    }
  | {
      /** The id of the document, as docs.list or the links give it. */
      readonly doc: string;
      readonly task?: never;
      readonly tag?: never;
      readonly file?: never;
      readonly folder?: never;
    }
  | {
      /** The name of the tag, without its #. */
      readonly tag: string;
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
      readonly task?: never;
      readonly doc?: never;
      readonly tag?: never;
    };

export interface RefusalData {
  readonly absent: AbsentData;
  readonly barred: LacksData;
  readonly busy: LaterData;
  readonly denied: LacksData;
  readonly full: FullData;
  readonly invalid: InvalidData;
}

export interface TistyMethods {
  /**
   * Reads one document the plugin reaches. A locked or archived document is read only with
   * docs.locked. Permission `docs.read` (minimal). Since 1.0.
   */
  "docs.read": { args: DocsReadArgs; value: DocRead };
  /**
   * Creates a task in a list the plugin reaches. Tisty writes it as this computer's agent and tells
   * the person. Permission `tasks.write` (medium). Since 1.0.
   */
  "tasks.create": { args: TasksCreateArgs; value: TaskWritten };
  /**
   * Opens a task, a document, a tag or a file in Tisty. It answers the same whether or not there is
   * such a thing, so a plugin learns nothing it could not read. Permission `ui.open` (minimal).
   * Since 1.0.
   */
  "ui.open": { args: UiOpenArgs; value: null };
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
   * Asks the plugin whether a share is still there. It changes nothing. Permission `share.provider`
   * (risky). Since 1.0.
   */
  "share.check": { args: ShareCheckArgs; value: ShareStanding };
  /**
   * Asks the plugin to share a document the person sends through it. It comes once the person picks
   * the plugin in the Share dialog and reads what leaves. Sent again, it brings the share it takes
   * the place of. Permission `share.provider` (risky). Since 1.0.
   */
  "share.create": { args: ShareCreateArgs; value: ShareMade };
  /**
   * Asks the plugin to stop a share, so its link opens nothing. It is asked even of a plugin that
   * lost its hosts, as stopping sends nothing out. A share the service no longer holds is stopped
   * already: answer as done. Permission `share.provider` (risky). Since 1.0.
   */
  "share.delete": { args: ShareDeleteArgs; value: null };
  /**
   * Asks the plugin to make a share last longer. The document is not sent again. Permission
   * `share.provider` (risky). Since 1.0.
   */
  "share.renew": { args: ShareRenewArgs; value: ShareRenewed };
}
