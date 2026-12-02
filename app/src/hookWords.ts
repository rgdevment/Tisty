import { fill, t, type Word } from "./locales";
import {
  HOOK_AGENTS,
  type HookEvent,
  type HookTools,
  type HookTrigger,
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

const agentNamed = (id: string): string => HOOK_AGENTS.find(([known]) => known === id)?.[1] ?? id;

/** When a hook runs, in one line: its moment, its tools when it is around one, its seconds and its agents. */
export const triggerSaid = (trigger: HookTrigger): string =>
  [
    t(EVENT_WORD[trigger.event]),
    onTools(trigger.event) ? t(TOOLS_WORD[trigger.tools]) : null,
    fill("agentHookSeconds", String(trigger.timeout)),
    trigger.agents.map(agentNamed).join(", "),
  ]
    .filter(Boolean)
    .join(" · ");
