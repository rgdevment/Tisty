import { invoke } from "@tauri-apps/api/core";
import { valuesIn, withField } from "./front";
import type { Shadow } from "./wiredHooks";

export type HookEvent = "start" | "prompt" | "before-tool" | "after-tool" | "stop";
export type HookTools = "any" | "shell" | "write" | "mcp";
export type HookState =
  | "registered"
  | "waiting"
  | "changed"
  | "notAgreed"
  | "placedByAgent"
  | "elsewhere"
  | "away";

export const HOOK_EVENTS: readonly HookEvent[] = [
  "start",
  "prompt",
  "before-tool",
  "after-tool",
  "stop",
];
export const HOOK_TOOLS: readonly HookTools[] = ["any", "shell", "write", "mcp"];
export const HOOK_EXTENSIONS = ["ps1", "sh", "py", "js"] as const;
export const HOOK_AGENTS: readonly (readonly [string, string])[] = [
  ["claude-code", "Claude Code"],
  ["codex", "Codex"],
  ["cursor", "Cursor"],
  ["copilot", "GitHub Copilot CLI"],
  ["antigravity", "Antigravity CLI"],
  ["gemini-cli", "Gemini CLI"],
  ["qwen", "Qwen Code"],
  ["factory", "Factory Droid"],
  ["devin", "Devin Desktop"],
];

// Copilot in another of its homes: `copilot@work` writes to `~/.copilot-work`.
const COPILOT_HOME = /^copilot@[a-z0-9-]+$/;
const COPILOT_NAME = "GitHub Copilot CLI";

/** An agent a hook can name: one of the list, or Copilot in another of its homes. */
export const hookAgentKnown = (id: string): boolean =>
  HOOK_AGENTS.some(([known]) => known === id) || COPILOT_HOME.test(id);

/** Copilot's other homes the connections list shows, in this computer or a distro, each once. */
export const copilotHomes = (
  seen: readonly { readonly id: string; readonly name: string }[],
): (readonly [string, string])[] => {
  const found = new Map<string, string>();
  for (const one of seen) {
    const id = one.id.slice(one.id.lastIndexOf(":") + 1);
    if (COPILOT_HOME.test(id) && !found.has(id))
      found.set(id, one.name || `${COPILOT_NAME} · ${id}`);
  }
  return [...found];
};

/** The name a hook's agent shows: Copilot's other homes name their folder, or their id when it is not known. */
export const hookAgentNamed = (
  id: string,
  homes: readonly (readonly [string, string])[] = [],
): string =>
  HOOK_AGENTS.find(([known]) => known === id)?.[1] ??
  homes.find(([known]) => known === id)?.[1] ??
  (COPILOT_HOME.test(id) ? `${COPILOT_NAME} · ${id}` : id);

export interface AgentHook {
  readonly agent: string;
  readonly name: string;
  readonly at: string;
  readonly takes: boolean;
  readonly installed: boolean;
  readonly sought?: string | null;
  readonly present: boolean;
  readonly here: boolean;
  readonly apart: boolean;
  readonly unread: boolean;
  readonly trustedByHand: boolean;
  readonly stuck: string | null;
  readonly shadow?: Shadow | null;
}

export interface HookLook {
  readonly file: string;
  readonly name: string;
  readonly script: string;
  readonly event: HookEvent;
  readonly tools: HookTools;
  readonly timeout: number;
  readonly agents: readonly string[];
  readonly print: string;
  readonly state: HookState;
  readonly door: boolean;
  readonly kept: boolean;
  readonly here: readonly AgentHook[];
  readonly distros: readonly DistroHook[];
  /** The script type nothing on this computer runs, found by path alone. */
  readonly missing: string | null;
  /** The agent's proposal the approved text came from, while it is still that text. */
  readonly came: { readonly via: string | null; readonly at: string } | null;
}

export type DistroState = "registered" | "waiting" | "changed";

export interface DistroHook {
  readonly name: string;
  readonly state: DistroState;
  /** The copy its yes names is still in the distro's folder, so the version registered there runs. */
  readonly kept: boolean;
}

export interface Tried {
  readonly code: number | null;
  readonly said: string;
  readonly timedOut: boolean;
  readonly tookMs: number;
  readonly missing: string | null;
}

export const HOOK_TIMEOUT = 10;
export const HOOK_TIMEOUT_AT_MOST = 600;

/** When a hook runs: what its `hook-` lines say, and what the new-hook ask and the hook's page set. */
export interface HookTrigger {
  readonly event: HookEvent;
  readonly tools: HookTools;
  readonly timeout: number;
  readonly agents: readonly string[];
}

// A whole number of seconds, and at least one agent the form can show: the core reads nothing else.
export const triggerFits = (trigger: HookTrigger): boolean =>
  trigger.agents.some(hookAgentKnown) &&
  Number.isInteger(trigger.timeout) &&
  trigger.timeout >= 1 &&
  trigger.timeout <= HOOK_TIMEOUT_AT_MOST;

const firstIn = (body: string, key: string): string | undefined => valuesIn(body, key)?.[0]?.trim();

/** A hook's moment as its `hook-` lines say; a line it cannot read falls back to the new-hook defaults. */
export const triggerIn = (body: string): HookTrigger => {
  const event = HOOK_EVENTS.find((one) => one === firstIn(body, "hook-event")) ?? "before-tool";
  const tools = HOOK_TOOLS.find((one) => one === firstIn(body, "hook-tools")) ?? "any";
  const timeout = Number(firstIn(body, "hook-timeout"));
  return {
    event,
    tools,
    timeout: Number.isInteger(timeout) && timeout > 0 ? timeout : HOOK_TIMEOUT,
    agents: (valuesIn(body, "hook-agents") ?? []).map((one) => one.trim()).filter(Boolean),
  };
};

/** The hook's `hook-` lines rewritten to `trigger`; its card line, its title and its script stay as they are. */
export const withTrigger = (body: string, trigger: HookTrigger): string =>
  (
    [
      ["hook-event", trigger.event],
      ["hook-tools", onTools(trigger.event) ? trigger.tools : "any"],
      ["hook-timeout", String(trigger.timeout)],
      ["hook-agents", `[${trigger.agents.join(", ")}]`],
    ] as const
  ).reduce((now, [key, value]) => withField(now, key, value), body);

export interface NewHook {
  readonly name: string;
  readonly event: HookEvent;
  readonly tools: HookTools;
  readonly timeout: number;
  readonly agents: readonly string[];
  readonly everyone: boolean;
}

const NAME = /^[a-z0-9_][a-z0-9._-]{0,59}$/;

export const hookNameFits = (stem: string): boolean => NAME.test(stem) && !stem.endsWith(".");

export const onTools = (event: HookEvent): boolean =>
  event === "before-tool" || event === "after-tool";

/// Under this many seconds a hook on every tool call has little left for its script once a shell starts and a busy
/// computer slows it: the measure of 08-12 gave up to 0.4 s to start a shell and 0.6 s to stop a process tree.
export const SHORT_ON_EVERY_TOOL = 5;

/** A hook that runs around every tool call with a short time: said when it is written or registered, never stopped. */
export const shortOnEveryTool = (trigger: Pick<HookTrigger, "event" | "tools" | "timeout">) =>
  onTools(trigger.event) && trigger.tools === "any" && trigger.timeout < SHORT_ON_EVERY_TOOL;

export const hookNew = (asked: NewHook): Promise<{ id: string; title: string }> =>
  invoke("agent_hook_new", { asked });

export const hookLook = (file: string): Promise<HookLook> => invoke("agent_hook_look", { file });

export type FoundUnfit =
  | "moment"
  | "matcher"
  | "narrower"
  | "inline"
  | "variable"
  | "arguments"
  | "extension"
  | "missing"
  | "outside"
  | "tooBig"
  | "notText"
  | "secret"
  | "nameBad"
  | "nameTaken";

/** A hook the person already has in an agent's own file, read as it is; nothing runs or changes. */
export interface FoundHook {
  readonly key: string;
  readonly name: string;
  readonly command: string;
  readonly path: string | null;
  readonly agents: readonly string[];
  readonly files: readonly string[];
  readonly event: HookEvent | null;
  readonly tools: HookTools | null;
  readonly timeout: number;
  readonly unfit: FoundUnfit | null;
  readonly matcher: string | null;
  readonly fits: readonly string[];
  readonly thirdParty: boolean;
  readonly speaks: boolean;
  readonly beside: boolean;
}

export const hooksFound = (): Promise<FoundHook[]> => invoke("agent_hooks_found");

export const hookBring = (key: string): Promise<{ id: string; title: string }> =>
  invoke("agent_hook_bring", { key });

export type OriginalState =
  | "offer"
  | "waiting"
  | "changed"
  | "twice"
  | "otherMoment"
  | "scriptChanged"
  | "speaks"
  | "beside"
  | "link"
  | "taken"
  | "putBack";

/** An agent's own entry for a hook brought from it, and whether Tisty may take it out here. */
export interface Original {
  readonly agent: string;
  readonly at: string;
  readonly raw: string;
  readonly print: string;
  readonly script: string;
  readonly state: OriginalState;
  readonly codex: boolean;
}

export const hookOriginals = (file: string): Promise<Original[]> =>
  invoke("agent_hook_originals", { file });

// The entry is cut from its file mid-line: its first line lost the indent the others keep.
export const entryShown = (raw: string): string => {
  const [first = "", ...rest] = raw.split(/\r?\n/);
  const indents = rest
    .filter((line) => line.trim() !== "")
    .map((line) => line.length - line.trimStart().length);
  const cut = indents.length > 0 ? Math.min(...indents) : 0;
  return [
    first.trimStart(),
    ...rest.map((line) => (line.trim() === "" ? "" : line.slice(cut))),
  ].join("\n");
};

export const hookTakeOriginal = (file: string, agent: string, print: string): Promise<Original[]> =>
  invoke("agent_hook_take_original", { file, agent, print });

export const hookPutBack = (
  file: string,
  agent: string,
  at: string,
  again: boolean,
): Promise<Original[]> => invoke("agent_hook_put_back", { file, agent, at, again });

export const hookRegister = (file: string, print: string, distro?: string): Promise<HookLook> =>
  invoke("agent_hook_register", { file, print, distro: distro ?? null });

/** `back` is the person's answer about the entries Tisty took out of the agents for this hook: they go back first. */
export const hookUnregister = (file: string, distro?: string, back = true): Promise<HookLook> =>
  invoke("agent_hook_unregister", { file, distro: distro ?? null, back });

export const hookTry = (file: string, print: string, distro?: string): Promise<Tried> =>
  invoke("agent_hook_try", { file, print, distro: distro ?? null });

export const hookLookWsl = (file: string, distro: string): Promise<AgentHook[]> =>
  invoke("agent_hook_look_wsl", { file, distro });
