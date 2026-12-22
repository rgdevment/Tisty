import type { AgentDoc, Line } from "./agentDocs";
import type { Body } from "./contract";
import type { Meter, SkillMeter } from "./meters";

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
  "agents.keep": {
    args: { id: string; at: string; keep: "file" | "tisty" | "copy"; copy?: number };
    value: { readonly answer: "done" | "declined" };
  };
}
