import type { AgentDoc, Line } from "./agentDocs";
import type { Meter, SkillMeter } from "./meters";
import type { Body } from "./shapes";

// A document of the AGENTS folder that carries an agent's rule, skill, memory or hook, read from its first lines.
export interface AgentRow {
  readonly id: string;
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

// A folder a skill would be written to: a new copy, the one there now, or one no longer written, whose files stay.
export interface PlanRow {
  readonly folder: string;
  readonly readers: readonly string[];
  readonly change: "add" | "keep" | "leave";
}

// A skill of every assistant that only some of those found here read.
export interface Short {
  readonly name: string;
  readonly id: string;
  readonly readers: readonly string[];
}

export type Whom = "global" | "claude" | "codex";

export interface SkillReader {
  id: string;
  named: string;
  folder: string;
  said: "unasked" | "yes" | "not-now";
  clashes: string[];
}

// All under "agents.read". They say how the rules, skills and hooks stand on this computer and never what a file
// outside Tisty says. Every skill and hook named is one whose document "docs.read" reaches: with "root": "agents", all
// of them. A place on the disk is told from `~`, the person's own folder.
export interface AgentsMethods {
  // `home` is this computer's own folder in there, null until something of its own is made.
  "agents.check": {
    args: Record<string, never>;
    value: AgentsState & { readonly home: string | null };
  };
  // In the order the person gave them in the sidebar. `only` holds ids.
  "agents.list": {
    args: { only?: readonly string[] };
    value: { readonly items: readonly AgentRow[]; readonly next: null };
  };
  // What could still come into the folder: `files` is null until the person says yes to Agents on this computer, and
  // `memories` names the folders whose memories have not been brought.
  "agents.listWaiting": {
    args: Record<string, never>;
    value: { readonly files: readonly string[] | null; readonly memories: readonly string[] };
  };
  "agents.listReaders": {
    args: Record<string, never>;
    value: { readonly readers: readonly SkillReader[]; readonly short: readonly Short[] };
  };
  // Where a skill of that name would be written for `to`, against where it is for `from`. It writes nothing.
  "agents.planSkill": {
    args: { name: string; from?: Whom; to: Whom };
    value: { readonly items: readonly PlanRow[]; readonly next: null };
  };
  // How often each hook and skill ran in the last month. `countsSkills` is false when the person turned that count off.
  // A hook's `seats` name WSL distributions, so they come empty without "platform.wsl".
  "agents.getMeters": {
    args: Record<string, never>;
    value: {
      readonly hooks: readonly Meter[];
      readonly skills: readonly SkillMeter[];
      readonly countsSkills: boolean;
    };
  };
  // How a document stands in each file it is written to here; null when it carries nothing of an agent. What a
  // file outside Tisty says takes "agents.resolve", and the words that wait for the person only Tisty shows.
  "agents.get": { args: { id: string }; value: AgentDoc | null };
}

// Under "agents.resolve", over the files a document of Agents is written to. `at` is a place as "agents.get" tells it.
// Nothing with a secret in it is told.
export interface AgentsResolveMethods {
  // What the file says now against what Tisty would write there; empty when both agree. `more` when either is longer than
  // the 2,000 lines compared.
  "agents.getDiff": {
    args: { id: string; at: string };
    value: { readonly items: readonly Line[]; readonly more: boolean };
  };
  // The whole text of the file, or of one of the copies kept of it. Each remembers the documents its words came from,
  // and "docs.read" has to reach them all. When nobody can tell them, as for a copy an earlier Tisty kept, or one was
  // deleted for good, it takes "docs.locked". Such a copy may hold words of a kind plugins are not shown.
  "agents.getCopy": {
    args: { id: string; at: string; copy?: number };
    value: { readonly body: Body };
  };
  // Tisty shows the person what would change, and only their yes does it: the document takes what the file says, the
  // file takes what the document says, or a kept copy goes back over the file. A file of more than 2,000 lines comes in
  // only for a document written to one place and one assistant, and the person reads all of it first; for any other it is
  // "unfit". A copy that long goes back once the person reads all of it too.
  // Only within a second of a click or a key in the view that asks, or while one of its commands runs, and "denied"
  // otherwise. Each click or key brings one question, and a yes makes room for one more.
  "agents.keep": {
    args: { id: string; at: string; keep: "file" | "tisty" | "copy"; copy?: number };
    value: { readonly answer: "done" | "declined" };
  };
}

// Under "agents.write". Each shows the person every document and file that would change, and only their yes does it,
// for what was shown alone. "docs.read" has to reach every document it touches. A document with words the person has
// not approved is "unfit", a locked one "locked", and with Agents or that assistant off here the call is "closed".
// Only within a second of a click or a key in the view that asks, or while one of its commands runs, and "denied"
// otherwise. Each click or key brings one question, and a yes makes room for one more.
export interface AgentsWriteMethods {
  // Whether a rule or a skill applies on this computer. With `here` false the file of a rule stays as it is, and an
  // applied skill goes with all its documents: the copies nobody changed are deleted, with a backup.
  "agents.setHere": {
    args: { id: string; here: boolean };
    value: { readonly answer: "done" | "declined" };
  };
  // Puts back the line Gemini reads the shared rules through, and writes the files that waited for it.
  "agents.addLead": {
    args: Record<string, never>;
    value: { readonly answer: "done" | "declined" };
  };
  // An empty rule: `to` is an assistant's id, or "global" for all of them. `id` is null unless it was made.
  "agents.createRule": {
    args: { to: string };
    value: { readonly answer: "done" | "declined"; readonly id: string | null };
  };
  // Adds the words of a shared rule at the end of that assistant's own rule. `id` is the rule they went into.
  "agents.copyRule": {
    args: { id: string; to: string };
    value: { readonly answer: "done" | "declined"; readonly id: string | null };
  };
  // A skill with its name and one line of up to 1,000 characters for what it does, for all the person's computers or,
  // with `everyone` false, for this one. With any of the first three missing Tisty opens its own form with the rest
  // filled in, and saving it is the yes: they may change all of it, and `id` is null too when "docs.read" does not reach
  // what was made. "unfit" for a name taken in Agents or on this disk, and for "tisty" and the names Tisty ships.
  "agents.createSkill": {
    args: { name?: string; about?: string; to?: Whom; everyone?: boolean };
    value: { readonly answer: "done" | "declined"; readonly id: string | null };
  };
  // Changes whom a skill is for, all its files at once or none of them. `ids` holds one document of it: one skill for
  // each call. The copies in the folders it leaves stay there, and so does a file already in its new place with other
  // words: the person is told of both.
  "agents.moveSkill": {
    args: { ids: readonly [string]; to: Whom };
    value: { readonly answer: "done" | "declined" };
  };
}
