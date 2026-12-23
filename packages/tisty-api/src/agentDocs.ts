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
  | { state: "no-consent" }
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
  readonly changedAt: string | null;
  readonly bytes: number | null;
  readonly kept: readonly Backup[];
  readonly heldBy: readonly string[];
  readonly clash: boolean;
  readonly theirs: Theirs | null;
  readonly readers: readonly string[];
  readonly folder: string;
}

export interface Theirs {
  readonly unit: string;
  readonly kept: boolean;
}

export type Here =
  | "applied"
  | "waiting"
  | "approved-waiting"
  | "declined"
  | "not-agreed"
  | "placed-by-agent"
  | "other-memory"
  | "other-computer"
  | "apart"
  | "contested"
  | "aside"
  | "away"
  | "hook-waiting"
  | "hook-registered"
  | "newer";

export interface Proposal {
  readonly print: string;
  readonly via: string | null;
  readonly at: string;
  readonly stale: boolean;
  /** Made when the document was for another agent, or no longer fits what it says. */
  readonly unfit: "retargeted" | "unfit" | null;
  /** On a hook, what it would change: the script registered here or the approved text; null on any other document. */
  readonly against: "registered" | "approved" | null;
  /** On a hook whose trigger the proposal changes: its front lines before and after. */
  readonly retimed?: readonly [string, string] | null;
}

export type Hand = "here" | "elsewhere" | "agent" | "earlier" | "outside";

export interface Agreeing {
  readonly hand: Hand;
  readonly approved: "never" | "kept" | "elsewhere";
}

export interface Wrote {
  readonly hand: Hand;
  /** The assistant by its name, or a plugin by its id. */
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
