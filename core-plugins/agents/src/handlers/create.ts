import { createHook, createRule, createSkill } from "../api/agents.ts";
import { openDoc } from "../api/docs.ts";
import { showTree } from "./show-tree.ts";

async function opened(creating: Promise<{ readonly id: string | null }>): Promise<void> {
  const { id } = await creating;
  showTree();
  // It is made by now, and a command that fails has Tisty say that nothing was done.
  if (id) await openDoc(id).catch(() => undefined);
}

/** What each + of the sidebar makes. Tisty asks the person, and what they accept opens. */
export const newRule = ({ choice }: { readonly choice?: string | null }) =>
  opened(createRule(choice ?? "global"));
export const newSkill = () => opened(createSkill(true));
export const newSkillHere = () => opened(createSkill(false));
export const newHook = () => opened(createHook());
