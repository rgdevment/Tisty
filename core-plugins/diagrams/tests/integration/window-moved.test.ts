import assert from "node:assert/strict";
import { type TestContext, test } from "node:test";
import { refuses } from "../../sdk/simulated.mjs";
import { en } from "../../src/words/en.ts";
import { asked, diagramWindow, eventually, held, quiet, SEQUENCE, said } from "../diagrams.ts";

const MINE = `${SEQUENCE}  B->>A: mine\n`;
const THEIRS = `${SEQUENCE}  B->>A: theirs\n`;
const LATER = `${SEQUENCE}  B->>A: later\n`;

async function moving(t: TestContext) {
  const write = held<null>();
  const says = { source: SEQUENCE, readable: true };
  const page = await diagramWindow(t, {
    answers: {
      "block.update": write.answering,
      "block.get": () =>
        says.readable
          ? { source: says.source, asks: false, opens: false, language: "mermaid" }
          : refuses("failed")(),
    },
  });
  const takeTheirs = page.button(en.takeTheirs);
  const keepMine = page.button(en.keepMine);
  const refused = async (at: number, why: "changed" | "denied" | "busy" | "failed" = "changed") => {
    await eventually(() => write.all.length === at + 1, "not written");
    write.all[at].refuse(why);
  };
  const changed = async () => {
    says.source = THEIRS;
    await page.text.fill(MINE);
    await page.saveable(true);
    await page.save();
    await refused(0);
  };
  const reads = () => asked(page.mine, "block.get").length - 1;
  return { ...page, write, document: says, takeTheirs, keepMine, refused, changed, reads };
}

test("a write refused as changed reads the document, says so and offers both", async (t) => {
  const page = await moving(t);
  await page.changed();

  await page.alert.waitFor();
  assert.equal(await page.alert.textContent(), en.moved);
  assert.equal(await page.takeTheirs.isEnabled(), true);
  assert.equal(await page.keepMine.isEnabled(), true);
  assert.equal(page.reads(), 1);
  assert.deepEqual(page.writes(), [{ source: MINE }]);
  await page.saveable(true);
  assert.equal(await page.text.inputValue(), MINE);
  assert.ok(!((await page.frame.locator("body").textContent()) ?? "").includes(en.notSaved));
  assert.equal(page.holds(), MINE);
});

test("Save, or Control and S, sends nothing until the person picks, and takes them to the question", async (t) => {
  const page = await moving(t);
  await page.changed();
  await page.alert.waitFor();

  const question = page.frame.getByRole("group", { name: en.moved });
  const focused = () => question.evaluate((one) => document.activeElement === one);
  const marked = () => question.evaluate((one) => one.classList.contains("bg-accent-soft"));
  assert.deepEqual([await focused(), await marked()], [false, false]);
  await page.alert.evaluate((one) => one.setAttribute("data-read", ""));

  await page.save();
  await eventually(focused, "Save did not take them to the question");
  assert.equal(await marked(), true);
  assert.equal(await page.alert.getAttribute("data-read"), null);
  await page.text.press("Control+s");
  await eventually(focused, "Control and S did not take them to the question");
  await quiet();

  assert.equal(page.writes().length, 1);
  assert.equal(page.reads(), 1);
});

test("nothing is offered while no write was refused as changed", async (t) => {
  const page = await moving(t);
  await page.text.fill(MINE);
  await page.saveable(true);
  await quiet();

  assert.equal(await page.takeTheirs.count(), 0);
  assert.equal(await page.keepMine.count(), 0);
});

test("the document's words are loaded when asked, writing nothing", async (t) => {
  const page = await moving(t);
  await page.changed();

  await page.takeTheirs.click();

  await page.says(null);
  assert.equal(await page.text.inputValue(), THEIRS);
  await page.saveable(false);
  assert.equal(await page.keepMine.count(), 0);
  assert.equal(await page.alert.count(), 0);
  assert.equal(page.writes().length, 1);
});

test("words taken and then changed are written again", async (t) => {
  const page = await moving(t);
  await page.changed();
  await page.takeTheirs.click();
  const words = `${THEIRS}  A->>B: more\n`;
  await page.text.fill(words);
  await page.saveable(true);

  await page.save();
  await eventually(() => page.write.all.length === 2, "not written");
  page.write.all[1].answer(null);

  await page.says(null);
  assert.deepEqual(page.writes(), [{ source: MINE }, { source: words }]);
  await page.saveable(false);
});

test("keeping mine sends it again, and it is saved", async (t) => {
  const page = await moving(t);
  await page.changed();

  await page.keepMine.click();
  await eventually(() => page.writes().length === 2, "not sent again");
  assert.equal(page.holds(), MINE);
  assert.equal(await page.keepMine.isDisabled(), true);
  assert.equal(await page.takeTheirs.isDisabled(), true);
  page.write.all[1].answer(null);

  await page.says(null);
  assert.equal(await page.text.inputValue(), MINE);
  await page.alert.waitFor({ state: "detached" });
  assert.equal(await page.keepMine.count(), 0);
});

test("the newer words are asked when the document changes once more", async (t) => {
  const page = await moving(t);
  await page.changed();
  await page.alert.waitFor();
  page.document.source = LATER;

  await page.keepMine.click();
  await page.refused(1);
  await eventually(() => page.reads() === 2, "not read again");
  await eventually(() => page.takeTheirs.isEnabled(), "still busy");

  assert.equal(await page.alert.textContent(), en.moved);
  assert.equal(page.holds(), MINE);
  await page.takeTheirs.click();
  await page.says(null);
  assert.equal(await page.text.inputValue(), LATER);
});

test("a document that cannot be read after the refusal is said as not saved", async (t) => {
  const page = await moving(t);
  page.document.readable = false;

  await page.changed();

  await page.alert.waitFor();
  assert.equal(await page.alert.textContent(), `${en.notSaved} ${said("failed")}`);
  assert.equal(await page.keepMine.count(), 0);
  await page.saveable(true);
});

test("another refusal is said as not saved and offers nothing", async (t) => {
  const page = await moving(t);
  await page.text.fill(MINE);
  await page.saveable(true);
  await page.save();

  await page.refused(0, "denied");

  await page.alert.waitFor();
  assert.equal(await page.alert.textContent(), `${en.notSaved} ${said("denied")}`);
  assert.equal(await page.keepMine.count(), 0);
  assert.equal(page.reads(), 0);
});

const ONE = `${SEQUENCE}  B->>A: one\n`;
const TWO = `${SEQUENCE}  B->>A: two\n`;

for (const [what, asks, method, why] of [
  ["the write", false, "block.update", "denied"],
  ["the proposal", true, "block.propose", "failed"],
] as const)
  test(`${what} that failed is said though the person went on writing, until saving again`, async (t) => {
    const calls = held<null>();
    const page = await diagramWindow(t, { asks, answers: { [method]: calls.answering } });
    await page.text.fill(ONE);
    await page.saveable(true);
    await page.save();
    await eventually(() => calls.all.length === 1, "not sent");
    await page.text.fill(TWO);

    calls.all[0].refuse(why);

    await page.alert.waitFor();
    await page.text.fill(ONE);
    await quiet();
    assert.equal(await page.alert.textContent(), `${en.notSaved} ${said(why)}`);

    await page.saveable(true);
    await page.save();
    await page.alert.waitFor({ state: "detached" });
  });

test("a document that could not be read again is said though the person went on writing", async (t) => {
  const page = await moving(t);
  page.document.readable = false;
  await page.text.fill(ONE);
  await page.saveable(true);
  await page.save();
  await eventually(() => page.write.all.length === 1, "not written");
  await page.text.fill(TWO);

  page.write.all[0].refuse("changed");

  await page.alert.waitFor();
  assert.equal(await page.alert.textContent(), `${en.notSaved} ${said("failed")}`);
});

test("what failed is said no more once the person takes the document's words", async (t) => {
  const page = await moving(t);
  await page.changed();
  await page.keepMine.click();
  await page.text.fill(TWO);
  await page.refused(1, "denied");
  await page.frame.getByText(en.notSaved).waitFor();

  await page.takeTheirs.click();

  await page.frame.getByText(en.notSaved).waitFor({ state: "detached" });
});
