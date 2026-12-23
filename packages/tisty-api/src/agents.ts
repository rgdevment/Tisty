import type { HookListed } from "./agentCards";
import type { AgentsCreateHookArgs } from "./args";
import type { TistyMethods } from "./contract";

export type AgentHook = Extract<HookListed, { kind: "tisty" }>;
export type FoundHook = Extract<HookListed, { kind: "found" }>;
export type NewHook = Omit<AgentsCreateHookArgs, "kind" | "key"> & { readonly kind: "new" };

export type AgentsMethods = Pick<
  TistyMethods,
  | "agents.check"
  | "agents.get"
  | "agents.getMeters"
  | "agents.list"
  | "agents.listReaders"
  | "agents.listWaiting"
  | "agents.planSkill"
>;

export type AgentsResolveMethods = Pick<
  TistyMethods,
  "agents.getCopy" | "agents.getDiff" | "agents.keep"
>;

export type AgentsWriteMethods = Pick<
  TistyMethods,
  | "agents.addLead"
  | "agents.copyRule"
  | "agents.createRule"
  | "agents.createSkill"
  | "agents.moveSkill"
  | "agents.setHere"
>;

export type AgentsHooksMethods = Pick<
  TistyMethods,
  | "agents.createHook"
  | "agents.getHook"
  | "agents.listHooks"
  | "agents.runHook"
  | "agents.setHook"
  | "agents.setHookEntry"
>;

export type AgentsImportMethods = Pick<TistyMethods, "agents.openImport">;

export type SessionMethods = Pick<TistyMethods, "agents.listSessions">;
