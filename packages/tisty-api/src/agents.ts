import type { HookListed } from "./agentCards";

export type AgentHook = Extract<HookListed, { kind: "tisty" }>;
export type FoundHook = Extract<HookListed, { kind: "found" }>;
