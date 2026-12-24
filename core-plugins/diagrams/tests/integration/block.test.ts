import assert from "node:assert/strict";
import { test } from "node:test";
import { lookIn, refuses } from "../../sdk/simulated.mjs";
import { en } from "../../src/words/en.ts";
import {
  argsOf,
  asked,
  block,
  drawnBlock,
  eventually,
  FLOW,
  lent,
  quiet,
  release,
  resized,
  SEQUENCE,
  THREE,
  waiting,
} from "../diagrams.ts";

const dark = { ...lookIn("en"), dark: true };
const sizes = (mine: Parameters<typeof asked>[0]) =>
  argsOf<{ height: number }>(mine, "block.resize").map(({ height }) => height);
const pictures = (mine: Parameters<typeof asked>[0]) =>
  argsOf<{ svg: string | null }>(mine, "block.setDrawing");
const theme = (frame: Parameters<typeof lent>[0]) =>
  frame.evaluate(() => document.documentElement.dataset.theme);
const gate = <T>() => Promise.withResolvers<T>();

test("the block is read, wears the look and is drawn in its place", async (t) => {
  const page = await drawnBlock(t, { source: SEQUENCE });

  assert.deepEqual(argsOf(page.mine, "block.get"), [{}]);
  assert.equal(await theme(page.frame), "light");
  assert.equal(await page.drawnClass(), true);
  assert.equal(await page.words(), SEQUENCE);
  assert.deepEqual(await page.buttons.allTextContents(), [en.export, en.open]);
});

test("the buttons show without a fade until the pointer first leaves the page", async (t) => {
  const page = await drawnBlock(t);
  const fresh = async () => ((await page.figure.getAttribute("class")) ?? "").includes("fresh");
  assert.equal(await fresh(), true);

  await page.frame.locator("html").dispatchEvent("pointerleave");

  assert.equal(await fresh(), false);
});

test("there is no open button where the block's window cannot be opened", async (t) => {
  const page = await drawnBlock(t, { opens: false });

  assert.deepEqual(await page.buttons.allTextContents(), [en.export]);
});

test("a diagram opened in the dark is drawn in the dark", async (t) => {
  const said = gate<{ source: string; opens: boolean; language: string }>();
  const page = await block(t, { answers: { "block.get": () => said.promise } });
  await page.mine.ask(page.frame, "look.changed", dark);
  said.resolve({ source: SEQUENCE, opens: true, language: "mermaid" });
  await page.drawn();

  assert.deepEqual(
    (await lent(page.frame)).map(({ settings }) => settings.theme),
    ["dark"],
  );
});

test("words that draw nothing are shown as code", async (t) => {
  const source = "sequenceDiagram\n  unreadable\n";
  const page = await drawnBlock(t, { source });

  assert.equal(await page.drawnClass(), false);
  assert.equal(await page.code.textContent(), source);
});

test("a new look draws again, and the last one asked stays though an earlier drawing lands late", async (t) => {
  const page = await drawnBlock(t, { source: SEQUENCE });
  await page.frame.evaluate(() => {
    Reflect.get(globalThis, "lent").holding = true;
  });
  await page.mine.ask(page.frame, "look.changed", dark);
  await eventually(async () => (await waiting(page.frame)) === 1, "nothing is being drawn");
  await page.mine.ask(page.frame, "look.changed", lookIn("en"));
  assert.equal(await theme(page.frame), "light");
  await eventually(() => pictures(page.mine).length === 2, "the last drawing was not told");
  await release(page.frame, 0);
  await quiet();

  assert.equal(await page.sheet.locator("text").textContent(), "lent default");
  assert.equal(pictures(page.mine).length, 2);
});

test("going back to a look already drawn draws nothing again", async (t) => {
  const page = await drawnBlock(t, { source: SEQUENCE });
  await page.mine.ask(page.frame, "look.changed", dark);
  await eventually(() => pictures(page.mine).length === 2, "not drawn dark");

  await page.mine.ask(page.frame, "look.changed", lookIn("en"));
  await eventually(() => pictures(page.mine).length === 3, "not drawn light");

  assert.equal(await page.sheet.locator("text").textContent(), "lent default");
  assert.equal((await lent(page.frame)).length, 2);
});

test("a drawing turns into its code when a new look cannot draw it", async (t) => {
  const source = "sequenceDiagram\n  onlylight\n";
  const page = await drawnBlock(t, { source });
  assert.equal(await page.drawnClass(), true);

  await page.mine.ask(page.frame, "look.changed", dark);
  await page.code.waitFor();

  assert.equal(await page.code.textContent(), source);
  assert.equal(await page.drawnClass(), false);
  assert.equal(await theme(page.frame), "dark");
});

test("the height asked is the figure's, rounded up, each time it changes", async (t) => {
  const page = await drawnBlock(t);
  const tall = (height: string) =>
    page.figure.evaluate((one: HTMLElement, said) => {
      one.style.boxSizing = "border-box";
      one.style.overflow = "hidden";
      one.style.height = said;
    }, height);

  await tall("120.4px");
  await eventually(() => sizes(page.mine).at(-1) === 121, `asked ${sizes(page.mine)}`);
  await tall("90px");
  await eventually(() => sizes(page.mine).at(-1) === 90, `asked ${sizes(page.mine)}`);
});

test("the height is told once drawn, also when the engine tells no change of size", async (t) => {
  const said = gate<{ source: string; opens: boolean; language: string }>();
  const page = await block(t, { answers: { "block.get": () => said.promise } });
  await page.frame.evaluate(() => {
    window.ResizeObserver = class {
      observe() {}
      unobserve() {}
      disconnect() {}
    };
  });
  said.resolve({ source: FLOW, opens: true, language: "mermaid" });
  await eventually(() => sizes(page.mine).length === 1, "no height was told");

  const figure = await page.figure.evaluate((one) => one.getBoundingClientRect().height);
  assert.deepEqual(sizes(page.mine), [Math.ceil(figure)]);
});

test("nothing is drawn until the block has room, and then only its latest words", async (t) => {
  const said = gate<{ source: string; opens: boolean; language: string }>();
  const page = await block(t, { answers: { "block.get": () => said.promise } });
  const element = await page.frame.frameElement();
  await element.evaluate((one) => ((one as HTMLElement).style.display = "none"));
  said.resolve({ source: SEQUENCE, opens: true, language: "mermaid" });
  await quiet();
  await page.mine.ask(page.frame, "block.changed", {
    source: THREE.replace("flowchart TD", "sequenceDiagram"),
  });
  await quiet();
  assert.deepEqual(await lent(page.frame), []);
  assert.deepEqual(sizes(page.mine), []);

  await element.evaluate((one) => ((one as HTMLElement).style.display = ""));
  await page.drawn();

  assert.deepEqual(
    (await lent(page.frame)).map(({ source }) => source),
    [THREE.replace("flowchart TD", "sequenceDiagram")],
  );
});

test("a refused height breaks nothing", async (t) => {
  const page = await block(t, { answers: { "block.resize": refuses("denied") } });
  const errors: string[] = [];
  page.frame.page().on("pageerror", (error) => errors.push(String(error)));
  await page.drawn();
  await eventually(() => asked(page.mine, "block.resize").length > 0, "no height was asked");
  await quiet();

  assert.equal(await page.drawnClass(), true);
  assert.deepEqual(errors, []);
});

test("a frame held shorter than the drawing scrolls, and stops once it has the room", async (t) => {
  const page = await drawnBlock(t);
  const scrolls = () => page.frame.evaluate(() => document.body.style.overflowY);
  await page.figure.evaluate((one: HTMLElement) => (one.style.minHeight = "120px"));
  await resized(page.frame, 640, 80);

  await eventually(async () => (await scrolls()) === "auto", "it does not scroll");

  await resized(page.frame, 640, 400);
  await eventually(async () => (await scrolls()) === "", "it still scrolls");
});

test("a frame as tall as the drawing is left alone", async (t) => {
  const page = await drawnBlock(t);
  await resized(page.frame, 640, 500);
  await page.figure.evaluate((one: HTMLElement) => (one.style.minHeight = "120px"));
  await eventually(() => (sizes(page.mine).at(-1) ?? 0) >= 120, "no height was asked");
  await quiet(400);

  assert.equal(await page.frame.evaluate(() => document.body.style.overflowY), "");
});

test("the open button asks for the block's window, and a refusal breaks nothing", async (t) => {
  const page = await drawnBlock(t, { answers: { "block.open": refuses("denied") } });
  const errors: string[] = [];
  page.frame.page().on("pageerror", (error) => errors.push(String(error)));

  await page.figure.hover();
  await page.buttons.nth(1).click();
  await eventually(() => asked(page.mine, "block.open").length === 1, "it did not ask");
  await quiet();

  assert.deepEqual(argsOf(page.mine, "block.open"), [{}]);
  assert.deepEqual(errors, []);
});

test("a block the plugin may not read draws nothing and asks nothing more", async (t) => {
  const page = await block(t, { without: ["ui.blocks"] });
  await eventually(() => asked(page.mine, "block.get").length === 1, "it did not ask");
  await quiet();

  assert.equal(await page.figure.count(), 0);
  assert.deepEqual(
    page.mine.calls.map(({ method, refused }) => [method, refused]),
    [["block.get", "denied"]],
  );
});

test("the two light ways out share one drawing when the menu opens", async (t) => {
  const said = gate<{ source: string; opens: boolean; language: string }>();
  const page = await block(t, { answers: { "block.get": () => said.promise } });
  await page.mine.ask(page.frame, "look.changed", dark);
  said.resolve({ source: SEQUENCE, opens: true, language: "mermaid" });
  await page.drawn();

  await page.figure.hover();
  await page.exporting.click();
  await page.rows.nth(0).click();
  await eventually(() => asked(page.mine, "ui.save").length === 1, "nothing was saved");

  assert.deepEqual(
    (await lent(page.frame)).map(({ settings }) => settings.theme),
    ["dark", "default"],
  );
});
