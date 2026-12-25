import assert from "node:assert/strict";
import { test } from "node:test";
import type { DocCard } from "tisty-api";
import { lookIn, refuses } from "../../sdk/simulated.mjs";
import { wordsIn } from "../../src/words/index.ts";
import {
  args,
  asked,
  BREAD,
  doc,
  eventually,
  kept,
  MILK,
  mark,
  opened,
  SHOWN,
  TWO,
  wall,
} from "../ideas.ts";

const words = wordsIn("en");

test("docs.get answered: the ideas hang, the newest first", async (t) => {
  const { boxes, frame } = await opened(t, kept(TWO));
  await boxes.nth(1).waitFor();
  assert.deepEqual(
    await boxes.evaluateAll((all) => all.map((one) => (one as HTMLTextAreaElement).value)),
    ["Milk", "Bread"],
  );
  assert.equal(await frame.locator("main").getAttribute("aria-busy"), null);
});

test("docs.get denied: the page says why, and hangs nothing", async (t) => {
  const { trouble, notes } = await opened(t, kept(TWO), { without: ["docs.read"] });
  assert.ok((await trouble.textContent())?.startsWith(`${words.unread}. `));
  assert.equal(await notes.count(), 0);
});

test("the page says it is reading, and then that there is nothing", async (t) => {
  const ideas = kept(wall());
  const { promise, resolve } = Promise.withResolvers<void>();
  const { frame } = await opened(t, ideas, {
    answers: { "docs.get": () => promise.then(ideas.answers["docs.get"]) },
  });
  await frame.getByText(words.loading).waitFor();
  assert.equal(await frame.locator("main").getAttribute("aria-busy"), "true");
  resolve();
  await frame.getByText(words.none).waitFor();
  assert.equal(await frame.getByText(words.loading).count(), 0);
});

test("a reading that fails keeps what was read, and says so", async (t) => {
  let works = true;
  const ideas = kept(TWO);
  const { boxes, trouble, changed } = await opened(t, ideas, {
    answers: { "docs.get": () => (works ? ideas.answers["docs.get"]() : refuses("failed")()) },
  });
  await boxes.nth(1).waitFor();
  works = false;
  await changed();
  await trouble.getByText(words.unread).waitFor();
  assert.equal(await boxes.count(), 2);

  works = true;
  await changed();
  await trouble.waitFor({ state: "detached" });
});

test("a first reading that fails can be tried again, and each failure is told", async (t) => {
  let works = false;
  const ideas = kept(TWO);
  const { mine, frame, boxes, trouble } = await opened(t, ideas, {
    answers: { "docs.get": () => (works ? ideas.answers["docs.get"]() : refuses("failed")()) },
  });
  await trouble.getByText(words.unread).waitFor();
  await trouble.evaluate((one) => {
    new MutationObserver(() => {
      one.dataset.told = "again";
    }).observe(one, { childList: true });
  });
  const retry = frame.getByRole("button", { name: words.retry });
  await retry.click();
  await frame.locator('[role="alert"][data-told="again"]').waitFor();
  assert.equal(asked(mine, "docs.get").length, 2);

  works = true;
  await retry.click();
  await boxes.nth(1).waitFor();
  assert.equal(await trouble.count(), 0);
  assert.equal(await retry.count(), 0);
});

test("only a reading that failed can be tried again", async (t) => {
  const { frame, boxes, trouble } = await opened(t, kept(TWO), { without: ["docs.write"] });
  await boxes.nth(1).fill("Brown bread");
  await trouble.waitFor();
  assert.equal(await frame.getByRole("button", { name: words.retry }).count(), 0);
});

test("docs.update answered: what is written is held at once, and kept after a pause", async (t) => {
  const ideas = kept(TWO);
  const { mine, boxes } = await opened(t, ideas);
  await boxes.nth(1).fill("Brown bread");
  await eventually(() => asked(mine, "sheet.hold").length > 0, "it is held");
  assert.equal(asked(mine, "docs.update").length, 0);
  await eventually(() => ideas.sheet.text === TWO.replace("Bread", "Brown bread"), "it is kept");
});

test("docs.update denied: the page says so, and the words stay in the note", async (t) => {
  const { mine, boxes, trouble } = await opened(t, kept(TWO), { without: ["docs.write"] });
  await boxes.nth(1).fill("Brown bread");
  await trouble.waitFor();
  assert.equal(asked(mine, "docs.update").at(-1)?.refused, "denied");
  assert.equal(await boxes.nth(1).inputValue(), "Brown bread");
});

test("sheet.hold denied: what is written is kept all the same", async (t) => {
  const ideas = kept(TWO);
  const { mine, boxes, trouble } = await opened(t, ideas, {
    answers: { "sheet.hold": refuses("denied") },
  });
  await boxes.nth(1).fill("Brown bread");
  await eventually(() => ideas.sheet.text === TWO.replace("Bread", "Brown bread"), "it is kept");
  assert.equal(asked(mine, "sheet.hold")[0]?.refused, "denied");
  assert.equal(await trouble.count(), 0);
});

test("what someone else wrote meanwhile stays, with what the person writes", async (t) => {
  const ideas = kept(TWO);
  const { boxes } = await opened(t, ideas);
  await boxes.nth(1).fill("Brown bread");
  ideas.write(TWO.replace("Milk", "Oat milk"));
  const both = TWO.replace("Milk", "Oat milk").replace("Bread", "Brown bread");
  await eventually(() => ideas.sheet.text === both, "both changes are kept");
  assert.equal(await boxes.nth(0).inputValue(), "Oat milk");
});

test("docs.moveEntry and ui.open answered: an idea becomes a task, which opens", async (t) => {
  const { mine, frame, boxes, tool } = await opened(t, kept(TWO));
  await tool(0, words.task).click({ force: true });
  await frame.getByRole("status").waitFor();
  assert.equal(await boxes.count(), 1);
  const [{ doc, heading, text, kind }] = args(mine, "docs.moveEntry") as Record<string, unknown>[];
  assert.deepEqual([doc, heading, text, kind], [SHOWN, MILK, "Milk", "task"]);

  await frame.getByRole("button", { name: words.seeTask }).click();
  await eventually(() => asked(mine, "ui.open").length > 0, "it is opened");
  assert.deepEqual(args(mine, "ui.open"), [{ kind: "task", id: "made" }]);
});

test("docs.moveEntry denied: the idea stays, and the page says why", async (t) => {
  const { mine, boxes, tool, trouble } = await opened(t, kept(TWO), { without: ["docs.write"] });
  await tool(0, words.task).click({ force: true });
  await trouble.waitFor();
  assert.equal(asked(mine, "docs.moveEntry")[0]?.refused, "denied");
  assert.equal(await boxes.count(), 2);
});

test("docs.moveEntry unfit: the page says why in Tisty's words", async (t) => {
  const { boxes, tool, trouble } = await opened(t, kept(TWO), {
    answers: { "docs.moveEntry": refuses("unfit") },
  });
  await tool(0, words.task).click({ force: true });
  await trouble.waitFor();
  assert.equal(
    await trouble.textContent(),
    "What Tisty says of unfit, in the language of the person.",
  );
  assert.equal(await boxes.count(), 2);
});

test("ui.open denied: nothing breaks", async (t) => {
  const { mine, frame, boxes, tool } = await opened(t, kept(TWO), { without: ["ui.open"] });
  await tool(0, words.task).click({ force: true });
  await frame.getByRole("button", { name: words.seeTask }).click();
  await eventually(() => asked(mine, "ui.open").length > 0, "it is asked");
  assert.equal(asked(mine, "ui.open")[0]?.refused, "denied");
  assert.equal(await boxes.count(), 1);
});

test("docs.list answered: an idea is filed in the document looked for", async (t) => {
  const { mine, frame, tool } = await opened(t, kept(TWO));
  await tool(1, words.file).click({ force: true });
  await frame.getByRole("button", { name: "Trips" }).waitFor();
  await frame.getByRole("textbox", { name: words.find }).fill("hom");
  await frame.getByRole("button", { name: "Home" }).click();
  await frame.getByRole("status").getByText(words.filedIn.replace("{{n}}", "Home")).waitFor();
  const [{ heading, kind, to }] = args(mine, "docs.moveEntry") as Record<string, unknown>[];
  assert.deepEqual([heading, kind, to], [BREAD, "doc", "home"]);
});

test("who is on a row with the keyboard stays on it when the documents come", async (t) => {
  const { promise, resolve } = Promise.withResolvers<{ items: DocCard[]; next: null }>();
  const { mine, frame, tool } = await opened(t, kept(TWO), {
    answers: { "docs.list": () => promise },
  });
  await tool(1, words.file).click({ force: true });
  await frame.getByText(words.docsLoading).waitFor();
  assert.equal(await frame.getByText(words.noDoc).count(), 0);
  await frame.getByRole("textbox", { name: words.find }).press("Tab");
  resolve({ items: [doc("trips", "Trips")], next: null });
  await frame.getByRole("button", { name: "Trips" }).waitFor();
  await frame.page().keyboard.press("Enter");
  await eventually(() => asked(mine, "docs.moveEntry").length > 0, "it is filed");
  assert.equal((args(mine, "docs.moveEntry")[0] as { kind: string }).kind, "diary");
});

test("docs.list denied: an idea still goes to today's diary", async (t) => {
  const { mine, frame, tool } = await opened(t, kept(TWO), {
    answers: { "docs.list": refuses("denied") },
  });
  await tool(1, words.file).click({ force: true });
  await frame.getByText(words.docsUnread).waitFor();
  assert.equal(await frame.getByText(words.noDoc).count(), 0);
  await frame.getByRole("button", { name: words.today }).click();
  await eventually(() => asked(mine, "docs.moveEntry").length > 0, "it is moved");
  assert.equal((args(mine, "docs.moveEntry")[0] as { kind: string }).kind, "diary");
});

test("the documents that did not come are asked for again the next time, marks or not", async (t) => {
  let works = false;
  const { frame, tool } = await opened(t, kept(TWO, [mark(MILK, "Milk")]), {
    answers: {
      "docs.list": () =>
        works ? { items: [doc("trips", "Trips")], next: null } : refuses("busy")(),
    },
  });
  await tool(1, words.file).click({ force: true });
  await frame.getByText(words.docsUnread).waitFor();
  await frame.getByRole("button", { name: words.cancel }).click();
  works = true;
  await tool(1, words.file).click({ force: true });
  await frame.getByRole("button", { name: "Trips" }).waitFor();
});

const TASK = { reason: "moved", instead: { kind: "task", id: "task", heading: null } } as const;

test("tasks.get answered: a mark names the task the idea went to, and opens it", async (t) => {
  const { mine, frame } = await opened(t, kept(TWO, [mark(MILK, "Milk", TASK)]));
  await frame.locator(".mark").getByRole("button", { name: "Buy milk" }).click();
  await eventually(() => asked(mine, "ui.open").length > 0, "it is opened");
  assert.deepEqual(args(mine, "ui.open"), [{ kind: "task", id: "task" }]);
});

test("tasks.get denied: the mark says it went to a task, and names none", async (t) => {
  const { frame } = await opened(t, kept(TWO, [mark(MILK, "Milk", TASK)]), {
    answers: { "tasks.get": refuses("denied") },
  });
  await frame.locator(".mark").getByText(words.movedTask).waitFor();
});

test("the task is not even asked for when the person does not let it read them", async (t) => {
  const { mine, frame } = await opened(t, kept(TWO, [mark(MILK, "Milk", TASK)]), {
    without: ["tasks.read"],
  });
  await frame.locator(".mark").getByText(words.movedTask).waitFor();
  assert.equal(asked(mine, "tasks.get").length, 0);
});

test("docs.unflag answered: the mark goes and the idea stays", async (t) => {
  const { mine, frame, boxes } = await opened(t, kept(TWO, [mark(MILK, "Milk")]));
  await frame.locator(".mark").getByRole("button", { name: words.unmark }).click();
  await frame.locator(".mark").waitFor({ state: "detached" });
  assert.deepEqual(args(mine, "docs.unflag"), [{ doc: SHOWN, heading: MILK, text: "Milk" }]);
  assert.equal(await boxes.count(), 2);
});

test("docs.unflag denied: the mark stays, and the page says why", async (t) => {
  const { mine, frame, trouble } = await opened(t, kept(TWO, [mark(MILK, "Milk")]), {
    without: ["docs.write"],
  });
  await frame.locator(".mark").getByRole("button", { name: words.unmark }).click();
  await trouble.waitFor();
  assert.equal(asked(mine, "docs.unflag")[0]?.refused, "denied");
  assert.equal(await frame.locator(".mark").count(), 1);
});

test("the words follow the language Tisty turns to, and nothing is read again", async (t) => {
  const { mine, frame, boxes } = await opened(t, kept(TWO));
  await boxes.nth(1).waitFor();
  await mine.ask(frame, "look.changed", lookIn("fr"));
  await frame.getByRole("button", { name: wordsIn("fr").add }).waitFor();
  assert.equal(asked(mine, "docs.get").length, 1);
});
