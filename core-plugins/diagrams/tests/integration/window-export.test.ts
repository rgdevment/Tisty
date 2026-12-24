import assert from "node:assert/strict";
import { test } from "node:test";
import { refuses } from "../../sdk/simulated.mjs";
import { en } from "../../src/words/en.ts";
import {
  argsOf,
  asked,
  diagramWindow,
  eventually,
  lent,
  quiet,
  SEQUENCE,
  said,
} from "../diagrams.ts";

const MINE = `${SEQUENCE}  B->>A: adios\n`;
const ER =
  "erDiagram\n  cliente {\n    int id PK\n  }\n  pedido {\n    int id PK\n  }\n  cliente ||--o{ pedido : hace\n";
const dark = async (page: Awaited<ReturnType<typeof diagramWindow>>) => {
  const { lookIn } = await import("../../sdk/simulated.mjs");
  await page.mine.ask(page.frame, "look.changed", { ...lookIn("en"), dark: true });
};
const where = (page: Awaited<ReturnType<typeof diagramWindow>>) =>
  page.menu.evaluate((card) => ({
    left: (card as HTMLElement).style.left,
    top: (card as HTMLElement).style.top,
    wide: (card as HTMLElement).offsetWidth,
    room: innerWidth,
  }));
const press = (page: Awaited<ReturnType<typeof diagramWindow>>, key: string) =>
  page.frame.locator("body").evaluate((body, name) => {
    const event = new KeyboardEvent("keydown", { key: name, bubbles: true, cancelable: true });
    body.dispatchEvent(event);
    return event.defaultPrevented;
  }, key);
const at = (page: Awaited<ReturnType<typeof diagramWindow>>) =>
  page.frame.locator('[role="menuitem"].at').textContent();

test("every way out is offered where Tisty says its Export button is", async (t) => {
  const page = await diagramWindow(t);

  await page.exporting(120);

  assert.equal(await page.menu.getAttribute("aria-label"), en.export);
  assert.equal(await page.rows.count(), 7);
  const placed = await where(page);
  assert.deepEqual([placed.left, placed.top], ["120px", "0px"]);
  await press(page, "Escape");
});

for (const left of [-30, 5_000])
  test(`the menu stays inside the window when asked at ${left}`, async (t) => {
    const page = await diagramWindow(t);

    await page.exporting(left);

    const placed = await where(page);
    assert.equal(placed.left, `${left < 0 ? 8 : placed.room - placed.wide - 8}px`);
    await press(page, "Escape");
  });

for (const [how, close] of [
  ["Escape", (page) => press(page, "Escape")],
  ["Tab", (page) => press(page, "Tab")],
  ["a choice", (page) => page.row(en.svg).click()],
] as [string, (page: Awaited<ReturnType<typeof diagramWindow>>) => Promise<unknown>][])
  test(`${how} closes the menu and gives the keys back to Tisty`, async (t) => {
    const page = await diagramWindow(t);
    const { closed, answer } = await page.exporting();
    assert.deepEqual(closed, []);

    await close(page);
    await answer;

    assert.equal(await page.menu.count(), 0);
    assert.deepEqual(closed, [{ back: true }]);
  });

test("one menu stays when asked again with the first still open", async (t) => {
  const page = await diagramWindow(t);
  const first = await page.exporting(40);
  const second = await page.exporting(60);
  await first.answer;

  assert.equal(await page.menu.count(), 1);
  assert.deepEqual(first.closed, [{ back: false }]);
  assert.deepEqual(second.closed, []);
  await press(page, "Escape");
});

for (const [how, close] of [
  ["a press outside", (page) => page.text.dispatchEvent("pointerdown")],
  [
    "the window losing the keys",
    (page) => page.frame.evaluate(() => window.dispatchEvent(new Event("blur"))),
  ],
] as [string, (page: Awaited<ReturnType<typeof diagramWindow>>) => Promise<unknown>][])
  test(`${how} closes the menu and leaves the keys where they are`, async (t) => {
    const page = await diagramWindow(t);
    const { closed, answer } = await page.exporting();

    await close(page);
    await answer;

    assert.equal(await page.menu.count(), 0);
    assert.deepEqual(closed, [{ back: false }]);
  });

test("the menu is walked with arrows and chosen with Enter heard anywhere in the page", async (t) => {
  const page = await diagramWindow(t);
  await page.exporting();
  const blur = () => page.frame.evaluate(() => (document.activeElement as HTMLElement).blur());
  await blur();

  assert.equal(await press(page, "ArrowDown"), true);
  assert.equal(await at(page), en.pngLight);
  await press(page, "End");
  assert.equal(await at(page), en.copyImage);
  await press(page, "Home");
  assert.equal(await at(page), en.pngClear);
  await blur();
  await press(page, "Enter");

  assert.equal(await page.menu.count(), 0);
  await eventually(() => asked(page.mine, "ui.save").length === 1, "nothing was saved");
  assert.equal(argsOf(page.mine, "ui.save")[0].kind, "png");
});

test("no keys are heard once the menu is gone", async (t) => {
  const page = await diagramWindow(t);
  const { answer } = await page.exporting();
  await press(page, "Escape");
  await answer;

  assert.equal(await press(page, "ArrowDown"), false);
});

test("a file is saved with no name of its own, and saying so is left to Tisty", async (t) => {
  const page = await diagramWindow(t);
  await page.exporting();

  await page.row(en.svg).click();

  await eventually(() => asked(page.mine, "ui.save").length === 1, "nothing was saved");
  const [file] = argsOf<{ kind: string; text: string }>(page.mine, "ui.save");
  assert.deepEqual(Object.keys(file).sort(), ["kind", "text"]);
  assert.equal(file.kind, "svg");
  assert.match(file.text, /<svg/);
  await quiet();
  assert.ok(!((await page.frame.locator("body").textContent()) ?? "").includes(en.exported));
  assert.equal(await page.alert.count(), 0);
});

test("a failed export is said only while the text is the one it was of", async (t) => {
  const page = await diagramWindow(t, { answers: { "ui.save": refuses("failed") } });
  await page.exporting();

  await page.row(en.svg).click();
  await page.alert.waitFor();
  assert.equal(await page.alert.textContent(), en.notWritten);

  await page.text.fill(MINE);
  await page.alert.waitFor({ state: "detached" });
});

test("a failed export is said no more once the person exports again", async (t) => {
  const page = await diagramWindow(t, { answers: { "ui.save": refuses("failed") } });
  await page.exporting();
  await page.row(en.svg).click();
  await page.alert.waitFor();

  await page.exporting();

  await page.alert.waitFor({ state: "detached" });
  await press(page, "Escape");
});

test("the picture of the theme it is in is copied, and saying so is left to Tisty", async (t) => {
  const page = await diagramWindow(t);
  await dark(page);
  await page.exporting();

  await page.row(en.copyImage).click();

  await eventually(() => asked(page.mine, "ui.copy").length === 1, "nothing was copied");
  const [copy] = argsOf<{ png: string }>(page.mine, "ui.copy");
  assert.deepEqual(Object.keys(copy), ["png"]);
  assert.match(copy.png, /lent dark/);
  await quiet();
  assert.ok(!((await page.frame.locator("body").textContent()) ?? "").includes(en.copiedImage));
});

test("the text as it stands when asked is exported, not the one the window opened with", async (t) => {
  const page = await diagramWindow(t);
  await page.text.fill(MINE);
  await page.saveable(true);

  await page.exporting();
  await page.row(en.svg).click();

  await eventually(() => asked(page.mine, "ui.save").length === 1, "nothing was saved");
  assert.match(argsOf<{ text: string }>(page.mine, "ui.save")[0].text, /adios/);
  assert.ok((await lent(page.frame)).some(({ source }) => source.includes("adios")));
});

test("what the studio asks to copy is copied as the words it is, and nothing else", async (t) => {
  const page = await diagramWindow(t, { source: ER });

  await page.frame.getByRole("button", { name: "Copy as SQL" }).click();

  await eventually(() => asked(page.mine, "ui.copy").length === 1, "nothing was copied");
  const [copy] = argsOf<{ text: string }>(page.mine, "ui.copy");
  assert.deepEqual(Object.keys(copy), ["text"]);
  assert.match(copy.text, /CREATE TABLE/i);
});

for (const [what, row] of [
  ["saved", en.svg],
  ["copied", en.copyImage],
] as const)
  test(`a text that draws nothing is said to draw nothing when ${what}`, async (t) => {
    const page = await diagramWindow(t, { source: "sequenceDiagram\n  unreadable\n" });
    await page.exporting();

    await page.row(row).click();

    await page.alert.waitFor();
    assert.equal(await page.alert.textContent(), en.notDrawn);
    assert.equal(asked(page.mine, "ui.save").length + asked(page.mine, "ui.copy").length, 0);
  });

test("a refused copy is said not to have worked", async (t) => {
  const page = await diagramWindow(t, { without: ["ui.copy"] });
  await page.exporting();

  await page.row(en.copyImage).click();

  await page.alert.waitFor();
  assert.equal(await page.alert.textContent(), said("denied"));
});
