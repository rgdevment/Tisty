import assert from "node:assert/strict";
import { describe, it } from "node:test";
import type { Frame } from "playwright-core";
import {
  asked,
  becomes,
  card,
  count,
  DOC,
  doc,
  factOf,
  focused,
  offered,
  place,
  sent,
  skillDoc,
} from "../agents.ts";

const PATH = "{home}/.claude/CLAUDE.md";
const copies = [
  { copy: 1, bytes: 10, pinned: true },
  { copy: 2, bytes: 20, pinned: false },
  { copy: 3, bytes: 30, pinned: false },
];
const kept = () => ({ shown: doc({ places: [place({ copies })] }) });
const items = (frame: Frame) => frame.locator("li").allTextContents();
const inRow = (frame: Frame, at: number, name: string) =>
  frame.locator("li").nth(at).getByRole("button", { name, exact: true });

describe("the kept copies of a file", () => {
  it("are listed newest first and the original last, once asked for", async (t) => {
    const { frame, press } = await card(t, kept());
    assert.deepEqual(await items(frame), []);
    await press("See");
    assert.deepEqual(await items(frame), [
      "copy #3 · 30 BSeePut back in the file",
      "copy #2 · 20 BSeePut back in the file",
      "the original, before Tisty · 10 B · never expiresSeePut back in the file",
    ]);
  });

  it("reads one and puts it back over the file", async (t) => {
    const { mine, frame, press } = await card(t, kept());
    await press("See");
    await inRow(frame, 1, "See").click();
    await becomes(() => sent(mine, "agents.getCopy"), [{ id: DOC, path: PATH, copy: 2 }]);
    await becomes(() => frame.locator("li pre").allTextContents(), ["the whole file"]);
    await inRow(frame, 1, "See").click();
    await becomes(() => count(frame, "li pre"), 0);
    await inRow(frame, 2, "Put back in the file").click();
    await becomes(
      () => asked(mine),
      [{ method: "agents.keep", args: { id: DOC, path: PATH, keep: "copy", copy: 1 } }],
    );
  });

  it("are also seen from the folder of a skill", async (t) => {
    const shown = skillDoc({ places: [place({ copies, folder: "{home}/.claude/skills" })] });
    const { frame, press } = await card(t, { shown });
    await press("See");
    assert.equal((await items(frame)).length, 3);
  });

  for (const [what, over, locked] of [
    ["a memory", { kind: "memory" }, false],
    ["a locked document", {}, true],
  ] as const)
    it(`are read and never put back on ${what}`, async (t) => {
      const shown = doc({ ...over, places: [place({ copies })] });
      const { frame, press } = await card(t, { shown }, { locked });
      await press("See");
      assert.equal((await items(frame)).length, 3);
      assert.equal(await offered(frame, "Put back in the file"), false);
    });

  it("are not offered without the permission to read them", async (t) => {
    const { frame } = await card(t, kept(), { without: ["agents.resolve", "agents.hooks"] });
    assert.ok((await factOf(frame, "File copies"))?.includes("3 on this computer"));
    assert.equal(await offered(frame, "See"), false);
    assert.equal(await offered(frame, "Put back in the file"), false);
  });

  it("fold with Escape, and the focus goes back to «See»", async (t) => {
    const { frame, press, shut } = await card(t, kept());
    await press("See");
    await shut();
    assert.deepEqual(await items(frame), []);
    assert.equal(await focused(frame), "See");
  });
});
