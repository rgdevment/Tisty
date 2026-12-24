import assert from "node:assert/strict";
import { test } from "node:test";
import type { Frame } from "playwright-core";
import { refuses, tisty } from "../../sdk/simulated.mjs";
import { wordsIn } from "../../src/words/index.ts";
import { asked, eventually, reasonOf, saidOf, sheet, written } from "../diary.ts";

const words = wordsIn("en");
const errorsOf = (frame: Frame) => {
  const errors: string[] = [];
  frame.page().on("pageerror", (error) => errors.push(String(error)));
  return errors;
};
const busyTimes = (times: number) => {
  let left = times;
  return () => (left-- > 0 ? refuses("busy")() : written());
};
const outcomes = (mine: Parameters<typeof asked>[0]) =>
  asked(mine, "docs.addEntry").map(({ refused }) => refused);

for (const why of ["behind", "unfit", "timeout"] as const) {
  test(`an entry refused as ${why} is told in Tisty's own words`, async (t) => {
    const { text, send, trouble } = await sheet(t, { answers: { "docs.addEntry": refuses(why) } });
    await text.fill("It rained");
    await send.click();
    await trouble.waitFor();
    assert.equal(await trouble.textContent(), saidOf(why));
    assert.equal(await text.inputValue(), "It rained");
  });
}

test("an entry that failed for no reason to tell is still there, and the box says so", async (t) => {
  const { text, send, trouble } = await sheet(t, {
    answers: { "docs.addEntry": refuses("failed") },
  });
  await text.fill("It rained");
  await send.click();
  await trouble.waitFor();
  assert.equal(await trouble.textContent(), words.lost);
  assert.equal(await text.inputValue(), "It rained");
});

test("an entry the person did not let it write stays in the box, which says why", async (t) => {
  const { mine, text, send, trouble, frame } = await sheet(t, { without: ["docs.write"] });
  const errors = errorsOf(frame);
  await text.fill("It rained");
  await send.click();

  await trouble.waitFor();
  assert.equal(await trouble.textContent(), saidOf("denied"));
  assert.equal(await text.inputValue(), "It rained");
  assert.deepEqual(outcomes(mine), ["denied"]);
  assert.deepEqual(errors, []);
});

test("an entry is kept and nothing breaks when Tisty will not open today's page", async (t) => {
  const { mine, frame, text, send, trouble } = await sheet(t, {
    without: ["ui.open"],
    answers: { "docs.addEntry": written("today") },
  });
  const errors = errorsOf(frame);
  await text.fill("It rained");
  await send.click();
  await frame.locator("textarea:placeholder-shown").waitFor();
  await eventually(() => asked(mine, "ui.open")[0]?.refused === "denied", "the page is asked for");
  await frame.waitForTimeout(100);

  assert.deepEqual(outcomes(mine), [null]);
  assert.equal(await trouble.isHidden(), true);
  assert.deepEqual(errors, []);
});

test("an entry is kept and nothing breaks when Tisty will not make the page taller", async (t) => {
  const { mine, frame, text, send, trouble } = await sheet(t, {
    without: ["ui.sheets-others"],
  });
  const errors = errorsOf(frame);
  await text.fill("It rained\nall day\nlong");
  await send.click();
  await frame.locator("textarea:placeholder-shown").waitFor();
  await eventually(
    () => asked(mine, "sheet.resize")[0]?.refused === "denied",
    "its height is asked for",
  );
  await frame.waitForTimeout(100);

  assert.deepEqual(outcomes(mine), [null]);
  assert.equal(await trouble.isHidden(), true);
  assert.deepEqual(errors, []);
});

test("an entry Tisty was busy for is kept once when the person sends it again", async (t) => {
  const { mine, frame, text, send, trouble } = await sheet(t, {
    answers: { "docs.addEntry": busyTimes(1) },
  });
  await text.fill("It rained");
  await send.click();
  await trouble.waitFor();
  await send.click();
  await frame.locator("textarea:placeholder-shown").waitFor();

  assert.deepEqual(outcomes(mine), ["busy", null]);
  assert.equal(await trouble.isHidden(), true);
});

test("while Tisty stays busy the box says so and keeps the words", async (t) => {
  const { mine, text, send, trouble } = await sheet(t, {
    answers: { "docs.addEntry": refuses("busy") },
  });
  await text.fill("It rained");
  await send.click();

  await trouble.waitFor();
  assert.equal(await trouble.textContent(), words.reasons.busy);
  assert.equal(await text.inputValue(), "It rained");
  assert.deepEqual(outcomes(mine), ["busy"]);
});

test("a capture made while Tisty stays busy says so", async (t) => {
  const mine = await tisty(t, { answers: { "docs.addEntry": refuses("busy") } });
  const page = await mine.open("index.html");

  const said = await mine.ask(page, "capture.keep", { capture: "day", text: "It rained" });

  assert.equal(said.refused?.message, "unfit");
  assert.equal(reasonOf(said), words.reasons.busy);
  assert.deepEqual(outcomes(mine), ["busy"]);
});

test("a capture too long for Tisty to read says so, and Tisty is never asked", async (t) => {
  const mine = await tisty(t);
  const page = await mine.open("index.html");

  const said = await mine.ask(page, "capture.keep", {
    capture: "day",
    text: "a".repeat(1_000_000),
  });

  assert.equal(said.refused?.message, "unfit");
  assert.equal(reasonOf(said), words.reasons["too-big"]);
  assert.deepEqual(mine.calls, []);
});
