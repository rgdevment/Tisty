import type { Signal, SignalKind } from "./api/agentShapes";
import { fill, t, type Word } from "./locales";
import {
  type HookEvent,
  type HookTools,
  type HookTrigger,
  hookAgentNamed,
  onTools,
} from "./userHooks";

export const EVENT_WORD: Record<HookEvent, Word> = {
  start: "agentHookEventStart",
  prompt: "agentHookEventPrompt",
  "before-tool": "agentHookEventBeforeTool",
  "after-tool": "agentHookEventAfterTool",
  stop: "agentHookEventStop",
};

export const TOOLS_WORD: Record<HookTools, Word> = {
  any: "agentHookToolsAny",
  shell: "agentHookToolsShell",
  write: "agentHookToolsWrite",
  mcp: "agentHookToolsMcp",
};

/** When a hook runs, in one line: its moment, its tools when it is around one, its seconds and its agents. */
export const triggerSaid = (trigger: HookTrigger): string =>
  [
    t(EVENT_WORD[trigger.event]),
    onTools(trigger.event) ? t(TOOLS_WORD[trigger.tools]) : null,
    fill("agentHookSeconds", String(trigger.timeout)),
    trigger.agents.map((id) => hookAgentNamed(id)).join(", "),
  ]
    .filter(Boolean)
    .join(" · ");

const SIGNAL_WORD: Record<SignalKind, Word> = {
  secret: "hookSafeSecret",
  fetched: "hookSafeFetched",
  network: "hookSafeNetwork",
  credentials: "hookSafeCreds",
  thirdParty: "agentHookFoundThirdParty",
};

export const signalSaid = (signal: Signal): string => t(SIGNAL_WORD[signal.kind]);
