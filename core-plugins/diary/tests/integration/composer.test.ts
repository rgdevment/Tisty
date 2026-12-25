import assert from "node:assert/strict";
import { test } from "node:test";
import { lookIn, refuses } from "../../sdk/simulated.mjs";
import { NOTE_AT_MOST } from "../../src/core/entry.ts";
import { wordsIn } from "../../src/words/index.ts";
import { asked, eventually, on, saidOf, sheet, written } from "../diary.ts";

type Page = Awaited<ReturnType<typeof sheet>>;
const words = wordsIn("en");
const entries = (mine: Parameters<typeof asked>[0]) =>
  asked(mine, "docs.addEntry").map((one) => one.args);
const held = () => {
  const { promise, resolve } = Promise.withResolvers<ReturnType<typeof written>>();
  return { answers: { "docs.addEntry": () => promise }, end: () => resolve(written()) };
};

test("what was written is kept trimmed, and the box empties itself", async (t) => {
  const { mine, frame, text, send } = await sheet(t);
  assert.equal(await send.isDisabled(), true);
  await text.fill("  It rained  ");
  assert.equal(await send.isDisabled(), false);
  await send.click();

  await frame.locator("textarea:placeholder-shown").waitFor();
  assert.equal(await text.inputValue(), "");
  assert.deepEqual(entries(mine), [{ kind: "diary", text: "It rained" }]);
  assert.equal(await send.isDisabled(), true);
});

test("the box asks nothing of a form, which the frame of a plugin never sends", async (t) => {
  const { frame } = await sheet(t);
  assert.equal(await frame.locator("form, [type=submit]").count(), 0);
});

test("only blanks keep nothing, however they are sent", async (t) => {
  const { mine, frame, text, send } = await sheet(t);
  await on(frame, "Windows");
  await text.fill("   ");
  assert.equal(await send.isDisabled(), true);
  await send.evaluate((one: HTMLElement) => one.click());
  await text.press("Control+Enter");
  await frame.waitForTimeout(200);
  assert.deepEqual(entries(mine), []);
});

test("Ctrl+Enter keeps, and a plain Enter is left to the text", async (t) => {
  const { mine, frame, text } = await sheet(t);
  await on(frame, "Windows");
  await frame.evaluate(() => {
    const prevented: boolean[] = [];
    Object.assign(window, { prevented });
    window.addEventListener("keydown", (event) => {
      if (event.key === "Enter") prevented.push(event.defaultPrevented);
    });
  });
  const prevented = () => frame.evaluate(() => Reflect.get(window, "prevented") as boolean[]);

  await text.fill("One");
  await text.press("Enter");
  assert.deepEqual(await prevented(), [false]);
  assert.equal(await text.inputValue(), "One\n");
  await frame.waitForTimeout(200);
  assert.deepEqual(entries(mine), []);

  await text.press("Control+Enter");
  await frame.locator("textarea:placeholder-shown").waitFor();
  assert.deepEqual(await prevented(), [false, true]);
  assert.deepEqual(entries(mine), [{ kind: "diary", text: "One" }]);
});

test("on a Mac the command key and Enter keep, and Ctrl+Enter does not", async (t) => {
  const { mine, frame, text } = await sheet(t);
  await on(frame, "Macintosh");
  await text.fill("One");
  await text.press("Control+Enter");
  await frame.waitForTimeout(200);
  assert.deepEqual(entries(mine), []);

  await text.press("Meta+Enter");
  await frame.locator("textarea:placeholder-shown").waitFor();
  assert.deepEqual(entries(mine), [{ kind: "diary", text: "One" }]);
});

test("Enter alone sticks a note, on one line, and the box goes back to writing the day", async (t) => {
  const { mine, frame, text, stick } = await sheet(t);
  await text.fill("one\n two");
  await stick.click();
  assert.equal(await stick.getAttribute("aria-pressed"), "true");
  assert.equal(await text.inputValue(), "one two");
  assert.match((await text.getAttribute("placeholder")) ?? "", /140/);
  assert.equal(await text.evaluate((one) => document.activeElement === one), true);

  await text.press("Enter");
  await frame.locator('.stick[aria-pressed="false"]').waitFor();
  assert.deepEqual(entries(mine), [{ kind: "diary", text: "one two", note: true }]);
  assert.equal(await text.getAttribute("placeholder"), words.writing);
});

test("a note stops at what Tisty takes, and words of the day do not", async (t) => {
  const { mine, frame, text, stick } = await sheet(t);
  await stick.click();
  await text.pressSequentially("x".repeat(NOTE_AT_MOST - 1));
  await text.pressSequentially("yz");
  const most = `${"x".repeat(NOTE_AT_MOST - 1)}y`;
  assert.equal(await text.inputValue(), most);
  await text.press("Enter");
  await frame.locator("textarea:placeholder-shown").waitFor();
  assert.deepEqual(entries(mine), [{ kind: "diary", text: most, note: true }]);

  assert.equal(await text.getAttribute("maxlength"), null);
  await text.pressSequentially("x".repeat(NOTE_AT_MOST + 1));
  assert.equal((await text.inputValue()).length, NOTE_AT_MOST + 1);
});

test("words of the day turned into a note that is too long are not cut: the box says so", async (t) => {
  const { mine, text, stick, trouble } = await sheet(t, {
    answers: { "docs.addEntry": refuses("too-big") },
  });
  const long = "x".repeat(NOTE_AT_MOST + 60);
  await text.fill(long);
  await stick.click();
  assert.equal(await text.inputValue(), long);
  await text.press("Enter");

  await trouble.waitFor();
  assert.equal(await trouble.textContent(), words.reasons["too-big"]);
  assert.deepEqual(entries(mine), [{ kind: "diary", text: long, note: true }]);
  assert.equal(await text.inputValue(), long);
  assert.equal(await stick.getAttribute("aria-pressed"), "true");
});

test("why an entry was not kept goes once its words change", async (t) => {
  const { text, send, trouble } = await sheet(t, {
    answers: { "docs.addEntry": refuses("failed") },
  });
  await text.fill("It rained");
  await send.click();
  await trouble.waitFor();
  assert.equal(await trouble.textContent(), words.lost);

  await text.fill("");
  await trouble.waitFor({ state: "hidden" });
});

test("Escape leaves the note and keeps the words", async (t) => {
  const { text, stick } = await sheet(t);
  await stick.click();
  await text.fill("half a note");
  await text.press("Escape");
  assert.equal(await stick.getAttribute("aria-pressed"), "false");
  assert.equal(await text.inputValue(), "half a note");
});

test("a note that was not meant gives back every word and line", async (t) => {
  const { text, stick } = await sheet(t);
  const long = `one\n two ${"x".repeat(200)}`;
  await text.fill(long);
  await stick.click();
  assert.equal(await text.inputValue(), long.replace("\n ", " "));
  await stick.click();
  assert.equal(await text.inputValue(), long);
});

test("Enter keeps nothing while a word is still being composed", async (t) => {
  const { mine, frame, text, stick } = await sheet(t);
  await stick.click();
  await text.fill("か");
  await text.dispatchEvent("keydown", { key: "Enter", isComposing: true });
  await frame.waitForTimeout(200);
  assert.equal(await text.inputValue(), "か");
  assert.deepEqual(entries(mine), []);

  await text.press("Enter");
  await frame.locator("textarea:placeholder-shown").waitFor();
  assert.deepEqual(entries(mine), [{ kind: "diary", text: "か", note: true }]);
});

test("an entry is kept once however many times it is sent meanwhile", async (t) => {
  const tisty = held();
  const { mine, frame, text, send } = await sheet(t, { answers: tisty.answers });
  await on(frame, "Windows");
  await text.fill("One");
  await send.click();
  await send.evaluate((one: HTMLElement) => one.click());
  await text.press("Control+Enter");
  assert.equal(await send.isDisabled(), true);

  tisty.end();
  await frame.locator("textarea:placeholder-shown").waitFor();
  assert.equal(entries(mine).length, 1);
});

test("what was typed while the entry before was being kept stays in the box", async (t) => {
  const tisty = held();
  const { frame, text, send } = await sheet(t, { answers: tisty.answers });
  await text.fill("One");
  await send.click();
  await text.fill("One\nTwo");
  tisty.end();
  await frame.locator(".send:enabled").waitFor();
  assert.equal(await text.inputValue(), "Two");
});

test("words changed while they were being kept are not thrown away", async (t) => {
  const tisty = held();
  const { frame, text, send } = await sheet(t, { answers: tisty.answers });
  await text.fill("It rained");
  await send.click();
  await text.fill("Today: It rained");
  tisty.end();
  await frame.locator(".send:enabled").waitFor();
  assert.equal(await text.inputValue(), "Today: It rained");
});

test("what could not be kept stays where it was, says why, and is kept when sent again", async (t) => {
  let locked = true;
  const { frame, text, send, trouble } = await sheet(t, {
    answers: { "docs.addEntry": () => (locked ? refuses("locked")() : written()) },
  });
  await text.fill("One");
  await send.click();
  await trouble.waitFor();
  assert.equal(await trouble.textContent(), saidOf("locked"));
  assert.equal(await trouble.getAttribute("role"), "alert");
  assert.equal(await text.inputValue(), "One");

  locked = false;
  await send.click();
  await frame.locator("textarea:placeholder-shown").waitFor();
  assert.equal(await trouble.isHidden(), true);
});

test("the box and its buttons are named in the language Tisty turns to", async (t) => {
  const { mine, frame, text, send, stick } = await sheet(t);
  await mine.ask(frame, "look.changed", lookIn("es"));
  assert.equal(await text.getAttribute("placeholder"), "¿Qué pasó hoy?");
  assert.equal(await stick.getAttribute("aria-label"), "Pegar nota");
  assert.equal(await send.getAttribute("title"), "Guardar");
});

for (const [how, change] of [
  ["the note button", (page: Page) => page.stick.evaluate((one: HTMLElement) => one.click())],
  ["Escape", (page: Page) => page.text.press("Escape")],
] as const)
  test(`${how} changes nothing while a note is being kept`, async (t) => {
    const tisty = held();
    const page = await sheet(t, { answers: tisty.answers });
    await page.text.fill("one\n two");
    await page.stick.click();
    await page.text.press("Enter");
    await eventually(() => entries(page.mine).length === 1, "the note is being kept");

    await change(page);
    assert.equal(await page.stick.getAttribute("aria-pressed"), "true");
    assert.equal(await page.text.inputValue(), "one two");
    tisty.end();

    await page.frame.locator('.stick[aria-disabled="false"]').waitFor();
    assert.equal(await page.text.inputValue(), "");
    assert.deepEqual(entries(page.mine), [{ kind: "diary", text: "one two", note: true }]);
  });

test("Enter and Escape that end a composed word, as Safari tells them, keep nothing and leave no note", async (t) => {
  const { mine, frame, text, stick } = await sheet(t);
  await stick.click();
  await text.fill("か");
  for (const key of ["Enter", "Escape"])
    await text.evaluate((box, name) => {
      const event = new KeyboardEvent("keydown", { key: name, bubbles: true, cancelable: true });
      Object.defineProperty(event, "keyCode", { get: () => 229 });
      box.dispatchEvent(event);
    }, key);
  await frame.waitForTimeout(200);

  assert.equal(await stick.getAttribute("aria-pressed"), "true");
  assert.equal(await text.inputValue(), "か");
  assert.deepEqual(entries(mine), []);
});

for (const isNote of [true, false])
  test(`${isNote ? "a note" : "an entry"} that Tisty calls invalid is told as not kept`, async (t) => {
    const { text, send, stick, trouble } = await sheet(t, {
      answers: { "docs.addEntry": refuses("invalid") },
    });
    if (isNote) await stick.click();
    await text.fill("It rained");
    await send.click();

    await trouble.waitFor();
    assert.equal(await trouble.textContent(), words.lost);
    assert.equal(await text.inputValue(), "It rained");
  });
