import assert from "node:assert/strict";
import { test } from "node:test";
import { refuses, tisty } from "../../sdk/simulated.mjs";
import { wordsIn } from "../../src/words/index.ts";
import { asked, reasonOf, saidOf, written } from "../diary.ts";

const captured = { capture: "day", text: "Llovió" };

test("what was captured is added to today", async (t) => {
  const mine = await tisty(t, { answers: { "docs.addEntry": written() } });
  const page = await mine.open("index.html");

  const said = await mine.ask(page, "capture.keep", captured);

  assert.deepEqual(said, { ok: true, value: null, refused: null });
  assert.deepEqual(mine.calls, [
    { method: "docs.addEntry", args: { kind: "diary", text: "Llovió" }, refused: null },
  ]);
});

test("a capture that was not kept says why, in the person's language", async (t) => {
  const mine = await tisty(t, { language: "es", answers: { "docs.addEntry": refuses("locked") } });
  const page = await mine.open("index.html");

  const said = await mine.ask(page, "capture.keep", captured);

  assert.equal(said.ok, false);
  assert.equal(said.refused?.message, "unfit");
  assert.equal(reasonOf(said), saidOf("locked"));
  assert.equal(asked(mine, "docs.addEntry").length, 1);
});

for (const [what, why, text, told] of [
  ["a short capture", "invalid", "Llovió", wordsIn("en").lost],
  ["a capture past what a day takes", "invalid", "x".repeat(200_001), wordsIn("en").tooLong],
  ["a capture past what a day takes", "too-big", "x".repeat(200_001), wordsIn("en").tooLong],
] as const)
  test(`${what} that Tisty calls ${why} says why it was not kept`, async (t) => {
    const mine = await tisty(t, { answers: { "docs.addEntry": refuses(why) } });
    const page = await mine.open("index.html");

    const said = await mine.ask(page, "capture.keep", { capture: "day", text });

    assert.equal(said.refused?.message, "unfit");
    assert.equal(reasonOf(said), told);
  });
