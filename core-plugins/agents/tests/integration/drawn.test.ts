import assert from "node:assert/strict";
import { describe, it } from "node:test";
import type { AgentDoc } from "tisty-api";
import {
  card,
  count,
  doc,
  factOf,
  offered,
  outside,
  skillBody,
  skillDoc,
  text,
} from "../agents.ts";

const rival = { title: "Other", of: { kind: "everyone" as const } };
const TISTYS = ["Apply here", "Not on this computer", "Use «Style» from this computer"];

describe("what Tisty draws itself", () => {
  const rules: readonly (readonly [string, Partial<AgentDoc>])[] = [
    ["waits here", { here: "waiting" }],
    ["has rivals", { here: "contested", rivals: [rival] }],
    ["was declined", { here: "declined" }],
  ];
  for (const [how, over] of rules)
    it(`is not drawn by the card on a rule that ${how}`, async (t) => {
      const { frame } = await card(t, { shown: doc({ ...over, places: [] }) });
      assert.equal(await count(frame, "[role=status]"), 0);
      for (const name of TISTYS) assert.equal(await offered(frame, name), false, name);
      assert.doesNotMatch(
        await text(frame),
        /Apply it to the agents|You chose not to apply|rules here/,
      );
    });

  it("says nothing of memory, nowhere, the folder off, a locked act or a rule's name", async (t) => {
    const shown = doc({ kind: "memory", name: "Bad Name.md", folderOff: true, places: [] });
    const { frame, world, open, tell } = await card(t, { shown });
    const memory = await text(frame);
    world.shown = doc({ name: "Bad Name.md", places: [outside()] });
    const locked = await open();
    await tell({ locked: true }, locked);
    for (const said of [memory, await text(locked)])
      assert.doesNotMatch(
        said,
        /agent writes this file itself|rules for this agent go|No agent on this computer reads|does not sync with your agents|locked or archived|lowercase letters/,
      );
  });

  it("has no row for the header of a skill", async (t) => {
    const { frame } = await card(t, { shown: skillDoc(), body: skillBody() });
    assert.equal(await factOf(frame, "Header"), null);
  });
});
