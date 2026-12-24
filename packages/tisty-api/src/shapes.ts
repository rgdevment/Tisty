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

/** How what Tisty asked the person ended. */
export type Answer =
  /** The person said yes, and it was done. */
  | "done"
  /** The person said no, which is no error. */
  | "declined"
  /** The person said yes, and it could not be done. Tisty has already told them why. */
  | "failed";

/** How a question to the person ended. */
export interface Answered {
  /**
   * Done when they said yes and it was done, declined when they said no, and failed when they said
   * yes and it could not be done.
   */
  readonly answer: Answer;
}

/** Whether it can still be given. */
export type Ask =
  /** Tisty can still ask for it. A gesture, the person gives by pressing something. */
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

/** How a proposal of a block ended. */
export type BlockAnswer =
  /** The person said yes and it was written. */
  | "done"
  /** The person said no. */
  | "declined"
  /** The person said yes and it could not be written. Tisty told them why. */
  | "failed";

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

/** What a card points at. */
export type CardThing =
  /** One place of a document of Agents, by the path agents.get tells it in. */
  "agent-place";

/** How a round of sync ended. */
export type Carried =
  /** What another computer wrote arrived. */
  | "came"
  /** What this one wrote went out. */
  | "sent"
  /** Both. */
  | "both"
  /** There was nothing to carry. */
  | "same"
  /** A round was under way already, so this one did not set out. */
  | "busy"
  /** This computer syncs through nothing. */
  | "off"
  /**
   * Tisty does not sync right now: it is paused or offline, a choice or a limit waits, or the round
   * could not finish.
   */
  | "held";

/** Why what a call names does not admit it. */
export type Cause =
  /** Its text holds a password or a key Tisty knows. */
  | "secret"
  /** A link lies on the way to the file. */
  | "link"
  /** The file is not UTF-8 text. */
  | "not-text"
  /**
   * By what it is, or as it stands, it does not take it. Of a file outside Tisty that the plugin
   * may not read, nothing else is told.
   */
  | "change"
  /**
   * The person has saved no secret there, or saved it for another host. Tell them, and offer to
   * open the plugin's settings.
   */
  | "unset";

/** What comes with a call Tisty finds unfit. */
export interface CauseData {
  /** Which of them it is. */
  readonly cause: Cause;
}

/** What comes with a write on a document that says something else by now. */
export interface ChangedData {
  /** Names what the document says now. */
  readonly print: string;
}

/** How a command that opened a menu ended. */
export interface CommandDone {
  /**
   * Whether the keys go back to the button that opened the menu. Tisty reads it only in the window
   * of a block, for a button of its bar that opens one.
   */
  readonly back?: boolean | null;
}

/** Whether a name was let go. */
export interface Deleted {
  /** False when there was nothing under that name. */
  readonly deleted: boolean;
}

/** A block as a drawing, for where no page runs. */
export interface Drawing {
  /**
   * One SVG that says its size in a viewBox or in pixels, with nothing it needs from outside. The
   * root's own style is dropped.
   */
  readonly svg: string;
  /**
   * The room its block leaves above it in the document, in pixels, so the picture stands where the
   * block draws it. Paper and the web leave none.
   */
  readonly above?: number | null;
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

/** What a plugin may hear of. */
export type EventKind =
  /** Tasks, their steps, notes and records, and the lists. */
  | "tasks"
  /** Documents and folders. */
  | "docs"
  /** What links what. */
  | "links"
  /**
   * A round of the sync brought something, or the person let AI assistants in Tisty or shut them
   * out, as doorOpen tells in agents.check.
   */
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

/** What comes with an invalid call. */
export interface InvalidData {
  /** The argument that is missing, unknown, or not what the method takes. */
  readonly field: string;
}

/** What changes of one of the plugin's own entries. What is left out stays as it was. */
export interface ItemChange {
  /** Its id in the manifest. */
  readonly id: string;
  /**
   * view for its entry in the sidebar, bar for its option in a menu or its button in a block's
   * window.
   */
  readonly kind: ItemKind;
  /**
   * Whether the option is marked as on. Only for a bar. Words with no command show only while they
   * are.
   */
  readonly active?: boolean;
  /** The number beside it, up to 9,999. 0 or null shows none. */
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

/** Whether a call would go through. */
export interface Lacking {
  /** What the call would lack now, or null when nothing. */
  readonly lacks: Lacks | null;
}

/** What a refused call lacks. Tisty asks for it, never the plugin. */
export interface Lacks {
  /** Whether it can still be given. */
  readonly ask: Ask;
  /** Whose yes is missing. */
  readonly by: By;
  /**
   * The permission as the manifest names it or one of four others: hosts, a site the person did not
   * approve for the plugin; gesture, a click or a key of the person or a command they ran, right
   * before the call; folders, the files outside Tisty the system keeps to the person; and
   * notifications, the notices of Tisty, turned off by the system or by the person.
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

/** How one file of a question ended. */
export type LinkedAnswer =
  /** It was done, or a file the plugin wrote already says so. */
  | "done"
  /** The person said no, or left this one out. */
  | "declined"
  /** The person said yes, but the file or its document had moved while they looked. */
  | "changed"
  /** It could not be written, or not even be asked for. */
  | "failed"
  /**
   * It was not asked for: the document may not go there or holds a password or a key Tisty knows,
   * the plugin never wrote the file it would take away or settle, or something is wrong with the
   * file there, without saying what. Among others, also a file past the limit
   * eachFileTogetherBytes, 256 KB, which may still be asked for alone.
   */
  | "unfit"
  /**
   * It was not asked for: its document or copy is too large, or does not fit in the limit
   * togetherBytes, 4 MB, with those before it. The ones that fit are still asked for, and one left
   * out for that may be asked for alone.
   */
  | "too-big"
  /**
   * It was not asked for: the document or the copy is not there, or is out of the plugin's reach.
   */
  | "missing"
  /** It was not asked for: the system does not let Tisty through. */
  | "barred"
  /** It was not asked for: the plugin lacks the permission for what it would do there. */
  | "denied";

/** The names of files the plugin may use from now on. */
export interface LinkedApproved {
  /**
   * Failed when they said yes and Tisty could not keep it. Declined when the person said no to the
   * question, now or before, and also with nobody asked, when none is approved and none is left to
   * ask for: this computer may have no such place.
   */
  readonly answer: Answer;
  /** The approved ones, each as the manifest gives it. */
  readonly approved: readonly string[];
}

/** A copy Tisty kept of a file before it wrote over it. */
export interface LinkedBackup {
  /** How many bytes it holds. */
  readonly bytes: number;
  /** Its number, to put it back with linked.resolve. */
  readonly copy: number;
  /** Whether it is kept for good. */
  readonly pinned: boolean;
  /** When it was kept, or null when that is not known. */
  readonly savedAt: string | null;
}

/** How the files of a question ended. */
export interface LinkedChanged {
  /** How they ended, taken together. */
  readonly answer: LinkedOutcome;
  /** Each file, in the order the call gave them. */
  readonly items: readonly LinkedEnded[];
}

/** What to do with a file outside Tisty. */
export type LinkedDo =
  /** Writes the words of a document there. */
  | "write"
  /** Takes away a file the plugin wrote. */
  | "delete";

/** How one file ended. */
export interface LinkedEnded {
  /** How it ended. */
  readonly answer: LinkedAnswer;
  /** The file, as the call named it. */
  readonly path: string;
}

/** A file outside Tisty the person approved on this computer. */
export interface LinkedFile {
  /** How many bytes it holds. */
  readonly bytes: number;
  /** The file, from the base its name starts at. Never where it is on the disk. */
  readonly path: string;
}

/** Which side of a file that moved outside is kept. */
export type LinkedKeep =
  /** What the file says now goes into its document, which docs.write must reach. */
  | "file"
  /** One of the copies kept of it goes back over the file. */
  | "copy"
  /** The file is left as it is, and Tisty forgets the plugin wrote it. There is nothing to ask. */
  | "neither";

/** The files outside Tisty the plugin may read. */
export interface LinkedList {
  /** The files, by name. */
  readonly items: readonly LinkedFile[];
  /** Whether there are more than the ones it goes through. */
  readonly more: boolean;
  /**
   * The approved names the system keeps from Tisty, whole or in part: what they hold is missing
   * from items. It comes only when there is one.
   */
  readonly barred?: readonly string[];
}

/** One file to settle. */
export interface LinkedMove {
  /** Which side is kept. */
  readonly keep: LinkedKeep;
  /** The file, under a name the person approved. */
  readonly path: string;
  /**
   * The number of the copy, as linked.check tells it. Only to put one back, and then it is needed.
   */
  readonly copy?: number;
}

/** How the files of a question ended, taken together. */
export type LinkedOutcome =
  /** At least one of them was done. */
  | "done"
  /** None was done, and the person said no to at least one. */
  | "declined"
  /** None was done, and the person said no to none: each item tells why. */
  | "failed";

/** Where a file stands against what Tisty last wrote there for the plugin. */
export type LinkedState =
  /** The plugin never wrote it, whether or not there is one on the disk. */
  | {
      readonly kind: "unwritten";
      readonly gone?: never;
      readonly mine?: never;
      readonly why?: never;
    }
  /** It says what its document says. */
  | {
      readonly kind: "synced";
      readonly gone?: never;
      readonly mine?: never;
      readonly why?: never;
    }
  /** Its document changed, and the file has not been written since. */
  | {
      readonly kind: "pending";
      readonly gone?: never;
      readonly mine?: never;
      readonly why?: never;
    }
  /** The file and its document both changed. */
  | {
      readonly kind: "both";
      readonly gone?: never;
      readonly mine?: never;
      readonly why?: never;
    }
  /** The file changed outside Tisty. */
  | {
      /** Whether the file is gone. */
      readonly gone: boolean;
      readonly kind: "outside";
      /** Whether there is a file whose words can be taken into the document. */
      readonly mine: boolean;
      readonly why?: never;
    }
  /** It is a link now, or lies behind one, and Tisty follows none. */
  | {
      readonly kind: "linked";
      readonly gone?: never;
      readonly mine?: never;
      readonly why?: never;
    }
  /** Tisty cannot read it. */
  | {
      readonly kind: "unreadable";
      /** Why not. */
      readonly why: LinkedWhy;
      readonly gone?: never;
      readonly mine?: never;
    };

/** How a file the plugin wrote stands. */
export interface LinkedStatus {
  /** The copies kept of it. */
  readonly copies: readonly LinkedBackup[];
  /** The id of the document it was written from, or null when the plugin never wrote it. */
  readonly doc: string | null;
  /** The file, as linked.list names it. */
  readonly path: string;
  /** Where it stands. */
  readonly state: LinkedState;
}

/** What a file outside Tisty says. */
export interface LinkedText {
  /** Its text. It always comes whole. */
  readonly body: Body;
  /** The file, as linked.list names it. */
  readonly path: string;
}

/** Why a file the plugin wrote cannot be read. */
export type LinkedWhy =
  /** The system does not let Tisty through. */
  | "barred"
  /** It is larger than Tisty takes. */
  | "too-big"
  /** It could not be read. */
  | "unreadable";

/** One file to write or to take away. */
export interface LinkedWrite {
  /** What to do with it. */
  readonly do: LinkedDo;
  /** The file, under a name the person approved. */
  readonly path: string;
  /** The id of the document whose words go there. Only to write, and then it is needed. */
  readonly doc?: string;
}

/** One page of a list that can be read to its end. */
export interface ListOfKey {
  /** What this page holds. */
  readonly items: readonly string[];
  /**
   * What to send back as after for the page that follows, or null when this is the last. A call
   * that takes no after gives its whole list, and this is null. If one ever comes in pages, it will
   * be only for a plugin that asks for them.
   */
  readonly next: string | null;
}

/** One page of a list that can be read to its end. */
export interface ListOfLinkedStatus {
  /** What this page holds. */
  readonly items: readonly LinkedStatus[];
  /**
   * What to send back as after for the page that follows, or null when this is the last. A call
   * that takes no after gives its whole list, and this is null. If one ever comes in pages, it will
   * be only for a plugin that asks for them.
   */
  readonly next: string | null;
}

/** One page of a list that can be read to its end. */
export interface ListOfWslDistro {
  /** What this page holds. */
  readonly items: readonly WslDistro[];
  /**
   * What to send back as after for the page that follows, or null when this is the last. A call
   * that takes no after gives its whole list, and this is null. If one ever comes in pages, it will
   * be only for a plugin that asks for them.
   */
  readonly next: string | null;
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

/** What Tisty opens. */
export type OpenKind =
  /** A task. */
  | "task"
  /** A document. */
  | "doc"
  /** What carries a tag. */
  | "tag"
  /** A file, in the program that opens it on this computer. */
  | "file"
  /**
   * The plugin's own window where the person sets it up, and never another plugin's. It opens once
   * for a click or a key in the frame that asks, within a second, or once for a command they ran
   * while it runs; otherwise nothing opens.
   */
  | "settings";

/** Which page of the plugin this is. */
export type PageKind =
  /** The one that runs out of sight and hears the commands. */
  | "main"
  /** A view of the sidebar. */
  | "view"
  /** A block inside a document. */
  | "block"
  /** The window of its own of a block. */
  | "block-window"
  /** A block drawn as an image, out of sight. */
  | "block-picture"
  /** A document of a type the plugin shows whole. */
  | "sheet"
  /** A card over a document of the AGENTS folder, and over no other. */
  | "card";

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
   * What it wrote to its error output, up to 64 KB, or null when it did not run. Its standard
   * output is not kept.
   */
  readonly error: Body | null;
  /** Whether it was cut for running too long. */
  readonly timedOut: boolean;
  /** How long it ran, in milliseconds, or null when it did not. */
  readonly tookMs: number | null;
}

/** Why a call was refused. None of them counts against the plugin. */
export type Refusal =
  /** The message is not JSON. Tisty lets the page go. */
  | "unreadable"
  /** The message is JSON, but no call: it has no method, or no id that serves. */
  | "malformed"
  /** Tisty has no such method, or this page may not call it. */
  | "unknown"
  /** The arguments are not what the method takes. */
  | "invalid"
  /** Tisty could not do it. */
  | "failed"
  /** A permission is missing, or a click of the person is: data.lacks tells which. */
  | "denied"
  /** Too many calls of the plugin are running, or it asks again too soon. */
  | "busy"
  /** The call took longer than its limit. */
  | "timeout"
  /**
   * The call was let go before its answer came: its page, its plugin or a permission it ran on is
   * gone.
   */
  | "stopped"
  /** The person turned assistants off in Settings, Agents, so no plugin writes tasks either. */
  | "agents-off"
  /** What the plugin may keep, or do in a day, is at its limit. */
  | "full"
  /** The person has not approved that file outside Tisty. */
  | "unapproved"
  /**
   * What it names is not there, or is out of the reach of the plugin, which Tisty never tells
   * apart.
   */
  | "missing"
  /** It is larger than Tisty takes, or the whole message is. */
  | "too-big"
  /** What it names is in reach and does not admit it: data.cause tells why. */
  | "unfit"
  /** It changed meanwhile, so nothing was written over it. */
  | "changed"
  /** It is locked, put away or closed. */
  | "locked"
  /** Another computer may hold something newer, or the text has not come down from it yet. */
  | "behind"
  /** The system does not let Tisty through. */
  | "barred"
  /** This system has no such thing. */
  | "absent"
  /** What it names is not running, and Tisty does not start it only to read it. */
  | "not-running";

/** What came of a round of sync. */
export interface RoundRun {
  /** How it ended, never what moved. */
  readonly carried: Carried;
}

/** What comes with every refusal. */
export interface SaidData {
  /**
   * Tisty's own words for it, in the person's language, to be shown as they are. Decide on the
   * message, never on these: they change with the language and from one version to another.
   */
  readonly said: string;
}

/** The kinds of file a plugin may save: none that a system runs. */
export type SaveKind = "png" | "jpg" | "svg" | "csv" | "txt" | "md";

/** A header that servers read a key from. In any other, one could tell it back. */
export type SecretHeader =
  | "authorization"
  | "api-key"
  | "dd-api-key"
  | "ocp-apim-subscription-key"
  | "private-token"
  | "x-access-token"
  | "x-api-key"
  | "x-auth-token"
  | "x-figma-token"
  | "x-goog-api-key"
  | "x-rapidapi-key"
  | "x-redmine-api-key"
  | "x-shopify-access-token"
  | "x-subscription-token"
  | "x-vault-token"
  | "xi-api-key";

/**
 * How Tisty sends a secret the person saved, in a header of its own. The plugin names it and never
 * sees it.
 */
export type SecretSent =
  /** In authorization, after the word Bearer. */
  | {
      readonly as: "bearer";
      /** The id of a secret in the manifest's settings. */
      readonly setting: string;
      readonly user?: never;
      readonly name?: never;
    }
  /** In authorization, as the password of a user, after the word Basic. */
  | {
      readonly as: "basic";
      /** The id of a secret in the manifest's settings. */
      readonly setting: string;
      /** Whose password it is, with no colon in it. */
      readonly user: string;
      readonly name?: never;
    }
  /** As the whole of a header. */
  | {
      readonly as: "header";
      readonly name: SecretHeader;
      /** The id of a secret in the manifest's settings. */
      readonly setting: string;
      readonly user?: never;
    };

/** What the plugin shared. */
export interface ShareMade {
  /**
   * An https address with no port and no user, on a host approved for network.fetch. Tisty refuses
   * any other.
   */
  readonly link: string;
  /** The plugin's own name for the share, which Tisty gives back in the other calls. */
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

/** Whether a notice went out. */
export interface Shown {
  /** False when the person is in focus mode: say it in the plugin's own page. */
  readonly shown: boolean;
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

/** One task that changed. */
export interface TaskChange {
  /** What became of it. */
  readonly change: Became;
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
 * A row of the sidebar, drawn by Tisty: a section, a folder, a group of documents under a name, a
 * document, or one Tisty draws by itself.
 */
export type TreeRow =
  | {
      /** The id of a section of the tree in the manifest, once in each place. */
      readonly id: string;
      readonly kind: "section";
      /** What it holds. */
      readonly rows: readonly TreeRow[];
      /** The + beside it. */
      readonly add?: TreeAdd;
      readonly name?: never;
      readonly note?: never;
      readonly state?: never;
      readonly row?: never;
    }
  | {
      /** The id of a folder under the root, once in the whole tree. */
      readonly id: string;
      readonly kind: "folder";
      /** What it holds. Whatever else is in it goes after, drawn as Tisty would. */
      readonly rows: readonly TreeRow[];
      readonly add?: never;
      readonly name?: never;
      readonly note?: never;
      readonly state?: never;
      readonly row?: never;
    }
  | {
      readonly kind: "group";
      /**
       * The name of an agent or a skill, on one line. Over the files of one skill it folds, as a
       * skill does.
       */
      readonly name: string;
      /** What goes under it. */
      readonly rows: readonly TreeRow[];
      readonly add?: never;
      readonly id?: never;
      readonly note?: never;
      readonly state?: never;
      readonly row?: never;
    }
  | {
      /**
       * The id of a document under the root, once in the whole tree. Its name, its menu and what
       * opens it are Tisty's.
       */
      readonly id: string;
      readonly kind: "doc";
      /** The few words at its right. */
      readonly note?: TreeNote;
      /**
       * The id of a state of the tree in the manifest. Once the document changes, Tisty shows it as
       * not confirmed until the tree is said again.
       */
      readonly state?: string;
      readonly add?: never;
      readonly rows?: never;
      readonly name?: never;
      readonly row?: never;
    }
  | {
      readonly kind: "tisty";
      /** Which one, once in each place. */
      readonly row: TistyRow;
      readonly add?: never;
      readonly id?: never;
      readonly rows?: never;
      readonly name?: never;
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
