import { invoke } from "@tauri-apps/api/core";
import type { Filed, Folded } from "./core";
import { fill, t } from "./locales";

/// The agents in the order Agents lists them, by level and by the name of their folder.
export const ASSISTANTS: readonly (readonly [string, string])[] = [
  ["claude", "Claude"],
  ["codex", "Codex"],
  ["copilot", "Copilot"],
  ["gemini", "Gemini"],
  ["cursor", "Cursor"],
  ["dsh", "DeepSeek Harness"],
];
export const ASSISTANT_FOLDERS: ReadonlySet<string> = new Set(ASSISTANTS.map(([, name]) => name));
export const AGENTS_ICON = "robot";
export const AGENTS_MORE = "tisty:agents-more";

export const bringMoreAgents = () => window.dispatchEvent(new Event(AGENTS_MORE));
export const AGENTS_RESCAN = "tisty:agents-rescan";
/// «Look again»: the assistants are found anew and only what is new comes ticked.
export const rescanAgents = () => window.dispatchEvent(new Event(AGENTS_RESCAN));
export const AGENTS_NAME = "AGENTS";

export interface FileSeen {
  at: string;
  name: string;
  kind: "rule" | "skill" | "memory" | "hook";
  skip: string | null;
  held: boolean;
}

export interface AssistantSeen {
  id: string;
  name: string;
  on: boolean;
  files: FileSeen[];
}

export interface Loose {
  at: string;
  assistant: string;
  changed: boolean;
  /** Left by the person when deleting: never asked about unless they open it. */
  stayed: boolean;
}

export interface Reach {
  /** The files «take away too» removes, handed back as they are: nothing else goes. */
  at: string[];
  agents: string[];
  changed: string[];
  paused: string[];
  rewritten: string[];
}

export interface Dropped {
  gone: string[];
  refused: { id: string; refusal: unknown }[];
  untaken: { at: string; refusal: unknown }[];
  unmarked: { at: string; refusal: unknown }[];
}

export interface AgentsLook {
  folder: string | null;
  docs: number;
  changes: number;
  vanished: number;
  waiting: number;
  unagreed: number;
  proposed: number;
  consented: boolean;
  allOn: boolean;
  asks: boolean;
  assistants: AssistantSeen[];
  both: Both[];
  loose: Loose[];
  unled: string[];
}

export interface Line {
  side: "same" | "tisty" | "file";
  text: string;
}

export interface Both {
  at: string;
  assistant: string;
  composed: boolean;
  lines: Line[];
}

export interface Told {
  at: string;
  assistant: string;
  files: string[];
  standing: string;
}

export interface Rounded {
  told: Told[];
  both: Both[];
  loose: Loose[];
  unled: string[];
}

export interface Refused {
  at: string;
  why: string;
  reason: string;
}

export interface Brought {
  made: number;
  refused: Refused[];
  round: Rounded;
  syncs: boolean;
}

export interface AgentRow {
  file: string;
  /// Outside every computer's own folder, so it is for all of them.
  everyone: boolean;
  kind: "rule" | "skill" | "memory" | "hook";
  level: string;
  name: string;
  label: string;
  skill: string | null;
}

export interface AgentsState {
  folder: string | null;
  held: number;
  consented: boolean;
  allOn: boolean;
  assistants: { id: string; name: string; on: boolean }[];
}

export const agentsState = (): Promise<AgentsState> => invoke("agents_state");

/// Syncing needs the folder, this computer's yes and its switch on.
export const agentsLit = (state: AgentsState): boolean =>
  !!state.folder && state.consented && state.allOn;

/// Only a folder this computer already allowed syncs at once; the rest goes through the first time.
export const onlySwitchedOff = (state: AgentsState): boolean =>
  !!state.folder && state.consented && !state.allOn;

export type AgentsStage = "unbrought" | "brought" | "syncs";

// The count comes from the core alone, so the sidebar and Settings never tell two stages apart.
export const agentsStage = (root: string | null, state: AgentsState | null): AgentsStage | null => {
  if (!root) return "unbrought";
  if (!state) return null;
  if (agentsLit(state)) return "syncs";
  return state.held > 0 || state.consented ? "brought" : "unbrought";
};

/// The coral is Agents' own, and only while it syncs: the purple belongs to Diagrams.
export const agentsPaint = (stage: AgentsStage | null): string =>
  stage === "syncs" ? "text-hue-coral" : "text-faint";

export const isAgentsFolder = (one: Pick<Folded, "parent" | "icon" | "name">): boolean =>
  !one.parent && one.icon === AGENTS_ICON && one.name === AGENTS_NAME;

/// The folder keeps its stored name, which older builds look for; the window says it in the person's language.
export const folderShown = (
  one: Pick<Folded, "parent" | "icon" | "name"> & Partial<Pick<Folded, "agents">>,
  folders?: readonly Folded[],
): string => {
  if (isAgentsFolder(one)) return t("agentsName");
  if (folders && !one.agents && holdsTistySkills(one as Folded, folders))
    return t("agentsAllComputers");
  const computer = one.agents?.computer;
  if (!computer) return one.name;
  return one.agents?.mine ? fill("agentsThisComputer", computer) : computer;
};

/// What another computer keeps is read and moved here, never written nor applied.
export const ofAnother = (folder: Folded | null | undefined): boolean =>
  !!folder?.agents && !folder.agents.mine;

// An assistant with nothing at the root says nothing: what each computer has sits in its own folder.
const emptyAtRoot = (one: Folded, folders: readonly Folded[], root: string): boolean =>
  one.parent === root &&
  !one.agents &&
  !one.icon &&
  ASSISTANT_FOLDERS.has(one.name) &&
  one.holds === 0 &&
  !folders.some((at) => at.parent === one.id);

/// The folders of Agents as they are drawn: the empty ones of the root left out, other computers' last.
export const agentsDrawn = (
  shown: readonly Folded[],
  folders: readonly Folded[],
  root: string | null | undefined,
): Folded[] => {
  if (!root) return [...shown];
  const kept = shown.filter((one) => one.away || !emptyAtRoot(one, folders, root));
  return [...kept.filter((one) => !ofAnother(one)), ...kept.filter(ofAnother)];
};

export const AGENTS_CHANGED = "tisty:agents-changed";
export const AGENTS_FIRST = "tisty:agents-first";
export const askAgents = () => window.dispatchEvent(new Event(AGENTS_FIRST));
export const AGENTS_SYNC = "tisty:agents-sync";
/// «Sync», from the folder's line, its menu or the settings card: at once where this computer said yes, else the first time.
export const syncAgents = () => window.dispatchEvent(new Event(AGENTS_SYNC));

export const agentsLook = (): Promise<AgentsLook> => invoke("agents_look");
export const agentsRescan = (): Promise<AgentsLook> => invoke("agents_rescan");
/// The rules and skills «look again» would tick, by path alone: null without this computer's yes.
export const agentsMemoryWaiting = (): Promise<string[]> => invoke("agents_memory_waiting");
export const agentsTakeable = (): Promise<string[] | null> => invoke("agents_takeable");
export const agentsRows = (only?: string[]): Promise<AgentRow[]> =>
  invoke("agents_rows", { only: only ?? null });
/// «New rule» under Global › Rules › an agent: made in Global for all computers, or the one rules file it already has.
export const newRuleForAll = (level: string): Promise<{ id: string; title: string }> =>
  invoke("agent_rule_new", { level });
export interface CopyPlan {
  readonly path: string;
  readonly adds: string;
  readonly made: boolean;
  readonly already: boolean;
  readonly outside: boolean;
}
export const ruleCopyPlan = (file: string, to: string): Promise<CopyPlan> =>
  invoke("agent_rule_copy_plan", { file, to });
export const ruleCopy = async (
  file: string,
  to: string,
  seen: string,
): Promise<{ id: string; title: string }> => {
  const made = await invoke<{ id: string; title: string }>("agent_rule_copy", { file, to, seen });
  window.dispatchEvent(new Event(AGENTS_CHANGED));
  return made;
};
/// `sync` is null to keep the switch as it is, as «Bring another file» does.
export const agentsBring = (chosen: string[], sync: boolean | null): Promise<Brought> =>
  invoke("agents_bring", { chosen, sync });
export const agentsKeep = (at: string, tisty: boolean): Promise<Rounded> =>
  invoke("agents_keep", { at, tisty });
export const agentsTurn = (assistant: string | null, on: boolean): Promise<Rounded> =>
  invoke("agents_turn", { assistant, on });
export const agentsRound = (): Promise<Rounded> => invoke("agents_round");
export const agentsRestore = (): Promise<{ wrote: number; failed: number; round: Rounded }> =>
  invoke("agents_restore");
export const agentsEmpty = (): Promise<boolean> => invoke("agents_empty");
export const agentsLoose = (at: string, away: boolean): Promise<Rounded> =>
  invoke("agents_loose", { at, away });
export const agentsLead = (): Promise<Rounded> => invoke("agents_lead");
export const agentsReach = (ids: string[]): Promise<Reach> => invoke("agents_reach", { ids });
export const agentsDrop = (ids: string[], away: boolean, at: string[]): Promise<Dropped> =>
  invoke("agents_drop", { ids, away, at });
export const AGENTS_STAYED = "tisty:agents-stayed";
export const askAgentsStayed = () => window.dispatchEvent(new Event(AGENTS_STAYED));

export interface TistySkill {
  name: string;
  label: string;
  about: string | null;
  files: string[];
  yours: boolean;
}

export interface TistyLanding {
  assistant: string;
  at: string;
  standing: string;
  readers: string[];
}

export interface TistySkills {
  version: string;
  on: boolean;
  skills: TistySkill[];
  landing: TistyLanding[];
  plugged: string[];
  leftover: { assistant: string; at: string; changed: boolean | null }[];
}

// The sidebar and the folder view ask at once after each round; one answer serves both, never one asked before a change.
let tistySkillsAsked: Promise<TistySkills> | null = null;
if (typeof window !== "undefined")
  window.addEventListener(AGENTS_CHANGED, () => {
    tistySkillsAsked = null;
  });
export const tistySkills = (): Promise<TistySkills> => {
  tistySkillsAsked ??= invoke<TistySkills>("agents_tisty_skills").finally(() => {
    tistySkillsAsked = null;
  });
  return tistySkillsAsked;
};
export const tistySkillsTake = (on: boolean): Promise<TistySkills> => {
  tistySkillsAsked = null;
  return invoke("agents_tisty_skills_take", { on });
};
export const tistySkillsLeftover = (at: string): Promise<TistySkills> => {
  tistySkillsAsked = null;
  return invoke("agents_tisty_skills_leftover", { at });
};
export const tistySkillsRound = (): Promise<TistySkills> => {
  tistySkillsAsked = null;
  return invoke("agents_tisty_round");
};

export const holdsTistySkills = (folder: Folded | null, folders: readonly Folded[]): boolean =>
  !!folder && folder.name === "Global" && folder.parent === agentsRoot(folders)?.id;

export const agentsRoots = (folders: readonly Folded[]): Folded[] =>
  folders
    .filter((one) => one.parent === null && !one.archived && isAgentsFolder(one))
    .sort((a, b) => a.id.localeCompare(b.id));

export const agentsRoot = (folders: readonly Folded[]): Folded | undefined =>
  agentsRoots(folders)[0];

export const agentsTree = (folders: readonly Folded[]): Set<string> => {
  const root = agentsRoot(folders);
  const tree = new Set<string>(root ? [root.id] : []);
  let grew = tree.size > 0;
  while (grew) {
    grew = false;
    for (const one of folders) {
      if (one.parent && tree.has(one.parent) && !tree.has(one.id)) {
        tree.add(one.id);
        grew = true;
      }
    }
  }
  return tree;
};

export const inAgents = (folder: string | null | undefined, folders: readonly Folded[]) =>
  !!folder && agentsTree(folders).has(folder);

export const agentsPrint = (docs: readonly Filed[], folders: readonly Folded[]): string => {
  const tree = agentsTree(folders);
  return docs
    .filter((one) => one.folder && tree.has(one.folder))
    .map((one) => `${one.file}:${one.wrote ?? ""}:${one.bytes ?? ""}:${one.away}:${one.folder}`)
    .sort((a, b) => a.localeCompare(b))
    .join("|");
};
