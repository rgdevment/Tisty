import assert from "node:assert/strict";
import { test } from "node:test";
import type { Locator } from "playwright-core";
import { refuses } from "../../sdk/simulated.mjs";
import { wordsIn } from "../../src/words/index.ts";
import {
  args,
  asked,
  BREAD,
  doc,
  eventually,
  focused,
  kept,
  MILK,
  mark,
  nap,
  opened,
  reads,
  SENT_FOR_MS,
  SHOWN,
  stopped,
  TWO,
} from "../ideas.ts";

const words = wordsIn("en");

test("becomes a task, says so for eight seconds and opens it", async (t) => {
  const ideas = kept(TWO);
  const { mine, frame, tool } = await opened(t, ideas, {
    answers: {
      "docs.moveEntry": (asked) => {
        ideas.answers["docs.moveEntry"](asked);
        return { id: "made", removed: true, title: "Buy milk" };
      },
    },
  });
  await reads(frame, ["Milk", "Bread"]);
  const clock = await stopped(frame);
  await tool(0, words.task).click();
  const status = frame.getByRole("status");
  await status.getByText("Now a task: «Buy milk»").waitFor();
  const [{ heading, text, kind }] = args(mine, "docs.moveEntry") as Record<string, unknown>[];
  assert.deepEqual([heading, text, kind], [MILK, "Milk", "task"]);
  await reads(frame, ["Bread"]);
  await frame.getByRole("button", { name: words.seeTask }).click();
  await eventually(() => asked(mine, "ui.open").length > 0, "it is opened");
  assert.deepEqual(args(mine, "ui.open"), [{ kind: "task", id: "made" }]);

  await clock.runFor(SENT_FOR_MS - 1);
  assert.equal(await status.count(), 1);
  await clock.runFor(1);
  await status.waitFor({ state: "detached" });
});

test("goes to today's diary", async (t) => {
  const { mine, frame, tool } = await opened(t, kept(TWO));
  await tool(0, words.file).click();
  await frame.locator(".found button").first().click();
  const status = frame.getByRole("status");
  await status.getByText("end of «Today's diary»").waitFor();
  const [{ kind }] = args(mine, "docs.moveEntry") as Record<string, unknown>[];
  assert.equal(kind, "diary");
  await frame.getByRole("button", { name: words.openDoc }).click();
  await eventually(() => asked(mine, "ui.open").length > 0, "it is opened");
  assert.deepEqual(args(mine, "ui.open"), [{ kind: "doc", id: "made" }]);
});

test("goes to another day of the diary, or says why that day takes nothing", async (t) => {
  const ideas = kept(TWO);
  const { mine, frame, tool } = await opened(t, ideas, {
    sheet: { today: "2026-12-22" },
    answers: {
      "docs.moveEntry": (asked) =>
        asked.to === "2001-02-03"
          ? refuses("missing")()
          : ideas.answers["docs.moveEntry"](asked as { heading: string }),
    },
  });
  const files = async (day: string) => {
    await tool(0, words.file).click();
    await frame.getByRole("button", { name: words.otherDay }).click();
    const date = frame.getByLabel(words.whichDay);
    assert.equal(await date.getAttribute("max"), "2026-12-22");
    await date.fill(day);
    await frame.getByRole("button", { name: words.fileThere, exact: true }).click();
  };

  await files("2001-02-03");
  await frame.getByRole("alert").getByText(words.noDay).waitFor();
  await reads(frame, ["Milk", "Bread"]);

  await files("2026-12-20");
  await frame.getByRole("status").getByText("December 20, 2026").waitFor();
  await reads(frame, ["Bread"]);
  const sent = args(mine, "docs.moveEntry") as Record<string, unknown>[];
  assert.deepEqual(
    sent.map(({ kind, to }) => [kind, to]),
    [
      ["diary", "2001-02-03"],
      ["diary", "2026-12-20"],
    ],
  );
});

test("goes to a document, the last written first and never one that takes nothing", async (t) => {
  const docs = [
    doc(SHOWN, "sheet", { changedAt: null }),
    doc("Old", "Old", { changedAt: "2026-01-01" }),
    doc("New", "New", { changedAt: "2026-12-01", pageOf: "Old" }),
    doc("Locked", "Locked", { changedAt: null, locked: true }),
    doc("Away", "Away", { changedAt: null, archived: true }),
  ];
  const { mine, frame, tool } = await opened(t, kept(TWO), {
    answers: {
      "docs.list": ({ after }) =>
        after ? { items: docs.slice(1), next: null } : { items: docs.slice(0, 1), next: "1" },
    },
  });
  await tool(0, words.file).click();
  const found = () => frame.locator(".found li").allTextContents();
  const listed = async (rows: readonly string[]) => {
    await eventually(async () => (await found()).join("|") === rows.join("|"), rows.join("|"));
    assert.deepEqual(await found(), rows);
  };
  await listed(["Today's diary Diary", "Another day of the diary… Diary", "New Old", "Old "]);

  const query = frame.getByRole("textbox", { name: words.find });
  await query.fill("zzz");
  await listed(["No document by that name"]);
  await query.fill("new");
  await query.press("Enter");
  const status = frame.getByRole("status");
  await status.getByText("end of «New»").waitFor();
  const [{ kind, to }] = args(mine, "docs.moveEntry") as Record<string, unknown>[];
  assert.deepEqual([kind, to], ["doc", "New"]);
  await frame.getByRole("button", { name: words.openDoc }).click();
  await eventually(() => asked(mine, "ui.open").length > 0, "it is opened");
  assert.deepEqual(args(mine, "ui.open"), [{ kind: "doc", id: "made" }]);
});

test("Enter files the idea in the first row there is, which may be today's diary", async (t) => {
  const { mine, frame, tool } = await opened(t, kept(TWO), {
    answers: { "docs.list": { items: [doc("Todo", "Things today")], next: null } },
  });
  await tool(0, words.file).click();
  await frame.getByRole("button", { name: "Things today" }).waitFor();
  const query = frame.getByRole("textbox", { name: words.find });
  await query.fill("today");
  assert.equal(await frame.locator(".found button").first().textContent(), "Today's diary Diary");
  await query.press("Enter");
  await eventually(() => asked(mine, "docs.moveEntry").length > 0, "it is filed");
  assert.equal((args(mine, "docs.moveEntry")[0] as { kind: string }).kind, "diary");
});

for (const [kind, told, opens, at] of [
  ["task", "Now a task: «Buy milk»", words.seeTask, { kind: "task", id: "made" }],
  ["diary", "Filed at the end of «Today's diary»", words.openDoc, { kind: "doc", id: "made" }],
  ["doc", "Filed at the end of «New»", words.openDoc, { kind: "doc", id: "made" }],
] as const) {
  test(`says where it went and that it is here too when it could not leave: ${kind}`, async (t) => {
    const { mine, frame, tool, trouble } = await opened(t, kept(TWO), {
      answers: {
        "docs.list": { items: [doc(SHOWN, "sheet"), doc("New", "New")], next: null },
        "docs.moveEntry": (asked) => ({
          id: "made",
          removed: false,
          title: asked.kind === "task" ? "Buy milk" : null,
        }),
      },
    });
    if (kind === "task") await tool(0, words.task).click();
    else {
      await tool(0, words.file).click();
      const name = kind === "doc" ? "New" : words.today;
      await frame.locator(".found button").filter({ hasText: name }).click();
    }
    await frame.getByRole("status").getByText(told).waitFor();

    assert.deepEqual(
      (args(mine, "docs.moveEntry") as { kind: string }[]).map((one) => one.kind),
      [kind],
    );
    await reads(frame, ["Milk", "Bread"]);
    await trouble.getByText("still on this sheet").waitFor();
    await frame.getByRole("button", { name: opens }).click();
    await eventually(() => asked(mine, "ui.open").length > 0, "it is opened");
    assert.deepEqual(args(mine, "ui.open"), [at]);
  });
}

test("stays where it was when it could not go, and says why", async (t) => {
  const { frame, tool, trouble } = await opened(t, kept(TWO), {
    answers: { "docs.moveEntry": refuses("busy") },
  });
  await tool(0, words.task).click();
  await trouble.getByText("Something else").waitFor();
  await nap();
  await reads(frame, ["Milk", "Bread"]);
  assert.equal(await frame.getByRole("status").count(), 0);
});

for (const [how, close] of [
  ["Escape", (box: Locator) => box.press("Escape")],
  [
    "Escape with something looked for",
    async (box: Locator) => {
      const query = box.getByRole("textbox");
      if (await query.count()) await query.fill("Tri");
      await box.press("Escape");
    },
  ],
  ["Cancel", (box: Locator) => box.getByRole("button", { name: words.cancel }).press("Enter")],
] as const) {
  test(`${how} closes the documents and goes back to the note they were opened from`, async (t) => {
    const { frame, boxes, tool } = await opened(t, kept(TWO));
    await boxes.nth(1).waitFor();
    await tool(1, words.file).focus();
    await tool(1, words.file).press("Enter");
    const box = frame.getByRole("dialog");
    await box.waitFor();
    await close(box);
    await box.waitFor({ state: "detached" });
    assert.equal(await focused(tool(1, words.file)), true);
  });

  test(`${how} deletes none of the marked and goes back to the button that asked`, async (t) => {
    const ideas = kept(TWO, [mark(BREAD, "Bread"), mark(MILK, "Milk")]);
    const { mine, frame } = await opened(t, ideas);
    const all = frame.getByRole("button", { name: "Delete all 2" });
    await all.focus();
    await all.press("Enter");
    const box = frame.getByRole("dialog");
    await box.waitFor();
    await close(box);
    await box.waitFor({ state: "detached" });
    assert.equal(await focused(all), true);
    assert.equal(asked(mine, "docs.update").length, 0);
  });
}

test("Enter that ends a composed word files nothing", async (t) => {
  const { mine, frame, tool } = await opened(t, kept(TWO));
  await tool(0, words.file).click();
  const query = frame.getByRole("textbox", { name: words.find });
  await query.fill("Tri");
  for (const [composing, code] of [
    [true, 0],
    [false, 229],
  ] as const)
    await query.evaluate(
      (box, [isComposing, keyCode]) => {
        const event = new KeyboardEvent("keydown", { key: "Enter", bubbles: true, isComposing });
        Object.defineProperty(event, "keyCode", { get: () => keyCode });
        box.dispatchEvent(event);
      },
      [composing, code] as const,
    );
  await nap();
  assert.equal(asked(mine, "docs.moveEntry").length, 0);
  await query.press("Enter");
  await eventually(() => asked(mine, "docs.moveEntry").length === 1, "it is filed");
});
