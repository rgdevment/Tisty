import type { OpenPlugin } from "../api/pluginOpened";
import { isTistys } from "./homes";

// So many noes in a row say it all: past them the plugin asks for nothing more until Tisty opens again.
export const NOES_IN_A_ROW = 3;

// The very change or script the person said no to is not asked for again; one that differs may be.
const declined = new Set<string>();
const inARow = new Map<string, number>();
const keyOf = ({ id }: OpenPlugin, print: string) => `${id} ${print}`;

export const forgetNoes = () => {
  declined.clear();
  inARow.clear();
};

// One of Tisty's own asks only where the person pressed a button Tisty made, which has to answer each time.
const holds = (plugin: OpenPlugin) => !isTistys(plugin);

export const saidEnough = (plugin: OpenPlugin) =>
  holds(plugin) && (inARow.get(plugin.id) ?? 0) >= NOES_IN_A_ROW;
export const saidNoTo = (plugin: OpenPlugin, print: string) =>
  holds(plugin) && declined.has(keyOf(plugin, print));
export const saidYes = ({ id }: OpenPlugin) => void inARow.delete(id);

export const turnedDown = (plugin: OpenPlugin, print: string) =>
  void declined.add(keyOf(plugin, print));

// `again` when the person did want it, and it could not be done: the same may then be asked for once more.
export function saidNo(plugin: OpenPlugin, print: string | readonly string[], again = false) {
  if (!again) for (const one of [print].flat()) turnedDown(plugin, one);
  inARow.set(plugin.id, (inARow.get(plugin.id) ?? 0) + 1);
}
