import type { DocCard } from "tisty-api";
import { call } from "../../sdk/bridge.ts";
import type { AgentHook, Seen, SeenHook } from "../core/tree.ts";
import { treeOf } from "../core/tree.ts";
import { agentRows, agentsState, hookOf, hooksHeld, meters } from "./agents.ts";
import { docsIn, foldersHeld } from "./docs.ts";

const TREE = "agents";

const seen = async (hooks: readonly AgentHook[]): Promise<SeenHook[]> => {
  const all = hooks.length > 0 ? await meters().catch(() => null) : null;
  return Promise.all(
    hooks.map(async (hook) => ({
      hook,
      look: await hookOf(hook.id).catch(() => null),
      meter: all?.hooks.find((one) => one.doc === hook.id),
    })),
  );
};

const docsUnder = async (folder: string | null): Promise<readonly DocCard[]> => {
  const docs = folder ? await docsIn(folder) : [];
  return docs.filter((one) => !one.archived && !one.pageOf);
};

/** All the sidebar says; the hooks only when the person lets it read them. */
export async function readSidebar(
  readsHooks: boolean,
): Promise<Pick<Seen, "state" | "rows" | "hooks" | "folders" | "docs" | "home">> {
  const [state, rows, hooks, folders] = await Promise.all([
    agentsState(),
    agentRows(),
    readsHooks ? hooksHeld().then(seen) : [],
    foldersHeld(),
  ]);
  const docs = await docsUnder(state.folder);
  return { state, rows, hooks, folders, docs, home: state.home };
}

export const drawTree = (all: Seen) => call("tree.show", { tree: TREE, rows: treeOf(all) });
