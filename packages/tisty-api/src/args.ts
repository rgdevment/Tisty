// Written by scripts/plugin-kit.mjs from what crates/tisty-plugin/src/calls declares: do not edit.
import type {
  AgentKeep,
  AgentWhom,
  HookEntryDo,
  HookEvent,
  HookKind,
  HookSource,
  HookTools,
} from "./agentCards";
import type { EntryGoes, TaskStatus } from "./cards";
import type {
  BlockAnswer,
  CardThing,
  EventKind,
  Hues,
  ItemChange,
  LinkedMove,
  LinkedWrite,
  NoticeOpens,
  OpenKind,
  PageKind,
  SaveKind,
  SecretSent,
  TaskChange,
  Theme,
  TreeRow,
  Verb,
} from "./shapes";

export type AgentsAddLeadArgs = Record<string, never>;

export type AgentsCheckArgs = Record<string, never>;

export interface AgentsCopyRuleArgs {
  /** The id of the shared rule, as agents.list gives it. */
  readonly id: string;
  /** The id of the assistant, one of those copyTo tells in agents.get. */
  readonly to: string;
}

export interface AgentsCreateHookArgs {
  /** Whether it is made anew or brought. */
  readonly kind: HookSource;
  /** The ids of the assistants it is for. */
  readonly agents?: readonly string[];
  /** When it runs. */
  readonly event?: HookEvent;
  /** Whether it is for all the person's computers. */
  readonly everyone?: boolean;
  /**
   * What names the one to bring, as agents.listHooks gives it. Only with found, and then it is
   * needed.
   */
  readonly key?: string;
  /** Its name, as a file. Only with new, as every other but kind and key. */
  readonly name?: string;
  /** How many seconds it may take. */
  readonly timeoutSeconds?: number;
  /** Which tools it runs around. */
  readonly tools?: HookTools;
}

export interface AgentsCreateRuleArgs {
  /** The id of an assistant, or global for all of them. */
  readonly to: string;
}

export interface AgentsCreateSkillArgs {
  /** What it does, on one line. */
  readonly about?: string;
  /** Whether it is for all the person's computers. Left out, it is. */
  readonly everyone?: boolean;
  /** Its name: lowercase letters, digits and dashes. */
  readonly name?: string;
  /** Whom it is for. */
  readonly to?: AgentWhom;
}

export interface AgentsGetArgs {
  /** The id of the document, as agents.list or agents.listHooks gives it. */
  readonly id: string;
}

export interface AgentsGetCopyArgs {
  /** The id of the document, as agents.list or agents.listHooks gives it. */
  readonly id: string;
  /** The file, as path in AgentPlace names it. */
  readonly path: string;
  /** The number of a copy kept of it, as agents.get tells it. Left out, the file as it is now. */
  readonly copy?: number;
}

export interface AgentsGetDiffArgs {
  /** The id of the document, as agents.list or agents.listHooks gives it. */
  readonly id: string;
  /** The file, as path in AgentPlace names it. */
  readonly path: string;
}

export interface AgentsGetHookArgs {
  /** The id of its document. */
  readonly id: string;
  /**
   * The id of the WSL distribution to do it in, as platform.listWsl gives it. It takes
   * platform.wsl. Left out, this computer.
   */
  readonly distro?: string;
}

export type AgentsGetMetersArgs = Record<string, never>;

export type AgentsGetReadersArgs = Record<string, never>;

export type AgentsGetWaitingArgs = Record<string, never>;

export interface AgentsKeepArgs {
  /** The id of the document, as agents.list or agents.listHooks gives it. */
  readonly id: string;
  /** Which side stays. */
  readonly keep: AgentKeep;
  /** The file, as path in AgentPlace names it. */
  readonly path: string;
  /**
   * The number of the copy, as agents.get tells it. Only to put one back, and then it is needed.
   */
  readonly copy?: number;
}

export interface AgentsListArgs {
  /** The ids of the documents to tell. Left out, all of them. */
  readonly only?: readonly string[];
}

export interface AgentsListHooksArgs {
  /** Which hooks to list. */
  readonly kind: HookKind;
}

export interface AgentsListSessionsArgs {
  /** The id of the task. */
  readonly task: string;
}

export interface AgentsMoveSkillArgs {
  /** The id of one document of the skill. One skill for each call. */
  readonly id: string;
  /** Whom it is for from now on. */
  readonly to: AgentWhom;
}

export type AgentsOpenImportArgs = Record<string, never>;

export interface AgentsPlanSkillArgs {
  /** The name of the skill. */
  readonly name: string;
  /** Whom it would be for. */
  readonly to: AgentWhom;
  /** Whom it is for now. Left out, it is a new one. */
  readonly from?: AgentWhom;
}

export interface AgentsRunHookArgs {
  /** The id of its document. */
  readonly id: string;
  /**
   * The id of the WSL distribution to do it in, as platform.listWsl gives it. It takes
   * platform.wsl. Left out, this computer.
   */
  readonly distro?: string;
}

export interface AgentsSetHereArgs {
  /** Whether it applies on this computer. */
  readonly here: boolean;
  /** The id of the document, as agents.list or agents.listHooks gives it. */
  readonly id: string;
}

export interface AgentsSetHookArgs {
  /** The id of its document. */
  readonly id: string;
  /** Whether it is registered. */
  readonly on: boolean;
  /**
   * The id of the WSL distribution to do it in, as platform.listWsl gives it. It takes
   * platform.wsl. Left out, this computer.
   */
  readonly distro?: string;
}

export interface AgentsSetHookEntryArgs {
  /** The id of the assistant, as agents.getHook tells it. */
  readonly agent: string;
  /** What to do with the entry. */
  readonly do: HookEntryDo;
  /** The id of the document of the hook. */
  readonly id: string;
  /** The file, as agents.getHook tells it. */
  readonly path: string;
}

export interface BlockChangedArgs {
  /** What the block would say, not saved yet. */
  readonly source: string;
}

export interface BlockDecidedArgs {
  /** How it ended. */
  readonly answer: BlockAnswer;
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

export interface BlockSetDrawingArgs {
  /** How the block looks now, as an SVG with its size, or null for nothing to look at. */
  readonly svg: string | null;
}

export interface BlockUpdateArgs {
  /** What the fence says from now on. */
  readonly source: string;
}

export interface CaptureKeepArgs {
  /** The id of the mode, as captures names it in the manifest. */
  readonly capture: string;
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
  /**
   * Whether Tisty drew rows of its own right above the card, in a box left open below. The card
   * closes that box: its first box goes with no gap above, nor round corners at its top. Left out,
   * there are none.
   */
  readonly rowsAbove?: boolean;
}

export interface CardCopyPathArgs {
  /** What the path is of. */
  readonly kind: CardThing;
  /** The place of the document whose path is copied, as agents.get tells it in path. */
  readonly path: string;
}

export interface CardOpenMenuArgs {
  /** What the menu is of. */
  readonly kind: CardThing;
  /** The place of the document the menu is of, as agents.get tells it in path. */
  readonly path: string;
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
  /**
   * The id of the document it was run on, or of the one the person was reading when they chose it
   * in the palette. It comes only when the plugin may read it.
   */
  readonly doc?: string;
  /** The id of the folder it was run on. It comes only when the plugin may read it. */
  readonly folder?: string;
  /**
   * How many pixels in from the left edge of the page its button lies. It comes only to the window
   * of a block, for a button that opens a menu.
   */
  readonly left?: number;
  /** The id of the list it was run on. It comes only when the plugin may read it. */
  readonly list?: string;
  /** The id of the task it was run on. It comes only when the plugin may read it. */
  readonly task?: string;
  /** The id of the plugin's own view, when it was run on that entry of the sidebar. */
  readonly view?: string;
}

export interface DocsAddEntryArgs {
  /** The type that takes the entry, such as diary or ideas. */
  readonly kind: string;
  /** What the entry says. */
  readonly text: string;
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
  /** The id of the document the entry is on, as docs.list gives it. */
  readonly doc: string;
  /** The heading of the entry, as the document writes it. */
  readonly heading: string;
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
   * in. For the diary, the day it goes to, as 2026-12-21, or nothing for today.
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
  /** The id of the document, as docs.list gives it. */
  readonly doc: string;
  /** The heading of the idea, as ideasFlagged gives it. */
  readonly heading: string;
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
  /**
   * What changed, of what the plugin may read. With kind tasks they are tasks; with any other kind
   * it comes empty, and a later version may name there what changed of that kind.
   */
  readonly items: readonly TaskChange[];
  /** What kind of thing changed. */
  readonly kind: EventKind;
  /** Whether more changed than is named: read again what you show. */
  readonly more: boolean;
}

/**
 * What Tisty says once to a page as it loads, by postMessage, with the only port it ever gives.
 * Every call goes through that port, as a text in JSON-RPC 2.0.
 */
export interface Hello {
  /** The version of the API Tisty serves, as major.minor. */
  readonly api: string;
  /** It is always hello. */
  readonly kind: "hello";
  /** How Tisty looks now. look.changed tells the next one. */
  readonly look: LookChangedArgs;
  /** Which page of the plugin this is. */
  readonly page: PageKind;
  /** The permissions the person gave the plugin. */
  readonly permissions: readonly string[];
  /** The document a card is over. Only in a card. */
  readonly card?: CardChangedArgs;
  /**
   * The task or the document the person had open, named as links.getCard takes it. Only in a view,
   * and only when the plugin may read it.
   */
  readonly near?: string;
  /** The document a sheet shows. Only in a sheet. */
  readonly sheet?: SheetChangedArgs;
}

export interface LinkedAskArgs {
  /** The names to ask for, each as the manifest gives it. Left out, all of them. */
  readonly patterns?: readonly string[];
}

export interface LinkedCheckArgs {
  /** The one file to look at. Left out, every file the plugin wrote. */
  readonly path?: string;
}

export interface LinkedGetArgs {
  /** The file, as linked.list names it. */
  readonly path: string;
}

export type LinkedListArgs = Record<string, never>;

export interface LinkedProposeArgs {
  /** The files, each named once. */
  readonly changes: readonly LinkedWrite[];
}

export interface LinkedResolveArgs {
  /** The files, each named once. */
  readonly changes: readonly LinkedMove[];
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
  /** Behind a block at the side. It may let what is under it show. No theme sets it. */
  readonly block: string;
  /**
   * Whether it is dark. The frame wears that color scheme: a page that wears it too shows what is
   * behind it, and one that names none is given a white ground in the dark.
   */
  readonly dark: boolean;
  /** The colors a folder or a list can wear. */
  readonly hues: Hues;
  /** The language Tisty speaks: en, es or fr. */
  readonly language: string;
  /** The shadow of what floats, as CSS writes it. */
  readonly lift: string;
  /** The words written over the accent. No theme sets it. */
  readonly onAccent: string;
  /** The shadow of what rests on the page, as CSS writes it. */
  readonly shade: string;
  /** The colors Tisty wears now. */
  readonly theme: Theme;
  /** The color of what is late. */
  readonly urgent: string;
  /**
   * How large the words around the page are, in pixels: those of its document for a block, those of
   * the window for any other page.
   */
  readonly size?: number;
}

export interface NetworkFetchArgs {
  /** An https address, on its own port and with no user in it, of a host the person approved. */
  readonly url: string;
  /** What to send, up to 500 KB of text. GET and HEAD take none. */
  readonly body?: string;
  /**
   * Up to 32 headers. Cookies, the host, the origin, the user agent and how the body travels are
   * Tisty's to say, never the plugin's. Beside a secret, neither are Range and If-Range.
   */
  readonly headers?: Readonly<Record<string, string>>;
  /** What the request does. Left out, it is GET. */
  readonly method?: Verb;
  /**
   * A secret of the plugin's settings to send with it. Only to the host that setting names, and a
   * redirect to another is not followed. Where the answer repeats one of 20 characters or more,
   * Tisty puts [secret] in its place.
   */
  readonly secret?: SecretSent;
}

export interface NoticesShowArgs {
  /**
   * What it says, up to 120 characters and shown on one line. The heading is the plugin's name,
   * which Tisty writes.
   */
  readonly text: string;
  /** Where it takes the person when it is pressed. Left out, it brings Tisty to the front. */
  readonly open?: NoticeOpens;
}

export interface PermissionsAskArgs {
  /** The method the plugin wants to call. */
  readonly method: string;
  /**
   * For a linked method: a file as linked.list names it, or a name as it says it is barred. Left
   * out, it is enough that any approved place is within reach.
   */
  readonly path?: string;
}

export type PermissionsChangedArgs = Record<string, never>;

export interface PermissionsCheckArgs {
  /** The method to look at. */
  readonly method: string;
  /**
   * For a linked method: a file as linked.list names it, or a name as it says it is barred. Left
   * out, it is enough that any approved place is within reach.
   */
  readonly path?: string;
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

export interface ShareRenewArgs {
  /** The share, as the plugin named it. */
  readonly share: string;
}

export interface SheetChangedArgs {
  /**
   * The id of the document, or null for a day the person closed: Tisty shows it under the page,
   * which only takes today's words.
   */
  readonly doc: string | null;
  /** The title of the document it is a page of, or null when it is of none the plugin reads. */
  readonly pageOfTitle: string | null;
  /** Its title, or null when it has none or doc is null. */
  readonly title: string | null;
  /** Today, as the person's computer has it, such as 2026-10-04. */
  readonly today: string;
  /**
   * Whether the plugin may write in it now. For a sheet laid out by days, whether today takes an
   * entry, whatever page is on the screen.
   */
  readonly writable: boolean;
}

export interface SheetHoldArgs {
  /** The whole text as the plugin would write it, or null once nothing is left. */
  readonly text: string | null;
}

export interface SheetResizeArgs {
  /** How tall the sheet is, in pixels. */
  readonly height: number;
}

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

export type SyncRunArgs = Record<string, never>;

export interface TasksAddNoteArgs {
  /** The id of the task. */
  readonly task: string;
  /** What the note says. */
  readonly text: string;
}

export interface TasksCreateArgs {
  /** What the task says, in one line of up to 500 characters. */
  readonly title: string;
  /** The day it is for, as 2026-12-21, or 2026-12-21T09:30 with an hour in this computer's zone. */
  readonly day?: string;
  /** The day it is due by, written as day is. */
  readonly deadline?: string;
  /** The id of the list it goes in. Left out, the task goes in no list. */
  readonly list?: string;
  /**
   * The https:// page the task comes from, up to 2000 characters, with its host in ASCII as `new
   * URL()` writes it. A page makes one task: with one already, nothing is written and created is
   * false. Tisty takes away only what tracks, and takes GitHub's ways to write a page as one. The
   * rest is kept whole in the task, where the person reads it, so never send a page with a key in
   * it or a link that works once: one where Tisty sees a password or a key is refused.
   */
  readonly source?: string;
  /** Its first steps, in order: up to 50, each one line of up to 500 characters. */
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

export interface TreeShowArgs {
  /** The whole tree, every time: what the last call said and this one does not is gone. */
  readonly rows: readonly TreeRow[];
  /** The id of the tree in the manifest. */
  readonly tree: string;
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

export type UiLeaveArgs = Record<string, never>;

export interface UiOpenArgs {
  /** What to open. */
  readonly kind: OpenKind;
  /**
   * The id of the task, of the document or of the file, as Tisty gives it, or the name of the tag
   * without its #. Every kind needs it but settings, which takes none.
   */
  readonly id?: string;
  /** Whether to open the folder that holds the file instead of the file. Only for a file. */
  readonly inFolder?: boolean;
}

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
