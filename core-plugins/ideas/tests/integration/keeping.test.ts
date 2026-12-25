import assert from "node:assert/strict";
import { test } from "node:test";
import type { Locator } from "playwright-core";
import { refuses } from "../../sdk/simulated.mjs";
import { wordsIn } from "../../src/words/index.ts";
import {
  args,
  asked,
  BREAD,
  eventually,
  kept,
  nap,
  opened,
  outside,
  PAUSE_MS,
  reads,
  SHOWN,
  stopped,
  TWO,
} from "../ideas.ts";

const words = wordsIn("en");
const typed = async (box: Locator, said: string) => {
  await box.press("End");
  await box.pressSequentially(said);
};
const held = (mine: Parameters<typeof args>[0]) =>
  (args(mine, "sheet.hold") as { text: string | null }[]).map((one) => one.text);

test("what is changed is held at once and written once, after a pause in the typing", async (t) => {
  const ideas = kept(TWO);
  const { mine, frame, boxes, trouble } = await opened(t, ideas);
  await boxes.nth(1).waitFor();
  const clock = await stopped(frame);
  const once = TWO.replace("Bread", "Breadb");
  const twice = TWO.replace("Bread", "Breadbc");

  await typed(boxes.nth(1), "b");
  await eventually(() => held(mine).length === 1, "it is held");
  await clock.runFor(PAUSE_MS - 1);
  await typed(boxes.nth(1), "c");
  await eventually(() => held(mine).length === 2, "it is held again");
  await reads(frame, ["Milk", "Breadbc"]);
  assert.deepEqual(held(mine), [once, twice]);
  await clock.runFor(PAUSE_MS - 1);
  await nap();
  assert.equal(asked(mine, "docs.update").length, 0);

  await clock.runFor(1);
  await eventually(() => ideas.sheet.text === twice, "it is written");
  await clock.runFor(PAUSE_MS);
  await nap();
  assert.equal(asked(mine, "docs.update").length, 1);
  assert.equal(await trouble.count(), 0);
});

test("what is changed is made again on the newest words when someone else wrote first", async (t) => {
  const ideas = kept(TWO);
  const { mine, frame, boxes } = await opened(t, ideas);
  await boxes.nth(1).waitFor();
  ideas.write(TWO.replace("Milk", "Oat milk"));
  await typed(boxes.nth(1), "b");
  await outside(frame);
  const both = TWO.replace("Milk", "Oat milk").replace("Bread", "Breadb");
  await eventually(() => ideas.sheet.text === both, "both changes are kept");
  await reads(frame, ["Oat milk", "Breadb"]);
  assert.equal(asked(mine, "docs.update")[0]?.refused, "changed");
});

test("what is changed is not made twice when it landed and nobody said so", async (t) => {
  const ideas = kept(TWO);
  let lost = false;
  const { mine, frame, boxes, trouble, changed } = await opened(t, ideas, {
    answers: {
      "docs.update": (asked) => {
        const written = ideas.answers["docs.update"](asked);
        return lost ? refuses("timeout")() : written;
      },
    },
  });
  await boxes.nth(1).waitFor();
  const clock = await stopped(frame);
  const jot = async (said: string) => {
    const before = await boxes.count();
    await frame.getByRole("button", { name: words.add }).click();
    await boxes.nth(before).waitFor();
    await boxes.nth(0).pressSequentially(said);
    await eventually(() => held(mine).at(-1)?.includes(`> ${said}\n`) === true, "it is held");
  };

  await jot("Eggs");
  const landed = held(mine).at(-1) ?? "";
  ideas.write(landed);
  await changed();
  await eventually(() => held(mine).at(-1) === null, "nothing is held");
  await reads(frame, ["Eggs", "Milk", "Bread"]);
  await clock.runFor(PAUSE_MS);
  await nap();
  assert.equal(asked(mine, "docs.update").length, 0);

  lost = true;
  await jot("Ham");
  await clock.runFor(PAUSE_MS);
  await trouble.getByText(words.reasons.timeout ?? "").waitFor();
  lost = false;
  await jot("Jam");
  await changed();
  await eventually(() => asked(mine, "docs.get").length === 3, "the sheet is read again");
  await clock.runFor(PAUSE_MS);
  await eventually(() => ideas.sheet.text.includes("> Jam\n"), "the last one is written");
  await reads(frame, ["Jam", "Ham", "Eggs", "Milk", "Bread"]);
  for (const said of ["Eggs", "Ham", "Jam"])
    assert.equal(ideas.sheet.text.split(`> ${said}\n`).length, 2, said);
});

test("what ends as it was is not written, and nothing is held", async (t) => {
  const ideas = kept(TWO);
  const { mine, frame, boxes } = await opened(t, ideas);
  await boxes.nth(1).waitFor();
  const clock = await stopped(frame);
  await typed(boxes.nth(1), "b");
  await boxes.nth(1).press("Backspace");
  await eventually(() => held(mine).length === 2, "both keys are held");
  await clock.runFor(PAUSE_MS);
  await eventually(() => held(mine).at(-1) === null, "nothing is held");
  await nap();
  assert.equal(asked(mine, "docs.update").length, 0);
});

test("what could not be written stays on the screen, is said, and goes in the next try", async (t) => {
  const ideas = kept(TWO);
  let shut = true;
  const { mine, frame, boxes, trouble } = await opened(t, ideas, {
    answers: {
      "docs.update": (asked) => (shut ? refuses("locked")() : ideas.answers["docs.update"](asked)),
    },
  });
  await typed(boxes.nth(1), "b");
  await trouble.getByText("is locked").waitFor();
  assert.equal(asked(mine, "docs.update").length, 1);
  await reads(frame, ["Milk", "Breadb"]);

  shut = false;
  await nap(PAUSE_MS + 200);
  assert.equal(asked(mine, "docs.update").length, 1);
  await outside(frame);
  await eventually(() => ideas.sheet.text === TWO.replace("Bread", "Breadb"), "it is kept");
  await trouble.waitFor({ state: "detached" });
});

test("an idea goes by its heading once what was typed is written, and the sheet is read again", async (t) => {
  const ideas = kept(TWO);
  const { mine, frame, boxes, tool } = await opened(t, ideas);
  await boxes.nth(1).waitFor();
  await stopped(frame);
  await typed(boxes.nth(1), "b");
  await tool(1, words.file).click();
  await frame.getByRole("button", { name: words.today }).click();
  await frame.getByRole("status").getByText(words.today).waitFor();
  await eventually(() => mine.calls.at(-1)?.method === "docs.get", "the sheet is read again");

  assert.deepEqual(args(mine, "docs.moveEntry"), [
    { doc: SHOWN, heading: BREAD, text: "Breadb", print: "1".padStart(64, "0"), kind: "diary" },
  ]);
  const methods = mine.calls.map((one) => one.method);
  assert.ok(methods.indexOf("docs.update") >= 0);
  assert.ok(methods.indexOf("docs.update") < methods.indexOf("docs.moveEntry"));
  await frame.getByRole("button", { name: words.openDoc }).click();
  await eventually(() => asked(mine, "ui.open").length > 0, "what was made is opened");
  assert.deepEqual(args(mine, "ui.open"), [{ kind: "doc", id: "made" }]);
});

test("an idea does not go while what was typed could not be written", async (t) => {
  const { mine, boxes, tool, trouble } = await opened(t, kept(TWO), {
    answers: { "docs.update": refuses("busy") },
  });
  await typed(boxes.nth(1), "b");
  await tool(1, words.task).click();
  await trouble.getByText(words.reasons.busy ?? "").waitFor();
  await nap();
  assert.equal(await trouble.textContent(), `${words.unkept}. ${words.reasons.busy}`);
  assert.equal(asked(mine, "docs.moveEntry").length, 0);
});

test("Ctrl+S writes at once what is changed, and says so for a moment", async (t) => {
  const ideas = kept(TWO);
  const { mine, frame, boxes } = await opened(t, ideas);
  await boxes.nth(1).waitFor();
  const clock = await stopped(frame);
  await typed(boxes.nth(1), "b");
  await boxes.nth(1).press("Control+s");
  await eventually(() => asked(mine, "docs.update").length === 1, "it is written with no pause");
  const status = frame.getByRole("status");
  await status.getByText(words.kept, { exact: true }).waitFor();
  assert.equal(await status.getByRole("button").count(), 0);
  await clock.runFor(1_500);
  await status.waitFor({ state: "detached" });
});
