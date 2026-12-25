import assert from "node:assert/strict";
import { test } from "node:test";
import type { AgentDoc, AgentPlace } from "tisty-api";
import {
  asked,
  becomes,
  card,
  changed,
  count,
  DOC,
  factOf,
  hookDoc,
  hookLook,
  offered,
  onScreen,
  place,
  radio,
  says,
  skillBody,
  skillDoc,
  text,
  type World,
} from "../agents.ts";

const FOLDER = "{home}/.claude/skills";
const PATH = `${FOLDER}/tidy/SKILL.md`;
const SHARED = "{home}/.agents/skills";
const inClaude = (state: AgentPlace["state"]) => place({ path: PATH, folder: FOLDER, state });
const shared = () =>
  place({
    agent: "codex",
    name: "Codex",
    path: `${SHARED}/tidy/SKILL.md`,
    folder: SHARED,
    readers: ["Codex", "Gemini"],
  });
const pills = (on: Awaited<ReturnType<typeof card>>["frame"]) =>
  on.locator(".pill").allTextContents();

test("a file changed outside is seen, compared and overwritten, and the card says it is in sync", async (t) => {
  const edited: AgentDoc = skillDoc({
    places: [inClaude({ kind: "outside", mine: true, gone: false })],
  });
  const overwritten = (world: World) => ({
    "agents.keep": () => {
      world.shown = { ...edited, places: [inClaude({ kind: "synced" })] };
      world.lines = [];
      return { answer: "done" as const };
    },
  });
  const { mine, frame, press } = await card(
    t,
    { shown: edited, body: skillBody(), lines: changed },
    { answers: overwritten },
  );
  assert.deepEqual(await pills(frame), ["Changed outside"]);
  await says(frame, "Lines that differ: 2");
  await press("See the file");
  await says(frame, "+ three");
  await press("Overwrite with Tisty");

  assert.deepEqual(asked(mine), [
    { method: "agents.keep", args: { id: DOC, path: PATH, keep: "tisty" } },
  ]);
  await becomes(() => pills(frame), ["In sync"]);
  assert.equal(await count(frame, ".notice"), 0);
  assert.equal(await offered(frame, "Overwrite with Tisty"), false);
  assert.equal(await factOf(frame, "Syncs on this computer"), "Yes");
});

test("a skill of the shared folder is given to all and shows its new folders", async (t) => {
  const own = skillDoc({ level: "shared", places: [shared()] });
  const given = (world: World) => ({
    "agents.planSkill": () => ({
      items: [{ folder: FOLDER, readers: ["Claude Code"], change: "add" as const }],
      next: null,
    }),
    "agents.moveSkill": () => {
      world.shown = skillDoc({ places: [inClaude({ kind: "synced" }), shared()] });
      return { answer: "done" as const };
    },
  });
  const { frame, press } = await card(t, { shown: own, body: skillBody() }, { answers: given });
  const folders = () => frame.locator(".folder code").allTextContents();
  assert.deepEqual(await folders(), [onScreen("~/.agents/skills")]);

  await press("Give it to all");
  assert.equal(await radio(frame, "All your agents").isChecked(), true);
  await says(frame, "Written: a new copy");
  await press("Save");

  await becomes(folders, [onScreen("~/.claude/skills"), onScreen("~/.agents/skills")]);
  assert.ok((await factOf(frame, "For whom"))?.startsWith("All your agents"));
  assert.equal(await offered(frame, "Save"), false);
  assert.equal(await offered(frame, "Give it to all"), false);
});

test("a hook is registered, verified, tried once and taken out", async (t) => {
  const remembered = (world: World) => ({
    "agents.setHook": ({ on }: { on: boolean }) => {
      world.hooked = hookLook({ state: on ? "registered" : "waiting" });
      return { answer: "done" as const };
    },
  });
  const ran = { code: 2, error: { text: "no rm", cut: false }, tookMs: 41 };
  const { mine, frame, press } = await card(t, { shown: hookDoc(), ran }, { answers: remembered });
  const stands = () => factOf(frame, "This computer");
  assert.ok((await stands())?.includes("Register"));

  await press("Register");
  await becomes(() => offered(frame, "Take it out of the agents"), true);
  assert.equal(await offered(frame, "Register"), false);
  await press("Verify");
  await says(frame, "Claude Code · Registered, runs this Tisty");
  await press("Try it once");
  await says(frame, "It ended with 2: it stops the call · 41 ms");
  await press("Take it out of the agents");

  await becomes(() => offered(frame, "Register"), true);
  assert.equal(await offered(frame, "Take it out of the agents"), false);
  assert.ok(!(await text(frame)).includes("Take it out of the agents"));
  assert.deepEqual(
    asked(mine).map(({ method, args }) => [method, args.on]),
    [
      ["agents.setHook", true],
      ["agents.runHook", undefined],
      ["agents.setHook", false],
    ],
  );
});
