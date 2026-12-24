import type {
  AgentFound,
  AgentKind,
  MeterCounts as Counts,
  MeterDay as Day,
  MeterGraded as Graded,
  AgentHand as Hand,
  AgentLine as Line,
  MeterOutcome as Outcome,
  MeterRest as Rest,
  MeterScorePart as ScorePart,
  MeterSlow as Slow,
  AgentTheirs as Theirs,
  AgentRow as ToldRow,
  MeterWait as Wait,
} from "tisty-api";

// What Rust answers this window. A plugin is told the same through "agents.*", with the names and words of its API.

export interface OwnFront {
  readonly about: string | null;
  readonly fields: readonly (readonly [string, string])[];
  readonly raw: string | null;
}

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

export type Whose =
  | { readonly is: "everyone"; readonly name?: never }
  | { readonly is: "mine"; readonly name?: never }
  | { readonly is: "other"; readonly name: string };

export interface NamedDoc {
  readonly title: string;
  readonly of: Whose;
}

export interface AgentsState {
  readonly folder: string | null;
  readonly held: number;
  readonly consented: boolean;
  readonly allOn: boolean;
  readonly assistants: readonly AgentFound[];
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

export type AgentRow = Omit<ToldRow, "id"> & { readonly file: string };

export interface PlanRow {
  readonly folder: string;
  readonly readers: readonly string[];
  readonly change: "+" | "=" | "-";
}

export interface Short {
  readonly name: string;
  readonly file: string;
  readonly readers: readonly string[];
}

export interface SkillReader {
  id: string;
  named: string;
  folder: string;
  said: "unasked" | "yes" | "notNow";
  clashes: string[];
}

export interface Times {
  readonly calls: number;
  readonly timed: number;
  readonly typicalMs: number | null;
  readonly slowMs: number | null;
  readonly slowShare: number | null;
  readonly timeoutS: number | null;
  readonly unchecked: number;
}

export interface Part extends Times {
  readonly name: string | null;
}

export interface Tool extends Part {
  readonly ran: number;
  readonly totalMs: number;
  readonly acted: number;
}

export type SignalKind = "secret" | "fetched" | "network" | "credentials" | "thirdParty";

export interface Signal {
  readonly kind: SignalKind;
  readonly level: "critical" | "high" | "medium";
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
