import { useEffect, useMemo, useSyncExternalStore } from "react";
import type { PluginTree } from "tisty-api";
import type { OpenPlugin } from "../api/pluginOpened";
import { pluginTrees, type TreeStanding } from "../api/pluginTrees";
import { PLUGINS } from "../featureFlags";
import { fill } from "../locales";
import { offered, runCommand, useHosted } from "./host";

const NONE: readonly TreeStanding[] = [];

let standing = NONE;
let asked = 0;
const listeners = new Set<() => void>();

// Rust keeps the last tree of each plugin and judges it again at each read; only the last answer asked for counts.
export async function readTrees(): Promise<void> {
  if (!PLUGINS) return;
  asked += 1;
  const mine = asked;
  const said = await pluginTrees().catch(() => null);
  if (mine !== asked || !Array.isArray(said)) return;
  if (said.length === 0 && standing.length === 0) return;
  standing = said.length > 0 ? said : NONE;
  for (const one of listeners) one();
}

const useStanding = (): readonly TreeStanding[] =>
  useSyncExternalStore(
    (changed) => {
      listeners.add(changed);
      return () => listeners.delete(changed);
    },
    () => standing,
  );

export interface TreeShown {
  readonly plugin: OpenPlugin;
  readonly tree: PluginTree;
  readonly rows: TreeStanding["rows"];
  readonly unsure: ReadonlySet<string>;
}

/** The rows a plugin put in that folder of Tisty's own; without one, Tisty draws its own there. */
export function useTree(root: PluginTree["root"], papers: unknown): TreeShown | null {
  const all = useStanding();
  const { plugins } = useHosted();
  const said = all.find((one) => one.root === root);
  const held = said !== undefined;
  // What a plugin may read, and whether what it told still holds, changes with the documents.
  // biome-ignore lint/correctness/useExhaustiveDependencies: asked again for each change of the documents, not read here
  useEffect(() => {
    if (held) void readTrees();
  }, [held, papers]);
  return useMemo(() => {
    const plugin = plugins.find((one) => one.id === said?.plugin);
    const tree = plugin && offered(plugin).trees?.find((one) => one.id === said?.tree);
    return said && tree ? { plugin, tree, rows: said.rows, unsure: new Set(said.unsure) } : null;
  }, [said, plugins]);
}

export const mayAdd = ({ plugin }: TreeShown): boolean => plugin.granted.includes("ui.commands");

export const runAdd = (
  { plugin }: TreeShown,
  command: string,
  choice: string | undefined,
  failWith: (text: string) => void,
): void =>
  void runCommand(plugin.id, choice === undefined ? { command } : { command, choice }).catch(() =>
    failWith(fill("pluginNoAnswer", plugin.name)),
  );
