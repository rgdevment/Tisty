import { hello, onAsked, onCommands } from "../sdk/bridge.ts";
import { newHook, newRule, newSkill, newSkillHere } from "./handlers/create.ts";
import { showTree } from "./handlers/show-tree.ts";

onCommands({
  "rule-new": newRule,
  "skill-new": newSkill,
  "skill-new-here": newSkillHere,
  "hook-new": newHook,
});

onAsked("events.changed", ({ kind }) => {
  if (kind === "docs" || kind === "sync") showTree();
});
onAsked("look.changed", showTree);

void hello.then(showTree);
