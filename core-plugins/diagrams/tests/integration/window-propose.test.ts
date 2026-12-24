import assert from "node:assert/strict";
import { type TestContext, test } from "node:test";
import type { BlockDecidedArgs } from "tisty-api";
import { refuses } from "../../sdk/simulated.mjs";
import { en } from "../../src/words/en.ts";
import { diagramWindow, eventually, quiet, SEQUENCE, said } from "../diagrams.ts";

const MINE = `${SEQUENCE}  B->>A: mine\n`;
const THEIRS = `${SEQUENCE}  B->>A: theirs\n`;

async function asking(t: TestContext, how: Parameters<typeof diagramWindow>[1] = {}) {
  const page = await diagramWindow(t, { asks: true, ...how });
  const decide = (answer: BlockDecidedArgs["answer"], source: string) =>
    page.mine.ask(page.frame, "block.decided", { answer, source });
  const propose = async () => {
    await page.text.fill(MINE);
    await page.saveable(true);
    await page.save();
    await eventually(() => page.proposals().length === 1, "nothing was proposed");
  };
  return { ...page, decide, propose };
}

test("the text is proposed and never written, with no save offered until Tisty says", async (t) => {
  const page = await asking(t);
  await page.propose();
  await page.save();
  await quiet();

  assert.deepEqual(page.proposals(), [{ source: MINE }]);
  assert.deepEqual(page.writes(), []);
  await page.saveable(false);
  assert.equal(page.holds(), MINE);
});

test("it is saved once the person accepts", async (t) => {
  const page = await asking(t);
  await page.propose();

  await page.decide("done", MINE);

  await page.says(null);
  assert.equal(page.nothingToSave(), true);
  assert.equal(await page.text.inputValue(), MINE);
});

test("a refusal over the same words leaves it unsaved, to be proposed again", async (t) => {
  const page = await asking(t);
  await page.propose();

  await page.decide("declined", SEQUENCE);

  await page.saveable(true);
  assert.equal(await page.alert.count(), 0);
  assert.equal(await page.button(en.keepMine).count(), 0);
  await page.save();
  await eventually(() => page.proposals().length === 2, "not proposed again");
});

test("a refusal that says other words offers the document's", async (t) => {
  const page = await asking(t);
  await page.propose();

  await page.decide("declined", THEIRS);

  await page.alert.waitFor();
  assert.equal(await page.alert.textContent(), en.moved);
  assert.equal(await page.text.inputValue(), MINE);
  assert.equal(page.holds(), MINE);
  assert.equal(page.nothingToSave(), true);
  assert.equal(await page.button(en.keepMine).isEnabled(), true);
  assert.equal(await page.button(en.takeTheirs).isEnabled(), true);
});

test("taking the document's words leaves nothing to save and proposes nothing", async (t) => {
  const page = await asking(t);
  await page.propose();
  await page.decide("declined", THEIRS);

  await page.button(en.takeTheirs).click();

  await page.says(null);
  assert.equal(await page.text.inputValue(), THEIRS);
  assert.equal(page.nothingToSave(), true);
  assert.equal(await page.button(en.keepMine).count(), 0);
  assert.equal(page.proposals().length, 1);
});

test("keeping mine proposes it again, and it is saved once accepted", async (t) => {
  const page = await asking(t);
  await page.propose();
  await page.decide("declined", THEIRS);

  await page.button(en.keepMine).click();
  await eventually(() => page.proposals().length === 2, "not proposed again");
  assert.deepEqual(page.writes(), []);
  assert.equal(page.holds(), MINE);
  await page.decide("done", MINE);

  await page.says(null);
  await page.alert.waitFor({ state: "detached" });
  assert.equal(await page.button(en.keepMine).count(), 0);
});

test("Control and S propose", async (t) => {
  const page = await asking(t);
  await page.text.fill(MINE);
  await page.saveable(true);

  await page.text.press("Control+s");

  await eventually(() => page.proposals().length === 1, "nothing was proposed");
  assert.deepEqual(page.writes(), []);
});

for (const why of ["denied", "failed"] as const)
  test(`a proposal refused as ${why} is said by the page, and stays unsaved`, async (t) => {
    const page = await asking(t, { answers: { "block.propose": refuses(why) } });
    await page.text.fill(MINE);
    await page.saveable(true);

    await page.save();

    await page.alert.waitFor();
    assert.equal(await page.alert.textContent(), `${en.notSaved} ${said(why)}`);
    await page.saveable(true);
    assert.equal(page.holds(), MINE);
  });

test("where Tisty asks nothing first, it writes and never proposes", async (t) => {
  const page = await diagramWindow(t);
  await page.text.fill(MINE);
  await page.saveable(true);

  await page.save();

  await page.says(null);
  assert.deepEqual(page.writes(), [{ source: MINE }]);
  assert.deepEqual(page.proposals(), []);
});
