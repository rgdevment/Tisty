import assert from "node:assert/strict";
import { describe, it } from "node:test";
import { asked, becomes, card, DOC, doc, factOf, onScreen, place, says, sent } from "../agents.ts";

describe("a rule", () => {
  it("says who reads it, its path, size, copies and format", async (t) => {
    const copies = [
      { copy: 1, bytes: 1, pinned: false },
      { copy: 2, bytes: 1, pinned: false },
    ];
    const shown = doc({ places: [place({ readers: ["Claude Code", "Codex"], copies })] });
    const { mine, frame, press } = await card(t, { shown });
    assert.equal(await factOf(frame, "Read by"), "Claude Code, Codex");
    assert.ok((await factOf(frame, "Written to"))?.includes(onScreen("~/.claude/CLAUDE.md")));
    assert.equal(await factOf(frame, "Size"), "1.5 kB");
    assert.equal(await factOf(frame, "File copies"), "2 on this computer · See");
    assert.equal(await factOf(frame, "Format"), "Markdown · LF");
    await press("Copy the path");
    assert.deepEqual(sent(mine, "card.copyPath"), [
      { kind: "agent-place", path: "{home}/.claude/CLAUDE.md" },
    ]);
    assert.deepEqual(sent(mine, "ui.copy"), []);
  });

  for (const [bytes, said, tone] of [
    [29 * 1024, "29.7 kB · close to the 32 KiB Codex reads", "amber"],
    [40_000, "40.0 kB · past the 32 KiB Codex reads: it leaves the rest unread", "red"],
  ] as const)
    it(`warns that Codex reads so much of ${bytes} bytes`, async (t) => {
      const shown = doc({ places: [place({ agent: "codex", name: "Codex", bytes })] });
      const { frame } = await card(t, { shown });
      assert.equal(await factOf(frame, "Size"), said);
      assert.equal(await frame.locator(`dd .${tone}`).first().textContent(), said);
    });

  it("is copied into another assistant's rule", async (t) => {
    const { mine, frame, press } = await card(t, { shown: doc({ copyTo: ["codex"] }) });
    await press("Copy to Codex's rule");
    assert.deepEqual(asked(mine), [{ method: "agents.copyRule", args: { id: DOC, to: "codex" } }]);
    await says(frame, "Added to Codex's rule, as an edit of yours.");
  });
});

describe("a line a rule is read through", () => {
  it("is put back", async (t) => {
    const shown = doc({ places: [place({ state: { kind: "unled" }, name: "Gemini" })] });
    const { mine, press } = await card(t, { shown });
    await press("Put the line back");
    await becomes(() => asked(mine), [{ method: "agents.addLead", args: {} }]);
  });
});
