import { Refused } from "../../sdk/bridge.ts";
import { agentRows, createHook, createRule, createSkill } from "../api/agents.ts";
import { openDoc } from "../api/docs.ts";
import { showTree } from "./show-tree.ts";

async function opened(creating: Promise<{ readonly id: string | null }>): Promise<void> {
  const { id } = await creating;
  showTree();
  // It is made by now, and a command that fails has Tisty say that nothing was done.
  if (id) await openDoc(id).catch(() => undefined);
}

/** An assistant with one rules file has one rule for all computers at most: once it is there, a new one opens it. */
async function openThere(level: string, why: unknown): Promise<void> {
  if (!(why instanceof Refused) || why.why !== "unfit") throw why;
  const rows = await agentRows();
  const there = rows.find((one) => one.kind === "rule" && one.everyone && one.level === level);
  if (!there) throw why;
  await openDoc(there.id);
}

/** What each + of the sidebar makes. Tisty asks the person, and what they accept opens. */
export const newRule = ({ choice }: { readonly choice?: string | null }) => {
  const level = choice ?? "global";
  return opened(createRule(level)).catch((why: unknown) => openThere(level, why));
};
export const newSkill = () => opened(createSkill(true));
export const newSkillHere = () => opened(createSkill(false));
export const newHook = () => opened(createHook());
