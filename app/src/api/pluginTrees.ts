import { invoke } from "@tauri-apps/api/core";
import type { PluginTree, TreeRow } from "tisty-api";

/** The rows a plugin last said for a folder of Tisty's own, left with what it may read now. */
export interface TreeStanding {
  readonly plugin: string;
  readonly tree: string;
  readonly root: PluginTree["root"];
  readonly rows: readonly TreeRow[];
  readonly unsure: readonly string[];
}

export const pluginTrees = (): Promise<TreeStanding[]> => invoke("plugin_trees");
