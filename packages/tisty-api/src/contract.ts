// Written by scripts/plugin-kit.mjs from what crates/tisty-plugin/src/calls declares: do not edit.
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

/** An idea with a mark on it. */
export interface MarkedIdea {
  /** The heading of the idea. */
  readonly heading: string;
  /** The mark on it. */
  readonly mark: IdeaMark;
  /** What the idea says. */
  readonly text: string;
}

export type OwnWindow = "settings";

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

export interface RefusalData {
  readonly absent: LacksData;
  readonly barred: LacksData;
  readonly denied: LacksData;
  readonly invalid: InvalidData;
}

export interface TistyMethods {
  /**
   * Reads one document the plugin reaches. A locked or archived document is read only with
   * docs.locked. Permission `docs.read` (minimal) or `docs.private` (risky). Since 1.0.
   */
  "docs.read": { args: DocsReadArgs; value: DocRead };
  /**
   * Creates a task in a list the plugin reaches. Tisty writes it as this computer's agent and tells
   * the person. Permission `tasks.write` (medium). Since 1.0.
   */
  "tasks.create": { args: TasksCreateArgs; value: TaskWritten };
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
}
