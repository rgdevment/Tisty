import assert from "node:assert/strict";
import { describe, it } from "node:test";
import type { AgentLine } from "tisty-api";
import {
  asked,
  becomes,
  card,
  changed,
  count,
  DOC,
  doc,
  offered,
  onScreen,
  outside,
  place,
  says,
  sent,
  text,
} from "../agents.ts";

const PATH = "{home}/.claude/CLAUDE.md";
const both = (shared = 1) => outside({ state: { kind: "both" }, shared });
const edited = () => ({ shown: doc({ places: [outside()] }), lines: changed });
const LONG = "too long to show every line";
const CUT = "Only the first 2,000 lines are compared.";

describe("a file changed outside Tisty", () => {
  it("says how many lines differ, compares them and shows the whole file", async (t) => {
    const { mine, frame, press } = await card(t, edited());
    assert.deepEqual(sent(mine, "agents.getDiff"), [{ id: DOC, path: PATH }]);
    await says(frame, `${onScreen("~/.claude/CLAUDE.md")} no longer says what this document says.`);
    assert.equal((await text(frame)).includes("{home}"), false);
    await says(frame, "Lines that differ: 2");
    assert.equal(await count(frame, "pre"), 0);
    await press("See the file");
    assert.ok((await frame.locator("pre").textContent())?.includes("+ three"));
    await press("The whole file");
    assert.deepEqual(sent(mine, "agents.getCopy"), [{ id: DOC, path: PATH }]);
    await becomes(() => frame.locator("pre").textContent(), "the whole file");
  });

  it("says which other copies bringing it in reaches, and which wait", async (t) => {
    const copy = (name: string, kind: "synced" | "outside") =>
      outside({
        name,
        path: `{home}/${name}`,
        state: kind === "synced" ? { kind } : { kind, mine: true, gone: false },
      });
    const places = [outside(), copy("Codex", "synced"), copy("Copilot", "outside")];
    const { frame } = await card(t, { shown: doc({ places }), lines: changed });
    await says(frame, "Tisty then writes it to the other copies too: Codex.");
    await says(frame, "Copilot also changed outside: it stays as it is until you choose.");
  });

  it("goes on showing the whole file when how it differs arrives after it", async (t) => {
    let arrive = () => {};
    const pending = new Promise<{ items: AgentLine[]; more: boolean }>((done) => {
      arrive = () => done({ items: [...changed], more: false });
    });
    const answers = { "agents.getDiff": () => pending };
    const { frame, press } = await card(t, edited(), { answers });
    await press("See the file");
    await press("The whole file");
    await becomes(() => frame.locator("pre").textContent(), "the whole file");
    assert.equal((await text(frame)).includes("Lines that differ"), false);
    arrive();
    await says(frame, "Lines that differ: 2");
    assert.equal(await frame.locator("pre").textContent(), "the whole file");
  });

  for (const [name, side] of [
    ["Bring the change in", "file"],
    ["Overwrite with Tisty", "tisty"],
  ] as const)
    it(`keeps a side with «${name}»`, async (t) => {
      const { mine, press } = await card(t, edited());
      await press(name);
      assert.deepEqual(asked(mine), [
        { method: "agents.keep", args: { id: DOC, path: PATH, keep: side } },
      ]);
    });

  it("keeps the file's version of one changed on both sides only when it holds one document", async (t) => {
    const { mine, press } = await card(t, { shown: doc({ places: [both()] }), lines: changed });
    await press("Keep the file's version");
    assert.equal(asked(mine)[0]?.args.keep, "file");
  });

  for (const [how, over] of [
    ["goes to every assistant", { level: "global", places: [outside()] }],
    [
      "is written in two places",
      { level: "claude", places: [outside(), place({ path: "{home}/b.md" })] },
    ],
  ] as const)
    it(`does not bring in a long file when its document ${how}`, async (t) => {
      const shown = doc({ level: over.level, places: [...over.places] });
      const { frame } = await card(t, { shown, lines: changed, more: true });
      await says(frame, LONG);
      await says(frame, "Lines that differ: 2");
      assert.equal(await offered(frame, "Bring the change in"), false);
      assert.equal(await offered(frame, "Overwrite with Tisty"), true);
    });

  it("brings in a long file when its document is written in one place only", async (t) => {
    const shown = doc({ level: "claude", places: [outside()] });
    const { mine, frame, press } = await card(t, { shown, lines: changed, more: true });
    await says(frame, CUT);
    assert.ok(!(await text(frame)).includes(LONG));
    await press("Bring the change in");
    assert.equal(asked(mine)[0]?.method, "agents.keep");
    assert.equal(asked(mine)[0]?.args.keep, "file");
  });

  it("says only that the comparison is cut where nothing could be brought in", async (t) => {
    const { frame } = await card(t, {
      shown: doc({ places: [both(2)] }),
      lines: changed,
      more: true,
    });
    await says(frame, CUT);
    assert.ok(!(await text(frame)).includes(LONG));
  });

  it("offers no «keep the file» when the file holds more than one document", async (t) => {
    const { frame } = await card(t, { shown: doc({ places: [both(2)] }), lines: changed });
    assert.equal(await offered(frame, "Overwrite with Tisty"), true);
    assert.equal(await offered(frame, "Keep the file's version"), false);
  });
});
