import assert from "node:assert/strict";
import { test } from "node:test";
import { refuses } from "../../sdk/simulated.mjs";
import { en } from "../../src/words/en.ts";
import {
  diagramWindow,
  eventually,
  lent,
  quiet,
  release,
  SEQUENCE,
  said,
  waiting,
} from "../diagrams.ts";

const MINE = `${SEQUENCE}  B->>A: adios\n`;
const ER = "erDiagram\n  cliente {\n    int id PK\n  }\n";

for (const [why, sentence] of [
  ["invalid", en.tooLong],
  ["denied", said("denied")],
  ["unfit", said("unfit")],
  ["too-big", en.tooLong],
] as const)
  test(`a write refused as ${why} is said with what to do about it`, async (t) => {
    const page = await diagramWindow(t, { answers: { "block.update": refuses(why) } });
    await page.text.fill(MINE);
    await page.saveable(true);

    await page.save();

    await page.alert.waitFor();
    assert.equal(await page.alert.textContent(), `${en.notSaved} ${sentence}`);
    await page.saveable(true);
  });

test("a write Tisty already explained says nothing, stays unsaved and can be tried again", async (t) => {
  const page = await diagramWindow(t, { answers: { "block.update": refuses("failed") } });
  await page.text.fill(MINE);
  await page.saveable(true);

  await page.save();
  await eventually(() => page.writes().length === 1, "not written");
  await page.saveable(true);
  await quiet();

  assert.equal(await page.alert.count(), 0);
  assert.equal(page.holds(), MINE);
  await page.save();
  await eventually(() => page.writes().length === 2, "not tried again");
});

test("a text too long to send at all says to shorten it", async (t) => {
  const page = await diagramWindow(t);
  await page.text.fill(`${SEQUENCE}${"x".repeat(1_000_000)}`);
  await page.saveable(true);

  await page.save();

  await eventually(
    async () => (await page.alert.textContent()) === `${en.notSaved} ${en.tooLong}`,
    "not said",
  );
});

test("a proposal refused as too long says to shorten it", async (t) => {
  const page = await diagramWindow(t, {
    asks: true,
    answers: { "block.propose": refuses("invalid") },
  });
  await page.text.fill(MINE);
  await page.saveable(true);

  await page.save();

  await page.alert.waitFor();
  assert.equal(await page.alert.textContent(), `${en.notSaved} ${en.tooLong}`);
});

for (const [row, method, why, sentence] of [
  [en.svg, "ui.save", "invalid", en.notTaken],
  [en.svg, "ui.save", "too-big", en.tooBig],
  [en.svg, "ui.save", "failed", en.notWritten],
  [en.svg, "ui.save", "denied", said("denied")],
  [en.pngLight, "ui.save", "invalid", en.notPainted],
  [en.jpgDark, "ui.save", "failed", en.notWritten],
  [en.copyImage, "ui.copy", "invalid", en.notPainted],
  [en.copyImage, "ui.copy", "too-big", en.tooBig],
  [en.copyImage, "ui.copy", "failed", said("failed")],
] as const)
  test(`${row} refused as ${why} says why`, async (t) => {
    const page = await diagramWindow(t, { answers: { [method]: refuses(why) } });
    await page.exporting();

    await page.row(row).click();

    await page.alert.waitFor();
    assert.equal(await page.alert.textContent(), sentence);
  });

test("an export refused after a write is said beside it", async (t) => {
  const page = await diagramWindow(t, {
    answers: { "block.update": refuses("denied"), "ui.save": refuses("failed") },
  });
  await page.text.fill(MINE);
  await page.saveable(true);
  await page.save();
  await page.alert.waitFor();
  await page.exporting();

  await page.row(en.svg).click();

  await eventually(async () => (await page.alert.count()) === 2, "the export was not said");
  assert.deepEqual(await page.alert.allTextContents(), [
    `${en.notSaved} ${said("denied")}`,
    en.notWritten,
  ]);
});

test("a refused copy of the SQL is said in the window, until the text changes", async (t) => {
  const page = await diagramWindow(t, { source: ER, without: ["ui.copy"] });

  await page.frame.getByRole("button", { name: "Copy as SQL" }).click();

  await page.alert.waitFor();
  assert.equal(await page.alert.textContent(), said("denied"));
  await page.text.fill(`${ER}  pedido {\n    int id\n  }\n`);
  await page.alert.waitFor({ state: "detached" });
});

test("opening the menu draws each look once, the two light ones sharing theirs", async (t) => {
  const page = await diagramWindow(t);
  await eventually(async () => (await lent(page.frame)).length === 1, "not drawn");
  await page.exporting();
  await eventually(async () => (await lent(page.frame)).length === 2, "the dark one never began");
  await page.row(en.pngClear).click();
  await eventually(() => page.mine.asked("ui.save").length === 1, "nothing was saved");

  assert.deepEqual(
    (await lent(page.frame)).map(({ settings }) => settings.theme),
    ["default", "dark"],
  );
});

test("words typed past while a drawing is made are never drawn in the window", async (t) => {
  const page = await diagramWindow(t);
  await eventually(async () => (await lent(page.frame)).length === 1, "not drawn");
  await page.frame.evaluate(() => {
    Reflect.get(globalThis, "lent").holding = true;
  });
  const typed = ["one", "two", "three"].map((word) => `${SEQUENCE}  B->>A: ${word}\n`);

  await page.text.fill(typed[0]);
  await eventually(async () => (await waiting(page.frame)) === 1, "nothing is being drawn");
  for (const source of typed.slice(1)) {
    await page.text.fill(source);
    await quiet(400);
  }
  await release(page.frame, 0);
  await eventually(async () => (await waiting(page.frame)) === 2, "the last never began");
  await release(page.frame, 1);
  await quiet();

  assert.deepEqual(
    (await lent(page.frame)).map(({ source }) => source),
    [SEQUENCE, typed[0], typed[2]],
  );
});

test("a refused copy that gives no reason is said not to have worked", async (t) => {
  const source = `erDiagram\n  cliente {\n    int ${"x".repeat(1_000_000)}\n  }\n`;
  const page = await diagramWindow(t, { source });

  await page.frame.getByRole("button", { name: "Copy as SQL" }).click();

  await eventually(
    async () => (await page.frame.getByText(en.notExported).count()) === 1,
    "not said",
  );
});
