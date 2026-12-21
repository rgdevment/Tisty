import type { LinkGroup } from "tisty-api";
import { agentsTree, folderShown, isAgentsFolder } from "./agentsSync";
import type { List } from "./api/tasks";
import type { Folded } from "./core";
import { AGENTS_HUE } from "./folders";

// What the brain paints its zones by: each folder as the window names it, then each list.
export const brainGroups = (folders: readonly Folded[], lists: readonly List[]): LinkGroup[] => {
  const agents = agentsTree(folders);
  return [
    ...folders.map((one) => ({
      ...one,
      name: folderShown(one),
      color: isAgentsFolder(one) ? AGENTS_HUE : one.color,
      agents: agents.has(one.id),
    })),
    ...lists,
  ];
};
