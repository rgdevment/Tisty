import assert from "node:assert/strict";
import { test } from "node:test";
import { lookIn, refuses } from "../../sdk/simulated.mjs";
import { en } from "../../src/words/en.ts";
import {
  argsOf,
  asked,
  drawnBlock,
  eventually,
  quiet,
  resized,
  SEQUENCE,
  said,
} from "../diagrams.ts";

const dark = { ...lookIn("en"), dark: true };
const GROUND = /<rect width="100%" height="100%" fill="[^"]+"\/>/;
const sizes = (mine: Parameters<typeof asked>[0]) =>
  argsOf<{ height: number }>(mine, "block.resize").map(({ height }) => height);
const saved = (mine: Parameters<typeof asked>[0]) =>
  argsOf<{ kind: string; text: string }>(mine, "ui.save");
const open = async (
  t: Parameters<typeof drawnBlock>[0],
  how: Parameters<typeof drawnBlock>[1] = {},
) => {
  const page = await drawnBlock(t, { source: SEQUENCE, ...how });
  await page.figure.hover();
  await page.exporting.click();
  await page.menu.waitFor();
  const at = () =>
    page.rows.evaluateAll((rows) => rows.indexOf(document.activeElement as HTMLElement));
  const key = (name: string) => page.frame.locator(":focus").press(name);
  return { ...page, at, key };
};

test("the menu opens under its button with a row for each way out, and a copy apart", async (t) => {
  const page = await open(t);
  await resized(page.frame, 640, 420);

  assert.equal(await page.exporting.getAttribute("aria-haspopup"), "menu");
  assert.equal(await page.menu.getAttribute("aria-label"), en.export);
  assert.deepEqual(await page.rows.allTextContents(), [
    en.pngClear,
    en.pngLight,
    en.pngDark,
    en.jpgLight,
    en.jpgDark,
    en.svg,
    en.copyImage,
  ]);
  assert.equal(await page.menu.locator("hr").count(), 1);
  assert.equal(await page.menu.locator("hr + button").textContent(), en.copyImage);
  assert.equal(await page.at(), 0);
  const placed = await page.menu.evaluate((card) => {
    const button = document.querySelector(".diagram-bar > button") as HTMLElement;
    const under = button.getBoundingClientRect();
    const wanted = Math.max(
      8,
      Math.min(under.left, innerWidth - (card as HTMLElement).offsetWidth - 8),
    );
    return [
      Number.parseFloat((card as HTMLElement).style.left) - wanted,
      Number.parseFloat((card as HTMLElement).style.top) - (under.bottom + 4 + scrollY),
    ];
  });
  for (const off of placed) assert.ok(Math.abs(off) < 1, `${placed}`);
});

test("the block asks for room while the menu is open, and gives it back once closed", async (t) => {
  const page = await open(t);
  const wanted = await page.menu.evaluate(
    (card) => (card as HTMLElement).offsetTop + (card as HTMLElement).offsetHeight + 8,
  );
  await eventually(() => sizes(page.mine).at(-1) === wanted, `asked ${sizes(page.mine)}`);

  await page.key("Escape");

  const figure = await page.figure.evaluate((one) => Math.ceil(one.getBoundingClientRect().height));
  await eventually(() => sizes(page.mine).at(-1) === figure, `asked ${sizes(page.mine)}`);
});

test("the menu is walked with the arrows, Home and End, and wraps at both ends", async (t) => {
  const page = await open(t);

  await page.key("ArrowDown");
  assert.equal(await page.at(), 1);
  await page.key("ArrowUp");
  await page.key("ArrowUp");
  assert.equal(await page.at(), 6);
  await page.key("ArrowDown");
  assert.equal(await page.at(), 0);
  await page.key("End");
  assert.equal(await page.at(), 6);
  await page.key("Home");
  assert.equal(await page.at(), 0);
});

test("Escape and Tab close the menu and give the keys back to its button", async (t) => {
  const page = await open(t);
  const back = () => page.exporting.evaluate((one) => document.activeElement === one);

  await page.key("Escape");
  assert.equal(await page.menu.count(), 0);
  assert.equal(await back(), true);

  await page.figure.hover();
  await page.exporting.click();
  await page.menu.waitFor();
  await page.key("Tab");
  assert.equal(await page.menu.count(), 0);
  assert.equal(await back(), true);
});

test("a press outside or the keys leaving close the menu, and a press inside does not", async (t) => {
  const page = await open(t);

  await page.menu.dispatchEvent("pointerdown");
  assert.equal(await page.menu.count(), 1);
  await page.frame.locator("body").dispatchEvent("pointerdown");
  assert.equal(await page.menu.count(), 0);

  await page.figure.hover();
  await page.exporting.click();
  await page.menu.waitFor();
  await page.frame.evaluate(() => window.dispatchEvent(new Event("blur")));
  assert.equal(await page.menu.count(), 0);
});

test("a closed menu leaves nothing listening", async (t) => {
  const page = await open(t);
  await page.key("Escape");
  await quiet();
  const before = sizes(page.mine).length;

  await page.frame.locator("body").dispatchEvent("pointerdown");
  await page.frame.evaluate(() => window.dispatchEvent(new Event("blur")));
  await quiet();

  assert.equal(sizes(page.mine).length, before);
});

test("a row saves a file its own way, with no name since Tisty names it, and says it was saved", async (t) => {
  const page = await open(t);

  await page.rows.nth(1).click();
  await eventually(async () => (await page.said.textContent()) === en.exported, "nothing said");

  const [file] = saved(page.mine);
  assert.deepEqual(Object.keys(file).sort(), ["kind", "text"]);
  assert.equal(file.kind, "png");
  assert.match(file.text, /<svg/);
  assert.equal(await page.menu.count(), 0);
});

const ROWS = [
  [0, "png", "default", false],
  [1, "png", "default", true],
  [2, "png", "dark", true],
  [3, "jpg", "default", true],
  [4, "jpg", "dark", true],
  [5, "svg", "default", false],
] as const;

for (const [row, kind, theme, ground] of ROWS)
  test(`row ${row} saves a ${kind} drawn ${theme}, ${ground ? "on a ground" : "with no ground"}`, async (t) => {
    const page = await open(t);

    await page.rows.nth(row).click();
    await eventually(() => saved(page.mine).length === 1, "nothing was saved");

    const [file] = saved(page.mine);
    assert.equal(file.kind, kind);
    assert.match(file.text, new RegExp(`lent ${theme}`));
    assert.equal(GROUND.test(file.text), ground);
  });

test("nothing is said when the person leaves the dialog without saving", async (t) => {
  const page = await open(t, { answers: { "ui.save": { answer: "declined" } } });

  await page.rows.nth(5).click();
  await eventually(() => saved(page.mine).length === 1, "nothing was asked");
  await quiet();

  assert.equal(await page.said.textContent(), "");
});

test("a refused file is said not to have worked, for a little while only", async (t) => {
  const page = await open(t, { without: ["ui.save"] });

  await page.rows.nth(5).click();
  await eventually(async () => (await page.said.textContent()) === said("denied"), "not said");

  await quiet(2_800);
  assert.equal(await page.said.textContent(), said("denied"));
  await eventually(async () => (await page.said.textContent()) === "", "it stayed");
});

for (const [what, row] of [
  ["saved", 5],
  ["copied", 6],
] as const)
  test(`words that draw nothing are said to draw nothing when ${what}, and nothing is ${what}`, async (t) => {
    const page = await open(t, { source: "sequenceDiagram\n  unreadable\n" });

    await page.rows.nth(row).click();
    await eventually(async () => (await page.said.textContent()) === en.notDrawn, "not said");

    assert.equal(saved(page.mine).length + asked(page.mine, "ui.copy").length, 0);
  });

test("a copy keeps the ground of the theme it was made in, and is said", async (t) => {
  const page = await drawnBlock(t, { source: SEQUENCE });
  await page.mine.ask(page.frame, "look.changed", dark);
  await eventually(() => asked(page.mine, "block.setDrawing").length === 2, "not drawn dark");
  await page.figure.hover();
  await page.exporting.click();

  await page.rows.nth(6).click();
  await eventually(async () => (await page.said.textContent()) === en.copiedImage, "not said");

  const [copy] = argsOf<{ png: string }>(page.mine, "ui.copy");
  assert.deepEqual(Object.keys(copy), ["png"]);
  assert.match(copy.png, /lent dark/);
  assert.match(copy.png, GROUND);
});

test("a refused copy is said not to have worked", async (t) => {
  const page = await open(t, { without: ["ui.copy"] });

  await page.rows.nth(6).click();

  await eventually(async () => (await page.said.textContent()) === said("denied"), "not said");
});

for (const [row, method, why, sentence] of [
  [5, "ui.save", "invalid", en.notTaken],
  [5, "ui.save", "failed", en.notWritten],
  [1, "ui.save", "invalid", en.notPainted],
  [1, "ui.save", "too-big", en.tooBig],
  [6, "ui.copy", "invalid", en.notPainted],
  [6, "ui.copy", "too-big", en.tooBig],
  [6, "ui.copy", "failed", said("failed")],
] as const)
  test(`row ${row} refused as ${why} says why under the drawing`, async (t) => {
    const page = await open(t, { answers: { [method]: refuses(why) } });

    await page.rows.nth(row).click();

    await eventually(async () => (await page.said.textContent()) === sentence, "not said");
  });
