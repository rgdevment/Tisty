import { invoke } from "@tauri-apps/api/core";
import { writeHtml, writeText } from "@tauri-apps/plugin-clipboard-manager";
import type { Came, Settled } from "./api/sync";
import { closeAsDone, closeAsDropped, type Reading, type Task, type Whole } from "./api/tasks";
import { heed } from "./chime";
import { closed } from "./closing";
import type { Dated } from "./deadlines";
import type { PieceShowing } from "./pieceWindow";
import type { WiredHooks } from "./wiredHooks";

export {
  type Arrived,
  type Clashing,
  type Compaction,
  type Doc,
  type DocFacts,
  docAddress,
  docAdopt,
  docAway,
  docBack,
  docBackable,
  docCompactedLast,
  docCopy,
  docDrawn,
  docDrop,
  docExport,
  docFacts,
  docFile,
  docFromHtml,
  docFromText,
  docImport,
  docKeepCompacted,
  docLetGo,
  docLock,
  docMerge,
  docNew,
  docOpened,
  docOrder,
  docPage,
  docPlain,
  docRead,
  docs,
  docsCatchUp,
  docsPack,
  docsUnpack,
  docUnflag,
  docWord,
  docWrite,
  type Filed,
  type Folded,
  folderAdd,
  folderAway,
  folderDrop,
  folderFile,
  folderLook,
  folderRename,
  guide,
  type IdeaMarked,
  keepFile,
  type Left,
  learnedWord,
  type Marked,
  type Mend,
  mendsIn,
  noteDrawn,
  type Opened,
  type Packed,
  type Papers,
  type ParcelAnswer,
  type Piece,
  pagePdf,
  type Signed,
  sign,
  signed,
  signName,
  signTheRest,
  spelled,
  spelledWord,
  type Taken,
  type Unpacked,
  type Woven,
} from "./api/documents";
export {
  type Astray,
  type BackedUp,
  backUp,
  type Came,
  type Carried,
  type Carrying,
  type Cause,
  type CloudStatus,
  type Connected,
  checked,
  chooseSync,
  cloudAbandon,
  cloudChoose,
  cloudConnect,
  cloudConnectCancel,
  cloudConnectDav,
  cloudForget,
  cloudHealth,
  cloudPause,
  cloudRevoke,
  cloudStatus,
  cloudStranded,
  cloudWipe,
  confirmMachineKey,
  type DavSignIn,
  folderAstir,
  type Glimpse,
  type Gone,
  glimpseFetch,
  glimpseKept,
  type Health,
  type Heard,
  type Joining,
  joining,
  joinThem,
  type Keeper,
  type Kin,
  keeperOf,
  keepers,
  type LastRound,
  leaveHere,
  type Machine,
  type MovePlan,
  type Moving,
  makeRoom,
  mergeStores,
  moveDropped,
  movePending,
  movePlan,
  moveTo,
  type Offering,
  type Peeked,
  type Pick,
  paperRifts,
  placePeek,
  placeRaised,
  placeRaisedTold,
  type ReadSoFar,
  type Reviewed,
  type Rift,
  rebuild,
  removeMachine,
  renameMachine,
  restore,
  type SealRoom,
  type SealShown,
  type SealTold,
  type Settled,
  type Stray,
  type Strays,
  sealingBegin,
  sealingCancel,
  sealingHeard,
  sealingPhrase,
  sealingResume,
  sealingRoom,
  sealingShown,
  sealingWipe,
  settlePaper,
  stillAtOdds,
  straysAt,
  syncKin,
  syncNow,
  syncState,
  type ThisMachine,
  type Told,
  type Torn,
  type Toward,
  takeOver,
  thisMachine,
  type Waiting,
  type Weight,
  waitingMachines,
  weavePaper,
} from "./api/sync";

export {
  addPart,
  allRoutines,
  archiveShape,
  type Change,
  type Coming,
  type Counted,
  type DateSpec,
  type DraftEdit,
  draftDrop,
  draftEdits,
  draftKeep,
  draftsKept,
  erase,
  fold,
  giveToAgent,
  type Habit,
  type Handed,
  hang,
  type KeptDraft,
  type List,
  type LogEntry,
  leaveClosed,
  letGo,
  listAdd,
  listArchive,
  listDrop,
  listLook,
  listRename,
  listUnarchive,
  type Month,
  type Offered,
  owed,
  ownerSeen,
  type Priority,
  partsOf,
  patch,
  type Reading,
  type Repeat,
  type Repeated,
  type Resolved,
  type Row,
  readAs,
  reopen,
  repeatedLists,
  type Series,
  type Shape,
  type Snapshot,
  type Status,
  type Step,
  type StepDated,
  snapshot,
  sow,
  sowLists,
  stepDates,
  stepsSaid,
  stillOpen,
  type Task,
  type TaskDoc,
  type Trace,
  type Turn,
  taskDocMake,
  taskDocMerge,
  taskDocOpen,
  taskDocSettled,
  taskLeft,
  taskOf,
  taskPageImport,
  taskRefer,
  taskSeries,
  taskStory,
  tidyMerged,
  undoClose,
  unmark,
  type View,
  type Volume,
  type Whole,
  wholesOffered,
} from "./api/tasks";

export const STORY_AT = 3;

// The same sum the core makes of a task's volume: prose, then steps and references by bucket.
export const weightOf = (task: Task): number => {
  const steps = task.volume?.steps ?? 0;
  const refs = task.volume?.refs ?? 0;
  const plan = steps >= 8 ? 2 : steps >= 3 ? 1 : 0;
  const links = refs >= 3 ? 2 : refs >= 1 ? 1 : 0;
  const visits = Math.max(0, (task.volume?.grew ?? 0) - 1);
  return Math.max((task.volume?.prose ?? 0) + plan + links, visits);
};

export const readingOf = (task: Task): Reading => {
  if (task.repeat || task.after) return "routine";
  if (task.read_as === "story" || task.read_as === "trace") return task.read_as;
  return weightOf(task) >= STORY_AT ? "story" : "trace";
};

// Only a closed trace goes; a story is hidden, and converting it is the deliberate step.
export const erasable = (task: Task): boolean =>
  task.status !== "open" && readingOf(task) === "trace";

export type { Chapter, Page, Story } from "./trailPages";
export type Scope = "either" | "open" | "archived";

export interface Sighting {
  id: string;
  title: string;
  line: string;
  archived: boolean;
}

export interface Found extends Dated {
  tasks: Task[];
  papers: Sighting[];
  total: number;
  wholes?: Record<string, Whole>;
}

export const search = (query: string, scope?: Scope): Promise<Found> =>
  invoke("search", { query, scope });
export interface Closing {
  rung?: boolean;
  asking?: () => void;
}

// What this round wrote has to reach the page before closing reads it.
export const complete = (
  id: string,
  also?: string[],
  summary?: string,
  how: Closing = {},
): Promise<Task> =>
  closed(id, false, (staying) => closeAsDone(id, staying, also, summary, how.rung), how.asking);

export interface Agent {
  on: boolean;
  called?: string;
  code?: string;
  asks?: boolean;
  hooks?: boolean;
}

export const agentState = (): Promise<Agent> => invoke("agent");
export const agentTurn = (on: boolean): Promise<Agent> => invoke("agent_turn", { on });
export const agentAsks = (on: boolean): Promise<Agent> => invoke("agent_asks", { on });
export const agentHooks = (on: boolean): Promise<Agent> => invoke("agent_hooks", { on });

export const attach = (path: string, label?: string, shape?: "full" | "light"): Promise<string> =>
  invoke("attach", { path, label, shape });
export type PastedPart = {
  upload: string;
  name: string;
  kind: string;
  at: number;
  last: boolean;
};
export const attachPastedPart = (part: PastedPart, bytes: Uint8Array): Promise<string> =>
  invoke("attach_pasted_part", bytes, {
    headers: {
      "x-upload": part.upload,
      "x-name": encodeURIComponent(part.name),
      "x-kind": encodeURIComponent(part.kind),
      "x-at": String(part.at),
      "x-last": part.last ? "1" : "",
    },
  });
export const attachPastedAbort = (upload: string): Promise<string> =>
  invoke("attach_pasted_part", new Uint8Array(0), {
    headers: { "x-upload": upload, "x-abort": "1" },
  });

export const openLink = (url: string): Promise<void> => invoke("open_link", { url });

export type Viewed = { id: string; file: string; title: string; place: string };
export type Showing = PieceShowing | { kind: "diagram"; paper: Viewed; source: string };
export const viewShown = (): Promise<Showing> => invoke("view_shown");
export const viewGo = (file: string): Promise<void> => invoke("view_go", { file });
export const viewWelcomed = (): Promise<void> => invoke("view_welcomed");
export const viewDoc = (paper: Viewed): Promise<void> => invoke("view_doc", { paper });

export const served = (reference: string): Promise<string> => invoke("served", { reference });
export const drawsHeicHere = (): Promise<boolean> => invoke("draws_heic");

export const attached = (reference: string): Promise<number[]> => invoke("attached", { reference });
export const keptHere = (reference: string): Promise<boolean> => invoke("kept_here", { reference });
export const copyAttached = (reference: string, to: string): Promise<void> =>
  invoke("copied", { reference, to });

export const opened = (reference: string): Promise<void> => invoke("opened", { reference });
export const shownInFolder = (reference: string): Promise<void> =>
  invoke("shown_in_folder", { reference });

export interface Linked {
  kind: "doc" | "task";
  id: string;
  title: string;
}

export interface Twin {
  at: string;
  links: Linked[];
  locked?: string | null;
  came?: Came | null;
}

export interface Pair {
  bytes: number;
  stays: string;
  copies: Twin[];
  unread?: string | null;
}

export interface Joined {
  freed: number;
  relinked: number;
  left: string[];
}
export type Unvouched = { at: string; bytes: number };
export type Vouched = { kept: number; unlike: string[]; gone: string[] };
export interface Unvouching {
  found: Unvouched[];
  unread: string | null;
}

export const unvouchedAttachments = (): Promise<Unvouching> => invoke("unvouched_attachments");
export const vouchAttachments = (): Promise<Vouched> => invoke("vouch_attachments");

export interface About {
  version: string;
  sandbox: string | null;
  repository: string;
  license: string;
  store: string;
  candidates: boolean;
  candidatesApply: boolean;
  autoUpdates: boolean;
  autoUpdatesApply: boolean;
  autoFailed?: string | null;
  lookAlone?: boolean;
  ownSource?: string | null;
  keptByTheStore: boolean;
  notSold?: boolean;
  standing?: Standing;
}

export interface Standing {
  phrase: "none" | "loose" | "ok" | "elsewhere";
  door: string | null;
  looked: string | null;
}

export type Holds = "everywhere" | "mine" | "shared";

export interface Freeing {
  gone: number;
  freed: number;
  done: boolean;
}

export const freeUp = (): Promise<Freeing> => invoke("free_up");
export const stopFreeing = (): Promise<void> => invoke("stop_freeing");

export interface Unused {
  files: number;
  bytes: number;
}

export const unusedAttachments = (days: number): Promise<Unused> =>
  invoke("unused_attachments", { days });
export const freeSpace = (days: number): Promise<Freeing> => invoke("free_space", { days });

export type Theme = "light" | "dark";

export interface Settings {
  quiet: string[];
  urgent?: boolean;
  locale?: string;
  theme?: Theme;
  holds: Holds;
  shares: boolean;
  onlySharedAbove: number;
  onClose?: "hide" | "quit";
  calendar?: "google" | "outlook" | "outlook-work" | "apple";
  quickKeys?: string;
  ideaKeys?: string;
  historyDays: number;
}

export const noteTrouble = (code: string, name?: string): Promise<void> =>
  invoke("note_trouble", { code, name });

export type Route = "store" | "brew" | "download";

export interface Ready {
  version: string;
  route: Route;
  installs: boolean;
  coming?: StoreWait | null;
}

export type StoreWait = "queued" | "paused" | "notYet";

export interface Underway {
  stage: "getting" | "installing";
  far: number;
}

export const updateReady = (look?: "now" | "pressed"): Promise<Ready | null> =>
  invoke("update_ready", { look });

export const updateInstall = (): Promise<void> => invoke("update_install");

export const noteBreak = (
  kind: string,
  said: string | null,
  frames: string,
  stopped: boolean,
): Promise<void> => invoke("note_break", { kind, said, frames, stopped });
export const settings = (): Promise<Settings> => invoke("settings");
export const keepSettings = (settings: Settings): Promise<Settings> =>
  invoke<Settings>("keep_settings", { settings }).then((kept) => {
    if (Array.isArray(kept?.quiet)) heed(kept.quiet);
    return kept;
  });

export const about = (): Promise<About> => invoke("about");

export const updateCandidates = (wants: boolean): Promise<void> =>
  invoke("update_candidates", { wants });

export const updateAutomatic = (wants: boolean): Promise<void> =>
  invoke("update_automatic", { wants });

export const updateAloneDue = (): Promise<boolean> => invoke("update_alone_due");
export const notices = (): Promise<string> => invoke("notices");
export const licences = (): Promise<string> => invoke("licences");

export const starDue = (): Promise<boolean> => invoke("star_due");

export const starDone = (): Promise<void> => invoke("star_done");

export interface DoorDue {
  why: "installed" | "mute" | "knocked";
  by: string | null;
}

export const doorDue = (): Promise<DoorDue | null> => invoke("door_due");

export const doorDone = (): Promise<void> => invoke("door_done");
export const tornTold = (): Promise<boolean> => invoke("torn_told");

export const doorHeard = (): Promise<void> => invoke("door_heard");
export interface ReportText {
  text: string;
  name: string;
}

export const report = (): Promise<ReportText> => invoke("report");
export const keepReport = (at: string, text: string): Promise<void> =>
  invoke("keep_report", { at, text });
export const twinned = (): Promise<Pair[]> => invoke("twinned");
export const twinsJoin = (keep: string, go: string[]): Promise<Joined> =>
  invoke("twins_join", { keep, go });

export const whatWentAmiss = (said: Settled) =>
  (said.unprojected && "ownLogUnreadable") ||
  (said.astray?.length && "someDocsAstray") ||
  (said.disowned?.length && "someoneDisowned") ||
  (said.waiting?.length && "someoneUnconfirmedHolds") ||
  (said.unconfirmed?.length && "someoneUnconfirmed") ||
  (said.unreadable?.length && "someoneUnreadable") ||
  null;

const WAITS = {
  budget: "deferredBudget",
  limit: "deferredLimit",
  offline: "deferredOffline",
  paused: "deferredPaused",
  troubled: "deferredTroubled",
  unsent: "deferredUnsent",
} as const;

// A round left for later is no error, and a busy or changed one retries by itself, so only these are said.
export const whatWaits = (said: Settled): (typeof WAITS)[keyof typeof WAITS] | null => {
  const reason = said.deferred?.reason;
  return reason && reason in WAITS ? WAITS[reason as keyof typeof WAITS] : null;
};

export interface Reach {
  binary?: string;
}

export const reachable = (): Promise<Reach> => invoke("reachable");

export interface Wired {
  id: string;
  name: string;
  also?: string | null;
  place?: string | null;
  at: string;
  wired: boolean;
  astray: boolean;
  gone?: boolean;
  apart?: boolean;
  unread?: boolean;
  installed?: boolean;
  points?: string | null;
  maybe: boolean;
  byHand: boolean;
  byPlugin?: boolean;
  manual: { file: string; snippet: string; cli?: string | null };
  hooks?: WiredHooks | null;
  /** Another Copilot home that reaches its files through a link: Tisty leaves it as it is. */
  linked?: "sharesUsual" | "away" | null;
}

export interface InDistro {
  distro: { name: string; shut: boolean; command?: string | null };
  seen: Wired[];
}

export const seenAgents = (): Promise<Wired[]> => invoke("wiring");
export const watchedAgents = (): Promise<{ agent: Agent; seen: Wired[] | null } | null> =>
  invoke("wiring_watched");
export const wiringKnown = (): Promise<Wired[]> => invoke("wiring_known");
export type Refreshed = { id: string; name: string };
export const hooksRound = (): Promise<Refreshed[]> => invoke("hooks_round");
export const wslDistros = (): Promise<string[]> => invoke("wsl_distros");
export const wslSeen = (name: string): Promise<InDistro> => invoke("wsl_seen", { name });
export const wslWatched = (names: string[]): Promise<Wired[]> => invoke("wsl_watched", { names });

/** One assistant as the person meets it: what it is called, whether it is wired, what it wrote. */
export interface Assistant {
  via: string | null;
  named: string;
  wired: boolean | null;
  filed: number;
  wrote: number;
  last: string | null;
}
export const assistants = (): Promise<Assistant[]> => invoke("assistants");
export const wireAgent = (id: string): Promise<Wired[]> => invoke("wire", { id });
export const unwireAgent = (id: string): Promise<Wired[]> => invoke("unwire", { id });
export const leaveToPlugin = (id: string): Promise<Wired[]> => invoke("leave_to_plugin", { id });
export const recordsForget = (id: string): Promise<Wired[]> => invoke("records_forget", { id });
export interface MendAsked {
  connection?: string;
  hooks: string[];
  hooksOut: boolean;
}
export interface MendAnswer {
  seen: Wired[];
  connection?: unknown;
  hooks?: unknown;
}
export const mendAgent = (id: string, ask: MendAsked) => invoke<MendAnswer>("mend", { id, ask });
export const hooked = (id: string, on: boolean) => invoke<Wired[]>(on ? "hook" : "unhook", { id });

export interface Waking {
  offered: boolean;
  wakes: boolean;
  theirs: boolean;
}

export const waking = (): Promise<Waking> => invoke("waking");
export const wakeFor = (wanted: boolean): Promise<Waking> => invoke("wake_for", { wanted });

export interface Settling {
  ran: boolean;
  brought: boolean;
  agrees: boolean;
  was?: string;
  stuck?: { code: string; name?: string };
}

export const settleIn = (): Promise<Settling> => invoke("settle_in");

export type Door = "task" | "idea";
export const shortcut = (door: Door = "task"): Promise<string | null> =>
  invoke("shortcut", { door });
export const shortcutsOffered = (door: Door = "task"): Promise<string[]> =>
  invoke("shortcuts_offered", { door });
export const keepShortcut = (keys: string, door: Door = "task"): Promise<string | null> =>
  invoke("keep_shortcut", { keys, door });

export const closeWindow = (how?: "hide" | "quit", remember?: boolean): Promise<void> =>
  invoke("close_window", { how, remember });
export const keepLocale = (locale?: string): Promise<string | null> =>
  invoke("keep_locale", { locale });
export const keepTheme = (theme?: Theme): Promise<Theme | null> => invoke("keep_theme", { theme });
export const keepClosing = (how: "hide" | "quit" | "ask"): Promise<void> =>
  invoke("keep_closing", { how });
export const retireAttachment = (reference: string): Promise<void> =>
  invoke("retire_attachment", { reference });
export const retireAttachments = (references: string[]): Promise<number> =>
  invoke("retire_attachments", { references });

export const revealed = (path: string): Promise<void> => invoke("revealed", { path });

export const copied = (text: string): Promise<void> => writeText(text);
export const copiedHtml = (html: string, plain: string): Promise<void> => writeHtml(html, plain);
export const menuPasted = (plainly: boolean): Promise<boolean> =>
  invoke<boolean>("menu_pasted", { plainly }).catch(() => false);

export const weighs = (reference: string): Promise<number> => invoke("weighs", { reference });

export const roomy = (): Promise<number> => invoke("roomy");
// The last words typed on its page have to land before letting it go puts the page away.
export const discard = (id: string): Promise<Task> =>
  closed(id, true, (staying) => closeAsDropped(id, staying));

/// Only to stop the window offering what the core would refuse; depth.test.ts pins the two together.
export const DEEPEST = 6;

export const FOLDER_NAME_AT_MOST = 40;

export type { Paper } from "tisty-editor/read";

export const ALIAS_AT_MOST = 40;
export const NAME_AT_MOST = 80;

export type { Admitted, Newcomer } from "./admitting";

export const parted = (): Promise<void> => invoke("parted");
export const partingWaits = (shown: boolean): Promise<void> => invoke("parting_waits", { shown });
export const partingStays = (): Promise<void> => invoke("parting_stays");
export const keptForTheEnd = (round: number): Promise<void> =>
  invoke("kept_for_the_end", { round });

export interface Afoot {
  stage: "packing" | "landing";
  far: number;
  done: number;
  whole: number;
}

export const icons = (): Promise<string[]> => invoke("icons");
export const families = (): Promise<[string, number][]> => invoke("families");
