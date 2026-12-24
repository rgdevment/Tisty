import type { ListOfKey } from "tisty-api";
import type { OpenPlugin } from "../api/pluginOpened";
import { pluginCall } from "../api/plugins";
import { BRAIN_PLUGIN } from "./host";

const LEFT: Readonly<Record<string, string>> = {
  "tisty.brainstyTravellers": "off",
  "tisty.brainstySpin": "off",
  "tisty.brainstyAgents": "shown",
  "tisty.brainstyLegend": "open",
};
const CARRIED = "tisty.brainstyCarried";
const STORE = "store.own";

let carrying: Promise<boolean> | null = null;

async function carry(): Promise<boolean> {
  const left = Object.entries(LEFT).filter(([key, value]) => localStorage.getItem(key) === value);
  if (left.length > 0) {
    const { items } = (await pluginCall(BRAIN_PLUGIN, "store.list", {})) as ListOfKey;
    for (const [key, value] of left)
      if (!items.includes(key)) await pluginCall(BRAIN_PLUGIN, "store.set", { key, value });
  }
  localStorage.setItem(CARRIED, "yes");
  return left.length > 0;
}

async function carried(open: readonly OpenPlugin[]): Promise<boolean> {
  const brain = open.find((one) => one.id === BRAIN_PLUGIN);
  if (!brain?.granted.includes(STORE)) return false;
  try {
    if (localStorage.getItem(CARRIED)) return false;
    carrying ??= carry();
    return await carrying;
  } catch {
    return true;
  } finally {
    carrying = null;
  }
}

export async function openedWith(
  load: () => Promise<readonly OpenPlugin[]>,
): Promise<readonly OpenPlugin[]> {
  const open = await load();
  return (await carried(open)) ? load() : open;
}
