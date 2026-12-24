import assert from "node:assert/strict";
import { test } from "node:test";
import type { SheetChangedArgs } from "tisty-api";
import { lookIn } from "../../sdk/simulated.mjs";
import { asked, eventually, on, SHOWN, sheet, written } from "../diary.ts";

const turned = (doc: string | null): SheetChangedArgs => ({
  doc,
  title: "December",
  pageOfTitle: "Diary 2026",
  today: "2026-12-22",
  writable: true,
});

test("what is written is added to the diary, and the person stays when today is on the screen", async (t) => {
  const { mine, frame, text, send } = await sheet(t);
  await text.fill("It rained");
  await send.click();
  await frame.locator("textarea:placeholder-shown").waitFor();
  assert.deepEqual(
    mine.calls.filter(({ method }) => !/^(?:sheet\.resize|store\.)/.test(method)),
    [{ method: "docs.addEntry", args: { kind: "diary", text: "It rained" }, refused: null }],
  );
});

test("one entry is added though Tisty is late to answer, however often it is sent meanwhile", async (t) => {
  const { promise, resolve } = Promise.withResolvers<ReturnType<typeof written>>();
  const { mine, frame, text, send } = await sheet(t, {
    answers: { "docs.addEntry": () => promise },
  });
  await on(frame, "Windows");
  await text.fill("It rained");
  await send.click();
  await send.evaluate((one: HTMLElement) => one.click());
  await text.press("Control+Enter");
  resolve(written());

  await frame.locator("textarea:placeholder-shown").waitFor();
  await send.evaluate((one: HTMLElement) => one.click());
  await frame.waitForTimeout(200);
  assert.equal(asked(mine, "docs.addEntry").length, 1);
});

test("a stuck note is added as a note", async (t) => {
  const { mine, frame, text, send, stick } = await sheet(t);
  await stick.click();
  await text.fill("Bread");
  await send.click();
  await frame.locator("textarea:placeholder-shown").waitFor();
  assert.deepEqual(asked(mine, "docs.addEntry")[0]?.args, {
    kind: "diary",
    text: "Bread",
    note: true,
  });
});

test("writing from another month, or from a closed day, takes the person to today's page", async (t) => {
  const { mine, frame, text, send } = await sheet(t, {
    answers: { "docs.addEntry": written("today") },
  });
  const keep = async (said: string) => {
    await text.fill(said);
    await send.click();
    await frame.locator("textarea:placeholder-shown").waitFor();
    await frame.waitForTimeout(200);
  };
  const opened = () => asked(mine, "ui.open").map(({ args }) => args);

  await keep("One");
  await eventually(() => opened().length === 1, "today's page is opened");
  assert.deepEqual(opened(), [{ kind: "doc", id: "today" }]);

  await mine.ask(frame, "sheet.changed", turned("today"));
  await keep("Two");
  assert.equal(asked(mine, "docs.addEntry").length, 2);
  assert.equal(opened().length, 1);

  await mine.ask(frame, "sheet.changed", turned(null));
  await keep("Three");
  await eventually(() => opened().length === 2, "today's page is opened from a closed day");

  await mine.ask(frame, "sheet.changed", turned(SHOWN));
  await keep("Four");
  await eventually(() => opened().length === 3, "today's page is opened from another month");
});

test("Tisty is told how tall the page is, rounded up, each time that changes", async (t) => {
  const { mine, frame } = await sheet(t);
  const heights = () =>
    asked(mine, "sheet.resize").map(({ args }) => (args as { height: number }).height);
  const tall = (height: string) =>
    frame.locator("body > div").evaluate((box: HTMLElement, said) => {
      box.style.height = said;
    }, height);
  const toldLast = (height: number) =>
    eventually(() => heights().at(-1) === height, `Tisty is told ${height}, not ${heights()}`);

  const first = await frame
    .locator("body > div")
    .evaluate((box) => Math.ceil(box.getBoundingClientRect().height));
  await toldLast(first);

  await tall("61.2px");
  await toldLast(62);
  await tall("90.5px");
  await toldLast(91);
});

test("the page wears Tisty's colours and language, and changes with them without losing the words", async (t) => {
  const { mine, frame, text } = await sheet(t);
  const worn = () =>
    frame.evaluate(() => {
      const root = document.documentElement;
      return {
        ink: root.style.getPropertyValue("--tisty-ink"),
        urgent: root.style.getPropertyValue("--tisty-urgent"),
        theme: root.dataset.theme,
        scheme: root.style.colorScheme,
        lang: root.lang,
      };
    });
  assert.deepEqual(await worn(), {
    ink: "#808080",
    urgent: "#808080",
    theme: "light",
    scheme: "light",
    lang: "en",
  });

  await text.fill("half");
  const look = lookIn("fr");
  await mine.ask(frame, "look.changed", {
    ...look,
    theme: { ...look.theme, ink: "#111111" },
    urgent: "#cc0000",
    dark: true,
  });
  assert.deepEqual(await worn(), {
    ink: "#111111",
    urgent: "#cc0000",
    theme: "dark",
    scheme: "dark",
    lang: "fr",
  });
  assert.equal(await text.getAttribute("placeholder"), "Que s'est-il passé aujourd'hui ?");
  assert.equal(await text.inputValue(), "half");
});
