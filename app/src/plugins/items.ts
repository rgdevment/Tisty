import { useSyncExternalStore } from "react";
import type { PluginView } from "tisty-api";
import type { OpenPlugin } from "../api/pluginOpened";
import { type ItemNow, pluginItems, pluginItemsForget } from "../api/plugins";
import { type Shown, viewsOf } from "./host";

type Items = ReadonlyMap<string, ItemNow>;

const NONE: Items = new Map();
const keyOf = (plugin: string, kind: ItemNow["kind"], id: string) => `${plugin}:${kind}:${id}`;

let items = NONE;
let asked = 0;
const listeners = new Set<() => void>();

// Rust holds what each plugin changed of its own entries; only the last answer asked for counts.
export async function readItems(): Promise<void> {
  asked += 1;
  const mine = asked;
  const said = await pluginItems().catch(() => null);
  if (mine !== asked || !Array.isArray(said)) return;
  items = new Map(said.map((one) => [keyOf(one.plugin, one.kind, one.id), one]));
  for (const one of listeners) one();
}

// A page that starts again takes its entries as declared, so what the one before it changed goes first.
export const forgetItems = (plugin: string): Promise<void> =>
  pluginItemsForget(plugin)
    .catch(() => undefined)
    .then(readItems);

export const itemOf = (
  plugin: string,
  kind: ItemNow["kind"],
  id: string,
  all: Items = items,
): ItemNow | undefined => all.get(keyOf(plugin, kind, id));

export const useItems = (): Items =>
  useSyncExternalStore(
    (changed) => {
      listeners.add(changed);
      return () => listeners.delete(changed);
    },
    () => items,
  );

export const shownViewsOf = (
  plugins: readonly OpenPlugin[],
  all: Items = items,
): Shown<PluginView>[] =>
  viewsOf(plugins).filter(({ plugin, item }) => !itemOf(plugin.id, "view", item.id, all)?.hidden);

const MOST_SHOWN = 999;

export const countSaid = (count: number | undefined): string | undefined => {
  if (!count) return undefined;
  return count > MOST_SHOWN ? `${MOST_SHOWN}+` : String(count);
};
