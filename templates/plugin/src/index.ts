import { call, onCommand } from "./bridge.ts";
import { openOf } from "./open.ts";
import { everyTask } from "./tasks.ts";
import { wordsOf } from "./words.ts";

onCommand(async ({ command }) => {
  if (command !== "add-review") throw new Error(`no command called ${command}`);
  const open = openOf(await everyTask());
  const words = wordsOf(document.documentElement.lang);
  await call("tasks.create", { title: words.review(open.length) });
});
