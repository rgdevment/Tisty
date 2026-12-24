import assert from "node:assert/strict";
import { test } from "node:test";
import { lookIn, refuses } from "../../sdk/simulated.mjs";
import {
  argsOf,
  asked,
  drawnBlock,
  eventually,
  FLOW,
  lent,
  quiet,
  release,
  SEQUENCE,
  THREE,
  waiting,
} from "../diagrams.ts";

const dark = { ...lookIn("en"), dark: true };
const half = "sequenceDiagram\n  unreadable\n";
const other = "sequenceDiagram\n  B->>A: adios\n";
const pictures = (mine: Parameters<typeof asked>[0]) =>
  argsOf<{ svg: string | null }>(mine, "block.setDrawing");
const read = (frame: Parameters<typeof lent>[0], svg: string) =>
  frame.evaluate((words) => {
    const root = new DOMParser().parseFromString(words, "image/svg+xml").documentElement;
    const first = root.firstElementChild;
    return {
      size: [root.getAttribute("width"), root.getAttribute("height")],
      first: first?.tagName,
      box: ["x", "y", "width", "height"].map((one) => first?.getAttribute(one)),
      fill: first?.getAttribute("fill"),
      rects: root.querySelectorAll("rect").length,
      words: root.querySelector("text")?.textContent,
    };
  }, svg);
const presses = (mine: Parameters<typeof asked>[0]) =>
  argsOf(mine, "block.open").filter((args) => "clicks" in args);

test("Tisty is told a copy of what is on the page, sized by its box, with no ground when light", async (t) => {
  const page = await drawnBlock(t, { source: SEQUENCE });

  const shot = await read(page.frame, pictures(page.mine)[0].svg ?? "");

  assert.deepEqual(shot.size, ["160", "50"]);
  assert.equal(shot.words, "lent default");
  assert.equal(shot.rects, 0);
  assert.equal((await lent(page.frame)).length, 1);
});

test("a dark picture brings its ground first, since Tisty shows it on white", async (t) => {
  const page = await drawnBlock(t, { source: SEQUENCE });
  await page.mine.ask(page.frame, "look.changed", dark);
  await eventually(() => pictures(page.mine).length === 2, "no dark picture was told");

  const shot = await read(page.frame, pictures(page.mine)[1].svg ?? "");

  assert.equal(shot.first, "rect");
  assert.deepEqual(shot.box, ["0", "0", "160", "50"]);
  assert.equal(shot.fill, dark.theme.sheet);
  assert.equal(shot.words, "lent dark");
});

test("Tisty is told there is no picture when the words draw nothing", async (t) => {
  const page = await drawnBlock(t, { source: half });

  assert.deepEqual(pictures(page.mine), [{ svg: null }]);
});

test("a look already drawn is shown at once, and the drawing that lands late is not told", async (t) => {
  const page = await drawnBlock(t, { source: SEQUENCE });
  await page.frame.evaluate(() => {
    Reflect.get(globalThis, "lent").holding = true;
  });
  await page.mine.ask(page.frame, "look.changed", dark);
  await eventually(async () => (await waiting(page.frame)) === 1, "nothing is being drawn");
  await page.mine.ask(page.frame, "look.changed", lookIn("en"));
  await eventually(() => pictures(page.mine).length === 2, "the light one was not told");
  await release(page.frame, 0);
  await quiet();

  assert.equal(pictures(page.mine).length, 2);
  assert.match(pictures(page.mine)[1].svg ?? "", /lent default/);
});

test("only the last of drawings that land late is told after newer words and looks", async (t) => {
  const page = await drawnBlock(t, { source: SEQUENCE });
  await page.frame.evaluate(() => {
    Reflect.get(globalThis, "lent").holding = true;
  });
  await page.mine.ask(page.frame, "look.changed", dark);
  await eventually(async () => (await waiting(page.frame)) === 1, "nothing is being drawn");
  await page.mine.ask(page.frame, "look.changed", lookIn("en"));
  await page.mine.ask(page.frame, "block.changed", { source: other });
  await release(page.frame, 0);
  await eventually(async () => (await waiting(page.frame)) === 2, "the second never began");
  await release(page.frame, 1);
  await eventually(() => pictures(page.mine).length === 3, "the last was not told");
  await quiet();

  assert.equal(pictures(page.mine).length, 3);
  assert.match(pictures(page.mine)[2].svg ?? "", /adios/);
  assert.match(pictures(page.mine)[2].svg ?? "", /lent default/);
});

test("words overtaken while another drawing is made are never drawn", async (t) => {
  const page = await drawnBlock(t, { source: SEQUENCE });
  await page.frame.evaluate(() => {
    Reflect.get(globalThis, "lent").holding = true;
  });
  const typed = ["one", "two", "three", "four"].map((word) => `${SEQUENCE}  B->>A: ${word}\n`);

  for (const source of typed) await page.mine.ask(page.frame, "block.changed", { source });
  await eventually(async () => (await waiting(page.frame)) === 1, "nothing is being drawn");
  await release(page.frame, 0);
  await eventually(async () => (await waiting(page.frame)) === 2, "the last never began");
  await release(page.frame, 1);
  await eventually(async () => (await page.words()) === typed[3], "the last is not shown");
  await quiet();

  assert.deepEqual(
    (await lent(page.frame)).map(({ source }) => source),
    [SEQUENCE, typed[0], typed[3]],
  );
});

test("the block goes on drawn when Tisty refuses its picture", async (t) => {
  const page = await drawnBlock(t, { answers: { "block.setDrawing": refuses("denied") } });
  const errors: string[] = [];
  page.frame.page().on("pageerror", (error) => errors.push(String(error)));
  await quiet();

  assert.equal(await page.drawnClass(), true);
  assert.deepEqual(errors, []);
});

test("one press is told for a click, and the page does nothing else", async (t) => {
  const page = await drawnBlock(t, { source: SEQUENCE });

  await page.sheet.click();
  await eventually(() => presses(page.mine).length === 1, "no press was told");

  assert.deepEqual(presses(page.mine), [{ clicks: 1 }]);
  assert.equal(await page.menu.count(), 0);
});

test("a double click is told as two presses, and not once more for its second click", async (t) => {
  const page = await drawnBlock(t, { source: SEQUENCE });

  await page.sheet.dblclick();
  await eventually(() => presses(page.mine).length === 2, "not told");
  await quiet();

  assert.deepEqual(presses(page.mine), [{ clicks: 1 }, { clicks: 2 }]);
});

test("a click that ends words the person selected tells nothing", async (t) => {
  const page = await drawnBlock(t, { source: SEQUENCE });
  await page.sheet.evaluate((one) => getSelection()?.selectAllChildren(one));

  await page.sheet.dispatchEvent("click", { detail: 1 });
  await quiet();

  assert.deepEqual(presses(page.mine), []);
});

test("a double click clears the selection it made before it is told", async (t) => {
  const page = await drawnBlock(t, { source: SEQUENCE });
  await page.sheet.evaluate((one) => getSelection()?.selectAllChildren(one));

  await page.sheet.dispatchEvent("dblclick", { detail: 2 });
  await eventually(() => presses(page.mine).length === 1, "not told");

  assert.equal(await page.frame.evaluate(() => getSelection()?.isCollapsed), true);
  assert.deepEqual(presses(page.mine), [{ clicks: 2 }]);
});

test("a press on the bar is no press on the diagram", async (t) => {
  const page = await drawnBlock(t, { source: SEQUENCE });

  await page.exporting.dispatchEvent("click", { detail: 1 });
  await page.buttons.nth(1).dispatchEvent("dblclick", { detail: 2 });
  await quiet();

  assert.deepEqual(presses(page.mine), []);
});

test("a refused press breaks nothing", async (t) => {
  const page = await drawnBlock(t, {
    source: SEQUENCE,
    answers: { "block.open": refuses("failed") },
  });
  const errors: string[] = [];
  page.frame.page().on("pageerror", (error) => errors.push(String(error)));

  await page.sheet.click();
  await eventually(() => presses(page.mine).length === 1, "no press was told");
  await quiet();

  assert.deepEqual(errors, []);
});

test("words being written are drawn in their place, and their picture told", async (t) => {
  const page = await drawnBlock(t, { source: SEQUENCE });

  await page.mine.ask(page.frame, "block.changed", { source: other });
  await eventually(() => pictures(page.mine).length === 2, "no new picture was told");

  assert.equal(await page.words(), other);
  assert.match(pictures(page.mine)[1].svg ?? "", /adios/);
});

test("half written words that draw nothing leave the last drawing, and tell nothing", async (t) => {
  const page = await drawnBlock(t, { source: SEQUENCE });

  await page.mine.ask(page.frame, "block.changed", { source: half });
  await eventually(async () => (await lent(page.frame)).length === 2, "they were not tried");
  await quiet();

  assert.equal(await page.words(), SEQUENCE);
  assert.equal(await page.drawnClass(), true);
  assert.equal(pictures(page.mine).length, 1);
});

test("a new look then shows those words as the code they are", async (t) => {
  const page = await drawnBlock(t, { source: SEQUENCE });
  await page.mine.ask(page.frame, "block.changed", { source: half });
  await eventually(async () => (await lent(page.frame)).length === 2, "they were not tried");

  await page.mine.ask(page.frame, "look.changed", dark);
  await page.code.waitFor();

  assert.equal(await page.code.textContent(), half);
  await eventually(() => pictures(page.mine).at(-1)?.svg === null, "the picture stayed");
});

test("the words last told are the ones exported", async (t) => {
  const page = await drawnBlock(t, { source: FLOW });
  await page.mine.ask(page.frame, "block.changed", {
    source: THREE.replace("flowchart TD", "sequenceDiagram"),
  });
  await eventually(() => pictures(page.mine).length === 2, "not drawn");

  await page.figure.hover();
  await page.exporting.click();
  await page.rows.nth(5).click();
  await eventually(() => asked(page.mine, "ui.save").length === 1, "nothing was saved");

  assert.match(argsOf<{ text: string }>(page.mine, "ui.save")[0].text, /B --&gt; C/);
});
