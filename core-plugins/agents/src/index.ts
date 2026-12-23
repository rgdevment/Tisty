import type { EventsChangedArgs, Look } from "tisty-api";
import { hear, hello } from "./bridge";
import { adopt } from "./locales";
import type { CommandRun } from "./provisional";
import { createHook, createRule, createSkill, open } from "./tisty";
import { showTree } from "./tree";

const run: Readonly<Record<string, (choice: string | null) => Promise<string | null>>> = {
  "rule-new": async (to) => (await createRule(to ?? "global")).id,
  "skill-new": async () => (await createSkill(true)).id,
  "skill-new-here": async () => (await createSkill(false)).id,
  "hook-new": async () => (await createHook()).id,
};

hear<CommandRun>("command.run", async ({ command, choice }) => {
  const made = await run[command]?.(choice ?? null);
  if (made) await open(made);
  void showTree();
});

hear<EventsChangedArgs>("events.changed", ({ kind }) => {
  if (kind === "docs" || kind === "sync") void showTree();
});

hear<Look>("look.changed", ({ language }) => {
  adopt(language);
  void showTree();
});

void hello().then(({ look }) => {
  adopt(look.language);
  return showTree();
});
