import assert from "node:assert/strict";
import { describe, it } from "node:test";
import type { HookLook } from "tisty-api";
import { refuses } from "../../sdk/simulated.mjs";
import {
  answersOf,
  asked,
  becomes,
  card,
  count,
  DOC,
  hookDoc,
  hookLook,
  offered,
  says,
  text,
  type World,
} from "../agents.ts";

const PATH = "{home}/.claude/settings.json";
type State = HookLook["originals"][number]["state"];
const from = (state: State) =>
  hookLook({ state: "registered", originals: [{ agent: "claude-code", path: PATH, state }] });
const entry = (what: string) => ({
  method: "agents.setHookEntry",
  args: { id: DOC, agent: "claude-code", path: PATH, do: what },
});

describe("the entry a hook came from", () => {
  for (const [state, label, what] of [
    ["offer", "Take out Claude Code's entry", "take"],
    ["taken", "Put it back", "return"],
    ["left-out", "Yes, put it back", "return"],
    ["left-out", "No, leave it without this script", "forget"],
  ] as const)
    it(`in «${state}» offers «${label}»`, async (t) => {
      const { mine, press } = await card(t, { shown: hookDoc(), hooked: from(state) });
      await press(label);
      assert.deepEqual(asked(mine), [entry(what)]);
    });

  it("shows it is out after the yes, though Tisty was busy when it was read again", async (t) => {
    const reading = { busy: 0 };
    const busily = (world: World) => {
      const base = answersOf(world);
      const unlessBusy =
        <T>(read: () => T) =>
        () => {
          if (reading.busy === 0) return read();
          reading.busy -= 1;
          return refuses("busy")();
        };
      return {
        "agents.get": unlessBusy(() => world.shown),
        "docs.get": unlessBusy(base["docs.get"] as () => never),
        "agents.getMeters": unlessBusy(() => world.meters),
        "agents.getHook": unlessBusy(() => world.hooked),
      };
    };
    const shown = hookDoc();
    const { mine, frame, world, press } = await card(
      t,
      { shown, hooked: from("offer") },
      { answers: busily },
    );
    world.hooked = from("taken");
    reading.busy = 6;
    await press("Take out Claude Code's entry");
    await becomes(() => offered(frame, "Put it back"), true);

    assert.equal(reading.busy, 0);
    assert.ok(mine.calls.filter((one) => one.refused === "busy").length === 6);
    assert.equal(await count(frame, "[role=alert]"), 0);
  });

  it("is only told when Tisty leaves it alone, and offered on a locked hook", async (t) => {
    const OFFERS = /entry|put it back|leave it without/i;
    const { frame, world, open, tell } = await card(t, {
      shown: hookDoc(),
      hooked: from("speaks"),
    });
    const buttons = async (on: typeof frame) =>
      (await on.locator("button").allTextContents()).filter((one) => OFFERS.test(one));
    assert.deepEqual(await buttons(frame), []);
    world.hooked = from("offer");
    const locked = await open();
    await tell({ locked: true }, locked);
    await says(locked, `Claude Code still has this script in ~/.claude/settings.json`);
    assert.ok((await text(locked)).includes("so it runs twice"));
    assert.deepEqual(await buttons(locked), ["Take out Claude Code's entry"]);
  });
});
