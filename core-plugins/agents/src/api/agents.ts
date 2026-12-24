import type { AgentWhom, HookEntry, TistyMethods } from "tisty-api";
import { call } from "../../sdk/bridge.ts";
import type { AgentHook } from "../core/tree.ts";

export type EntryTurn = TistyMethods["agents.setHookEntry"]["args"]["do"];
export type Side = "file" | "tisty";

export const agentsState = () => call("agents.check", {});
export const agentRows = async () => (await call("agents.list", {})).items;
export const agentDoc = (id: string) => call("agents.get", { id });
export const meters = () => call("agents.getMeters", {});
export const diffOf = (id: string, path: string) => call("agents.getDiff", { id, path });
export const planOf = async (name: string, to: AgentWhom, from: AgentWhom) =>
  (await call("agents.planSkill", { name, from, to })).items;
export const fileOf = async (id: string, path: string, copy?: number) =>
  (await call("agents.getCopy", copy === undefined ? { id, path } : { id, path, copy })).body.text;

export const hooksHeld = async (): Promise<readonly AgentHook[]> => {
  const { items } = await call("agents.listHooks", { kind: "tisty" });
  return items.filter((one): one is AgentHook => "id" in one);
};
export const hookOf = (id: string, distro?: string) =>
  call("agents.getHook", distro ? { id, distro } : { id });

// Tisty takes what asks the person only within a second of their click: nothing is awaited before these.
export const createSkill = (everyone: boolean) => call("agents.createSkill", { everyone });
export const createHook = () => call("agents.createHook", { kind: "new" });
export const createRule = (to: string) => call("agents.createRule", { to });
export const copyRule = (id: string, to: string) => call("agents.copyRule", { id, to });
export const moveSkill = (id: string, to: AgentWhom) => call("agents.moveSkill", { id, to });
export const setHere = (id: string, here: boolean) => call("agents.setHere", { id, here });
export const addLead = () => call("agents.addLead", {});
export const keep = (id: string, path: string, side: Side) =>
  call("agents.keep", { id, path, keep: side });
export const putBack = (id: string, path: string, copy: number) =>
  call("agents.keep", { id, path, keep: "copy", copy });
export const setHook = (id: string, on: boolean, distro?: string) =>
  call("agents.setHook", distro ? { id, on, distro } : { id, on });
export const runHook = (id: string, distro?: string) =>
  call("agents.runHook", distro ? { id, distro } : { id });
export const setHookEntry = (id: string, { agent, path }: HookEntry, what: EntryTurn) =>
  call("agents.setHookEntry", { id, agent, path, do: what });
