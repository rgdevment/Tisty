import assert from "node:assert/strict";
import { test } from "node:test";
import { notesOf } from "../../src/core/board.ts";
import { wordsIn } from "../../src/words/index.ts";
import { eventually, idea, kept, mark, opened, wall } from "../ideas.ts";

const words = wordsIn("es");
const HEADINGS = ["2026-12-18 09:30 · teal", "2026-12-19 09:30 · coral", "2026-12-20 09:30 · lime"];
const [TEAL, CORAL, LIME] = HEADINGS as [string, string, string];
const BODY = wall(idea(TEAL, "Pan"), idea(CORAL, "Leche"), idea(LIME, "Huevos"));
const texts = (body: string) => notesOf(body).map(({ text }) => text);

test("a person jots an idea, orders the wall with the keyboard and clears one", async (t) => {
  const ideas = kept(BODY);
  const { frame, boxes, tool } = await opened(t, ideas, { language: "es" });
  await boxes.nth(2).waitFor();

  await frame.getByRole("button", { name: words.add }).click();
  await boxes.nth(3).waitFor();
  assert.equal(await boxes.nth(0).evaluate((one) => one === document.activeElement), true);
  await boxes.nth(0).pressSequentially("Café");
  await eventually(
    () => texts(ideas.sheet.text).join() === "Pan,Leche,Huevos,Café",
    "it is kept last",
  );

  await boxes.nth(0).press("Alt+ArrowDown");
  await eventually(
    () => texts(ideas.sheet.text).join() === "Pan,Leche,Café,Huevos",
    "it went down",
  );
  assert.equal(await boxes.nth(1).evaluate((one) => one === document.activeElement), true);
  await boxes.nth(1).press("End");
  await boxes.nth(1).pressSequentially(" solo");
  assert.equal(await boxes.nth(1).inputValue(), "Café solo");

  await tool(3, words.drop).click({ force: true });
  await eventually(() => texts(ideas.sheet.text).join() === "Leche,Café solo,Huevos", "it is gone");
});

test("a new idea left empty leaves nothing behind", async (t) => {
  const ideas = kept(BODY);
  const { frame, boxes } = await opened(t, ideas, { language: "es" });
  await frame.getByRole("button", { name: words.add }).click();
  await boxes.nth(3).waitFor();
  await boxes.nth(1).focus();
  await boxes.nth(3).waitFor({ state: "detached" });
  await eventually(() => ideas.sheet.text === BODY, "the sheet is as it was");
});

test("a note dragged over another takes its place", async (t) => {
  const ideas = kept(BODY);
  const { frame, notes } = await opened(t, ideas, { language: "es" });
  const middle = async (one: ReturnType<typeof notes.nth>) => {
    const box = await one.boundingBox();
    assert.ok(box);
    return [box.x + box.width / 2, box.y + box.height / 2] as const;
  };
  const from = await middle(notes.nth(0).locator(".when"));
  const to = await middle(notes.nth(1));
  const { mouse } = frame.page();
  await mouse.move(...from);
  await mouse.down();
  await mouse.move(...to, { steps: 4 });
  await frame.locator(".sticky[data-lifted]").waitFor();
  await mouse.up();
  await eventually(
    () => texts(ideas.sheet.text).join() === "Pan,Huevos,Leche",
    "it changed places",
  );
});

test("the ideas an assistant marked go together, once the person says so", async (t) => {
  const ideas = kept(BODY, [mark(TEAL, "Pan"), mark(LIME, "Huevos")]);
  const { frame, boxes } = await opened(t, ideas, { language: "es" });
  const drop = words.dropAll.replace("{{n}}", "2");
  await frame.locator(".bar").getByRole("button", { name: drop }).click();
  const dialog = frame.getByRole("dialog");
  assert.deepEqual(await dialog.getByRole("listitem").allTextContents(), ["«Pan»", "«Huevos»"]);
  await dialog.getByRole("button", { name: words.cancel }).click();
  await dialog.waitFor({ state: "detached" });
  assert.equal(await boxes.count(), 3);

  await frame.locator(".bar").getByRole("button", { name: drop }).click();
  await dialog.getByRole("button", { name: drop }).click();
  await eventually(() => texts(ideas.sheet.text).join() === "Leche", "both are gone");
  await frame.locator(".bar").waitFor({ state: "detached" });
  await eventually(() => ideas.sheet.marks.length === 0, "their marks go too");
});
