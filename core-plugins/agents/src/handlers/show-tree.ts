import { hello } from "../../sdk/bridge.ts";
import { oneAtATime } from "../../sdk/line.ts";
import { drawTree, readSidebar } from "../api/sidebar.ts";
import { wordsIn } from "../words/index.ts";

const BETWEEN_MS = 300;

async function show(): Promise<void> {
  const { permissions } = await hello;
  const makesHooks = permissions.includes("agents.hooks");
  const runs = permissions.includes("ui.commands");
  const writes = runs && permissions.includes("agents.write");
  const read = await readSidebar(makesHooks);
  await drawTree({
    ...read,
    makes: { rules: writes, skills: writes, hooks: runs && makesHooks },
    forAll: wordsIn(document.documentElement.lang).t("agentForAll"),
  });
}

/** Tells the sidebar its rows, once for all that is asked while it is being told. */
export const showTree = oneAtATime(async () => {
  try {
    await show();
  } finally {
    await new Promise((done) => setTimeout(done, BETWEEN_MS));
  }
});
