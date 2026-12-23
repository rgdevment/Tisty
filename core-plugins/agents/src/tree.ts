import type { AgentHook, AgentsState, DocCard } from "tisty-api";
import { hello } from "./bridge";
import { callInLine } from "./line";
import { TREE_SHOW } from "./provisional";
import { type SeenHook, treeOf } from "./rows";
import { agentRows, agentsState, docsIn, foldersHeld, hookOf, hooksHeld, meters } from "./tisty";

const TREE = "agents";
const BETWEEN_MS = 300;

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

const docsUnder = async ({ folder }: AgentsState): Promise<readonly DocCard[]> => {
  const docs = folder ? await docsIn(folder) : [];
  return docs.filter((one) => !one.archived && !one.pageOf);
};

const show = async (): Promise<void> => {
  const granted = (await hello()).permissions;
  const runs = granted.includes("ui.commands");
  const [state, rows, hooks, folders] = await Promise.all([
    agentsState(),
    agentRows(),
    granted.includes("agents.hooks") ? hooksHeld().then(seen) : [],
    foldersHeld(),
  ]);
  const writes = runs && granted.includes("agents.write");
  const makes = {
    rules: writes,
    skills: writes,
    hooks: runs && granted.includes("agents.hooks"),
  };
  const docs = await docsUnder(state);
  await callInLine(TREE_SHOW, {
    tree: TREE,
    rows: treeOf({ state, rows, hooks, folders, docs, home: state.home, makes }),
  });
};

let running = false;
let again = false;

export const showTree = async (): Promise<void> => {
  again = true;
  if (running) return;
  running = true;
  while (again) {
    again = false;
    await show().catch(() => undefined);
    await new Promise((done) => setTimeout(done, BETWEEN_MS));
  }
  running = false;
};
