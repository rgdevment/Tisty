import assert from "node:assert/strict";
import { type TestContext, test } from "node:test";
import type { Frame } from "playwright-core";
import { refuses } from "../../sdk/simulated.mjs";
import { wordsIn } from "../../src/words/index.ts";
import { asked, eventually, pageOf, sheet, written } from "../diary.ts";

const words = wordsIn("en");

/** The place the diary has of its own, which outlives its pages. */
function place(first?: unknown) {
  const has = new Map<string, unknown>(first === undefined ? [] : [["draft", first]]);
  return {
    has,
    draft: () => (has.get("draft") as { text: string } | undefined)?.text,
    answers: {
      "store.get": ({ key }: { key: string }) => ({ value: has.get(key) ?? null }),
      "store.set": ({ key, value }: { key: string; value: unknown }) => {
        has.set(key, value);
        return null;
      },
      "store.delete": ({ key }: { key: string }) => ({ deleted: has.delete(key) }),
      "store.list": () => ({ items: [...has.keys()], next: null }),
    },
  };
}

async function diary(t: TestContext, mine = place(), answers = {}) {
  const page = await sheet(t, { answers: { ...mine.answers, ...answers } });
  return { ...page, has: mine.has, draft: mine.draft };
}

const again = async ({ mine }: Awaited<ReturnType<typeof diary>>) => {
  return pageOf(await mine.open("sheet.html"));
};
const turn = (frame: Frame, to: "focus" | "blur") =>
  frame.evaluate((what) => void window.dispatchEvent(new Event(what)), to);
const shows = (page: { text: ReturnType<typeof pageOf>["text"] }, what: string) =>
  eventually(async () => (await page.text.inputValue()) === what, `it shows ${what}`);

test("what is written and not sent is there when the diary is opened again, a note as a note", async (t) => {
  const first = await diary(t);
  await first.stick.click();
  await first.text.fill("Bread");
  await eventually(() => first.draft() === "Bread", "the draft is kept");

  const next = await again(first);
  await shows(next, "Bread");
  assert.equal(await next.stick.getAttribute("aria-pressed"), "true");
  assert.equal(asked(first.mine, "docs.addEntry").length, 0);
});

test("it is kept after a pause and not at each key", async (t) => {
  const { mine, text, draft } = await diary(t);
  await text.pressSequentially("It rained all day", { delay: 20 });
  await eventually(() => draft() === "It rained all day", "the draft is kept");
  assert.equal(asked(mine, "store.set").length, 1);
});

test("the last words are kept before the page answers that it may go", async (t) => {
  const mine = place();
  const first = await diary(t, mine);
  await first.text.fill("The very last words");
  await first.mine.ask(first.frame, "ping", {});
  assert.equal(mine.draft(), "The very last words");
});

test("the last words are kept as the person goes elsewhere", async (t) => {
  const { frame, text, draft } = await diary(t);
  await text.fill("The very last words");
  await turn(frame, "blur");
  await eventually(() => draft() === "The very last words", "the draft is kept");
});

test("the last words are kept though Tisty is too busy to read what was kept", async (t) => {
  const mine = place();
  let isBusy = false;
  const first = await diary(t, mine, {
    "store.get": (asks: { key: string }) =>
      isBusy ? new Promise(() => {}) : mine.answers["store.get"](asks),
  });
  await first.text.fill("Rain");
  await eventually(() => first.draft() === "Rain", "the draft is kept");
  isBusy = true;
  await first.text.fill("The very last words");
  await turn(first.frame, "blur");
  await first.mine.ask(first.frame, "ping", {});
  assert.equal(mine.draft(), "The very last words");
});

for (const [how, answers] of [
  ["never answers", () => new Promise(() => {})],
  ["fails", refuses("failed")],
] as const) {
  test(`words written where the draft's reading ${how} are kept apart, and joined when it can be read`, async (t) => {
    const mine = place({ text: "Yesterday", note: false });
    let isOut = true;
    const first = await diary(t, mine, {
      "store.get": (asks: { key: string }) => (isOut ? answers() : mine.answers["store.get"](asks)),
    });
    await first.text.fill("Rain");
    await first.mine.ask(first.frame, "ping", {});
    assert.equal(mine.draft(), "Yesterday");
    assert.equal(mine.has.size, 2);

    isOut = false;
    const next = await again(first);
    await shows(next, "Yesterday\nRain");
    await eventually(() => mine.has.size === 1, "only the draft is left");
    assert.equal(mine.draft(), "Yesterday\nRain");

    await turn(first.frame, "focus");
    await shows(first, "Yesterday\nRain");
    await first.mine.ask(first.frame, "ping", {});
    assert.equal(mine.draft(), "Yesterday\nRain");
    assert.equal(mine.has.size, 1);
  });

  test(`words written where the draft's reading ${how} do not come back once another page sent them`, async (t) => {
    const mine = place();
    let isOut = true;
    const first = await diary(t, mine, {
      "store.get": (asks: { key: string }) => (isOut ? answers() : mine.answers["store.get"](asks)),
    });
    await first.text.fill("Rain");
    await first.mine.ask(first.frame, "ping", {});

    isOut = false;
    const next = await again(first);
    await shows(next, "Rain");
    await next.send.click();
    await eventually(() => mine.has.size === 0, "nothing is left");
    isOut = true;
    await first.mine.ask(first.frame, "ping", {});
    assert.equal(mine.has.size, 0);

    isOut = false;
    await turn(first.frame, "focus");
    await shows(first, "");
    await first.mine.ask(first.frame, "ping", {});
    assert.equal(mine.has.size, 0);
  });
}

test("words kept apart never come back once they are sent, though letting them go failed at first", async (t) => {
  const mine = place();
  let [isOut, isStuck] = [true, true];
  const first = await diary(t, mine, {
    "store.get": (asks: { key: string }) =>
      isOut ? refuses("failed")() : mine.answers["store.get"](asks),
    "store.delete": (asks: { key: string }) =>
      isStuck ? refuses("failed")() : mine.answers["store.delete"](asks),
  });
  await first.text.fill("Rain");
  await first.mine.ask(first.frame, "ping", {});
  assert.equal(mine.has.size, 1);

  isOut = false;
  await turn(first.frame, "blur");
  await eventually(() => mine.draft() === "Rain", "the draft is kept");
  isStuck = false;
  await first.send.click();
  await eventually(() => mine.has.size === 0, "nothing is left");
  const next = await again(first);
  await first.mine.ask(next.frame, "ping", {});
  assert.equal(await next.text.inputValue(), "");
});

test("what was kept apart stays there when it may not be listed, and the draft is used as ever", async (t) => {
  const mine = place({ text: "Yesterday", note: false });
  mine.has.set("draft-apart", { text: "Rain", note: false });
  const { text, draft } = await diary(t, mine, { "store.list": refuses("denied") });
  await shows({ text }, "Yesterday");
  await text.fill("Yesterday and today");
  await eventually(() => draft() === "Yesterday and today", "the draft is kept");
  assert.equal(mine.has.has("draft-apart"), true);
});

test("words kept apart are looked for again when they could not be listed", async (t) => {
  const mine = place({ text: "Yesterday", note: false });
  mine.has.set("draft-apart", { text: "Rain", note: false });
  let isOut = true;
  const page = await diary(t, mine, {
    "store.list": () => (isOut ? refuses("failed")() : mine.answers["store.list"]()),
  });
  await shows(page, "Yesterday");
  await page.mine.ask(page.frame, "ping", {});
  isOut = false;
  await turn(page.frame, "focus");
  await shows(page, "Yesterday\nRain");
  await eventually(() => mine.has.size === 1, "only the draft is left");
});

test("words kept apart that the draft already holds are not shown twice", async (t) => {
  const mine = place({ text: "Rain", note: false });
  mine.has.set("draft-apart", { text: "Rain", note: false });
  const { text } = await diary(t, mine);
  await eventually(() => mine.has.size === 1, "only the draft is left");
  assert.equal(await text.inputValue(), "Rain");
  assert.equal(mine.draft(), "Rain");
});

test("words typed behind a look that never answers are kept before the page goes", async (t) => {
  const mine = place();
  let isOut = false;
  const {
    frame,
    text,
    mine: tisty,
  } = await diary(t, mine, {
    "store.get": (asks: { key: string }) =>
      isOut ? new Promise(() => {}) : mine.answers["store.get"](asks),
  });
  await tisty.ask(frame, "ping", {});
  isOut = true;
  await turn(frame, "focus");
  await text.fill("Rain");
  await turn(frame, "blur");
  await tisty.ask(frame, "ping", {});
  assert.equal(mine.draft(), "Rain");
});

test("with nothing left to keep, Tisty is answered without a reading", async (t) => {
  const { frame, text, draft, mine } = await diary(t);
  await text.fill("Rain");
  await eventually(() => draft() === "Rain", "the draft is kept");
  await mine.ask(frame, "ping", {});
  const read = asked(mine, "store.get").length;
  await mine.ask(frame, "ping", {});
  assert.equal(asked(mine, "store.get").length, read);
});

test("a page that cannot keep its draft still answers that it may go", async (t) => {
  const first = await diary(t, place(), { "store.set": () => new Promise(() => {}) });
  await first.text.fill("Rain");
  assert.equal((await first.mine.ask(first.frame, "ping", {})).ok, true);
});

test("nothing is left once it is sent, nor once the box is emptied", async (t) => {
  const { text, send, frame, draft, has } = await diary(t);
  await text.fill("Rain");
  await eventually(() => draft() === "Rain", "the draft is kept");
  await send.click();
  await frame.locator("textarea:placeholder-shown").waitFor();
  await eventually(() => has.size === 0, "the draft is gone");

  await text.fill("Not that");
  await eventually(() => draft() === "Not that", "the draft is kept");
  await text.fill("");
  await eventually(() => has.size === 0, "the draft is gone");
});

test("nothing is left of an entry on its way when the page goes before the answer", async (t) => {
  const { mine, text, send, draft, has } = await diary(t, place(), {
    "docs.addEntry": () => new Promise(() => {}),
  });
  await text.fill("Rain");
  await eventually(() => draft() === "Rain", "the draft is kept");
  await send.click();
  await eventually(() => has.size === 0, "the draft is gone");
  assert.equal(asked(mine, "docs.addEntry").length, 1);
});

test("what is typed while an entry goes is the draft, without the entry", async (t) => {
  const { promise, resolve } = Promise.withResolvers<ReturnType<typeof written>>();
  const { text, send, draft } = await diary(t, place(), { "docs.addEntry": () => promise });
  await text.fill("Rain");
  await send.click();
  await text.pressSequentially(" and sun");
  await eventually(() => draft() === "and sun", "only what was typed since is kept");
  resolve(written());
  await shows({ text }, "and sun");
  assert.equal(draft(), "and sun");
});

test("an entry that is refused is still the draft", async (t) => {
  const first = await diary(t, place(), { "docs.addEntry": refuses("failed") });
  await first.text.fill("Rain");
  await first.send.click();
  await first.trouble.filter({ hasText: words.lost }).waitFor();
  await eventually(() => first.draft() === "Rain", "the draft is kept");
  await shows(await again(first), "Rain");
});

test("a second page of the diary goes on from the draft of the first, and hears that it was sent", async (t) => {
  const first = await diary(t);
  const second = await again(first);
  await first.text.fill("Rain");
  await turn(first.frame, "blur");
  await eventually(() => first.draft() === "Rain", "the draft is kept");

  await turn(second.frame, "focus");
  await shows(second, "Rain");
  await second.text.fill("Rain and sun");
  await turn(second.frame, "blur");
  await eventually(() => first.draft() === "Rain and sun", "the draft is kept");
  await turn(first.frame, "focus");
  await shows(first, "Rain and sun");

  await second.send.click();
  await eventually(() => first.has.size === 0, "the draft is gone");
  await turn(first.frame, "focus");
  await shows(first, "");
});

const KEPT = {
  "after a pause": async () => {},
  "as the person goes elsewhere": ({ frame }) => turn(frame, "blur"),
  "as Tisty asks whether the page is there": ({ frame, mine }) => mine.ask(frame, "ping", {}),
} satisfies Record<
  string,
  (page: Pick<Awaited<ReturnType<typeof diary>>, "frame" | "mine">) => unknown
>;
for (const [how, keeps] of Object.entries(KEPT)) {
  test(`two pages written at once lose nothing, kept ${how}`, async (t) => {
    const first = await diary(t);
    const second = await again(first);
    await second.text.focus();
    // It answers once it has read, when there is nothing to find yet.
    await first.mine.ask(second.frame, "ping", {});
    await first.text.fill("Rain");
    await eventually(() => first.draft() === "Rain", "the draft is kept");
    // Not with fill, which brings the focus again.
    await second.frame.page().keyboard.insertText("Sun");
    await keeps({ frame: second.frame, mine: first.mine });
    await shows(second, "Rain\nSun");
    await eventually(() => first.draft() === "Rain\nSun", "both are kept");
  });
}

test("a page sending its entry leaves the words another page kept", async (t) => {
  const mine = place({ text: "Rain", note: false });
  const page = await diary(t, mine);
  await shows(page, "Rain");
  mine.has.set("draft", { text: "Rain\nSun", note: false });
  // Without the click of a pointer, which brings the focus and has the page read first.
  await page.send.evaluate((button: HTMLButtonElement) => button.click());
  await shows(page, "Rain\nSun");
  const [sent] = asked(page.mine, "docs.addEntry");
  assert.equal((sent?.args as { text?: string } | null)?.text, "Rain");
  assert.equal(mine.draft(), "Rain\nSun");
});

test("a page that read once still keeps its words when it can read no more", async (t) => {
  const mine = place();
  let refusing = false;
  const { frame, text, trouble, draft } = await diary(t, mine, {
    "store.get": (asks: { key: string }) =>
      refusing ? refuses("failed")() : mine.answers["store.get"](asks),
  });
  await text.fill("Rain");
  await eventually(() => draft() === "Rain", "the draft is kept");
  refusing = true;
  await text.fill("Rain and sun");
  await turn(frame, "blur");
  await eventually(() => draft() === "Rain and sun", "it is kept");
  assert.equal(await trouble.isHidden(), true);
});

for (const [why, said] of [
  ["too-big", words.draftReasons["too-big"]],
  ["full", words.draftReasons.full],
  ["busy", words.draftLost],
  ["failed", words.draftLost],
] as const) {
  test(`a draft refused as ${why} is said, and its words stay on the screen`, async (t) => {
    const mine = place();
    let refusing = true;
    const { text, trouble } = await diary(t, mine, {
      "store.set": (asks: { key: string; value: unknown }) =>
        refusing ? refuses(why)() : mine.answers["store.set"](asks),
    });
    await text.fill("Rain");
    await trouble.filter({ hasText: said }).waitFor();
    assert.equal(await text.inputValue(), "Rain");

    refusing = false;
    await text.fill("Sun");
    await trouble.waitFor({ state: "hidden" });
  });
}

test("without the place to keep it, the diary is written as ever and says nothing of it", async (t) => {
  const { mine, frame, text, send, trouble } = await sheet(t, { without: ["store.own"] });
  await text.fill("Rain");
  await eventually(() => asked(mine, "store.get").length > 1, "it is tried");
  await frame.waitForTimeout(100);
  assert.equal(await trouble.isHidden(), true);
  await send.click();
  await frame.locator("textarea:placeholder-shown").waitFor();
  assert.equal(asked(mine, "docs.addEntry").length, 1);
});

test("what was kept and is no draft leaves the box empty", async (t) => {
  const { mine, text } = await diary(t, place(["what is this"]));
  await eventually(() => asked(mine, "store.get").length > 0, "it is read");
  assert.equal(await text.inputValue(), "");
});

test("a draft that could not be forgotten is not said to be lost, since the box is empty", async (t) => {
  const { mine, frame, text, trouble } = await diary(t, place({ text: "Rain", note: false }), {
    "store.delete": refuses("denied"),
  });
  await shows({ text }, "Rain");
  await text.fill("");
  await eventually(() => asked(mine, "store.delete").length > 0, "it is tried");
  await frame.waitForTimeout(100);
  assert.equal(await trouble.isHidden(), true);
});

test("a draft that may not be kept is not nagged about", async (t) => {
  const { mine, frame, text, trouble } = await diary(t, place(), {
    "store.set": refuses("denied"),
  });
  await text.fill("Rain");
  await eventually(() => asked(mine, "store.set").length > 0, "it is tried");
  await frame.waitForTimeout(100);
  assert.equal(await trouble.isHidden(), true);
});

test("a draft that could not be read is never written over, and comes back once it can", async (t) => {
  const mine = place({ text: "Yesterday", note: false });
  let refusing = true;
  const { frame, text, trouble, draft } = await diary(t, mine, {
    "store.get": (asks: { key: string }) =>
      refusing ? refuses("failed")() : mine.answers["store.get"](asks),
  });
  await text.fill("Rain");
  await turn(frame, "blur");
  await trouble.filter({ hasText: words.draftLost }).waitFor();
  assert.equal(draft(), "Yesterday");

  refusing = false;
  await turn(frame, "blur");
  await shows({ text }, "Yesterday\nRain");
  await eventually(() => draft() === "Yesterday\nRain", "both are kept");
  assert.equal(await trouble.isHidden(), true);
});

test("a draft found while an entry goes never takes the place of the entry", async (t) => {
  const mine = place();
  const old = { text: "Old", note: false };
  const read = Promise.withResolvers<{ value: unknown }>();
  const entry = Promise.withResolvers<void>();
  let late = false;
  const page = await diary(t, mine, {
    "store.get": (asks: { key: string }) => (late ? read.promise : mine.answers["store.get"](asks)),
    "docs.addEntry": () => entry.promise.then(refuses("failed")),
  });
  await eventually(() => asked(page.mine, "store.get").length > 0, "it is read");
  late = true;
  mine.has.set("draft", old);
  await turn(page.frame, "focus");
  await page.text.fill("Rain");
  await page.send.click();
  read.resolve({ value: old });
  await page.frame.waitForTimeout(200);
  assert.equal(await page.text.inputValue(), "Rain");

  entry.resolve();
  await page.trouble.filter({ hasText: words.lost }).waitFor();
  await shows(page, "Old\nRain");
  await eventually(() => page.draft() === "Old\nRain", "both are kept");
});
