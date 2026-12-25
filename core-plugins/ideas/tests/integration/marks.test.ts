import assert from "node:assert/strict";
import { test } from "node:test";
import type { TaskRead } from "tisty-api";
import { refuses } from "../../sdk/simulated.mjs";
import { wordsIn } from "../../src/words/index.ts";
import {
  args,
  asked,
  BREAD,
  doc,
  eventually,
  idea,
  kept,
  MILK,
  mark,
  nap,
  opened,
  reads,
  SHOWN,
  TWO,
  wall,
} from "../ideas.ts";

const words = wordsIn("en");

test("say who marked them and why, and lose the mark on request", async (t) => {
  const { mine, frame, notes } = await opened(t, kept(TWO, [mark(MILK, "Milk")]));
  const bar = frame.locator(".bar");
  await bar.getByText("Robin says one idea").waitFor();
  const said = (await notes.nth(0).textContent()) ?? "";
  assert.ok(said.includes("Out of date"));
  assert.ok(said.includes("Already bought"));
  const by = await notes.nth(0).locator(".corner").getAttribute("title");
  assert.ok(by?.includes("Robin"));
  await notes.nth(0).getByRole("button", { name: words.unmark }).click();
  await bar.waitFor({ state: "detached" });
  assert.deepEqual(args(mine, "docs.unflag"), [{ doc: SHOWN, heading: MILK, text: "Milk" }]);
});

test("open the document they name", async (t) => {
  const marks = [
    mark(MILK, "Milk", {
      reason: "duplicate",
      instead: { kind: "doc", id: "Shopping", heading: null },
    }),
  ];
  const { mine, notes } = await opened(t, kept(TWO, marks), {
    answers: {
      "docs.list": { items: [doc(SHOWN, "sheet"), doc("Shopping", "Shopping")], next: null },
    },
  });
  await notes.nth(0).getByText("A copy of «Shopping»").waitFor();
  await notes.nth(0).getByRole("button", { name: "Shopping" }).click();
  await eventually(() => asked(mine, "ui.open").length > 0, "it is opened");
  assert.deepEqual(args(mine, "ui.open"), [{ kind: "doc", id: "Shopping" }]);
});

const TASK = "01MA57TQTN3JM9HTCWR4A3HF8N";
const moved = (id: string) =>
  ({ reason: "moved", instead: { kind: "task", id, heading: null } }) as const;
const GONE_TO_TASK = [mark(MILK, "Milk", moved(TASK))];

test("as gone to a task, name it and open it, and read no other task", async (t) => {
  const { mine, notes } = await opened(t, kept(TWO, GONE_TO_TASK));
  await notes.nth(0).getByText("Moved to «Buy milk»").waitFor();
  await notes.nth(0).getByRole("button", { name: "Buy milk" }).click();
  await eventually(() => asked(mine, "ui.open").length > 0, "it is opened");
  assert.deepEqual(args(mine, "ui.open"), [{ kind: "task", id: TASK }]);
  assert.deepEqual(
    mine.calls
      .filter(({ method }) => method.startsWith("tasks."))
      .map(({ method, args }) => ({ method, args })),
    [{ method: "tasks.get", args: { id: TASK } }],
  );
});

test("as gone to a task, say it is a task, and all else goes on, when they may not be read", async (t) => {
  const { mine, frame, notes, trouble } = await opened(t, kept(TWO, GONE_TO_TASK), {
    without: ["tasks.read"],
  });
  await notes.nth(0).getByText("Moved to a task").waitFor();
  assert.equal(await trouble.count(), 0);
  await notes.nth(0).getByRole("button", { name: words.unmark }).click();
  await frame.locator(".bar").waitFor({ state: "detached" });
  await reads(frame, ["Milk", "Bread"]);
  assert.equal(asked(mine, "tasks.get").length, 0);
});

test("as gone to a task, name every one of many, asking for one at a time", async (t) => {
  const all = Array.from({ length: 40 }, (_, at) =>
    mark("2026-12-20 09:30", `Idea ${at}`, {
      ...moved(TASK.slice(0, -2) + String(at + 10)),
      at: "",
      said: "",
    }),
  );
  let pending = 0;
  let most = 0;
  const { frame } = await opened(
    t,
    kept(wall(...all.map((one) => idea(one.heading, one.text))), all),
    {
      answers: {
        "tasks.get": async ({ id }) => {
          pending += 1;
          most = Math.max(most, pending);
          await nap(20);
          pending -= 1;
          return { id, title: "Buy milk" } as TaskRead;
        },
      },
    },
  );
  await frame.locator(".why button").nth(39).waitFor();
  assert.deepEqual(
    await frame.locator(".why").allTextContents(),
    all.map(() => "◆ Moved to «Buy milk»"),
  );
  assert.equal(most, 1);
});

test("as gone to a task, say so when that task is gone", async (t) => {
  const { notes } = await opened(t, kept(TWO, GONE_TO_TASK), {
    answers: { "tasks.get": refuses("missing") },
  });
  await notes.nth(0).getByText("Moved to «something that no longer exists»").waitFor();
});

test("read no task when none is pointed at", async (t) => {
  const { mine, notes } = await opened(t, kept(TWO, [mark(MILK, "Milk")]));
  await notes.nth(0).getByText("Out of date").waitFor();
  await nap();
  assert.equal(asked(mine, "tasks.get").length, 0);
});

test("say no document is gone while the list of them could not be read", async (t) => {
  const marks = [
    mark(MILK, "Milk", {
      reason: "moved",
      instead: { kind: "doc", id: "Shopping", heading: null },
    }),
  ];
  const { mine, notes } = await opened(t, kept(TWO, marks), {
    answers: { "docs.list": refuses("locked") },
  });
  await eventually(
    () => asked(mine, "docs.list").some((one) => one.refused === "locked"),
    "the list is refused",
  );
  await nap();
  await notes.nth(0).getByText("Moved to «…»").waitFor();
});

const BOTH = [mark(MILK, "Milk"), mark(BREAD, "Bread")];

test("lose the rest when one was already gone", async (t) => {
  const { mine, frame, trouble } = await opened(t, kept(TWO, BOTH), {
    answers: { "docs.unflag": refuses("missing") },
  });
  await frame.getByRole("button", { name: "Unmark all 2" }).click();
  await eventually(() => asked(mine, "docs.get").length === 2, "the sheet is read again");
  await nap();
  assert.equal(asked(mine, "docs.unflag").length, 2);
  assert.equal(await trouble.count(), 0);
});

test("keep the mark of an idea that could not be deleted", async (t) => {
  const { mine, notes, trouble } = await opened(t, kept(TWO, [mark(MILK, "Milk")]), {
    answers: { "docs.update": refuses("busy") },
  });
  await notes.nth(0).getByRole("button", { name: words.dropIt }).click();
  await trouble.getByText(words.reasons.busy ?? "").waitFor();
  await nap();
  assert.equal(asked(mine, "docs.unflag").length, 0);
});

test("go once their idea is deleted", async (t) => {
  const ideas = kept(TWO, [mark(MILK, "Milk")]);
  const { mine, frame, notes } = await opened(t, ideas);
  await notes.nth(0).getByRole("button", { name: words.dropIt }).click();
  await reads(frame, ["Bread"]);
  await eventually(() => asked(mine, "docs.unflag").length > 0, "the mark is taken off");
  assert.equal(ideas.sheet.text.includes("Milk"), false);
});
