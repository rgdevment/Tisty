import { call, onCommand } from "./bridge.ts";
import { openOf } from "./open.ts";
import { everyTask } from "./tasks.ts";
import { wordsOf } from "./words.ts";

// This page is never shown: it runs behind the window and hears the commands of the manifest.
onCommand(async ({ command }) => {
  if (command !== "add-review") throw new Error(`no command called ${command}`);
  const open = openOf(await everyTask());
  const words = wordsOf(document.documentElement.lang);
  await call("tasks.create", { title: words.review(open.length) });
});
