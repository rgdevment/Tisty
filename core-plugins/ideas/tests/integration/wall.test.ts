import assert from "node:assert/strict";
import { test } from "node:test";
import * as kit from "../../sdk/simulated.mjs";
import { wordsIn } from "../../src/words/index.ts";
import {
  args,
  asked,
  BREAD,
  eventually,
  focused,
  idea,
  kept,
  MILK,
  mark,
  nap,
  opened,
  PAUSE_MS,
  reads,
  roomy,
  SHOWN,
  stopped,
  TWO,
  wall,
  wordsOf,
} from "../ideas.ts";

const words = wordsIn("en");
const { lookIn, refuses } = kit;
// The kit's types leave these out: they are what opens a page with a hello of our own.
const { held, helloIn } = kit as unknown as {
  held(how: { address: string; hello: object; inDocument: boolean }): void;
  helloIn(language: string, page: string, permissions: readonly string[]): { sheet: object };
};
type Held = {
  tisty: {
    loaded: Promise<boolean>;
    ask(method: string, args: object): Promise<unknown>;
    next(): Promise<{ method: string }>;
  };
};
const MOVE_DOWN = "Alt+ArrowDown";

for (const [which, at, shown] of [
  ["newest", 0, ["New words", "Twin"]],
  ["oldest", 1, ["Twin", "New words"]],
] as const) {
  test(`changes only the ${which} of two that say the same`, async (t) => {
    const twin = idea(BREAD, "Twin");
    const ideas = kept(wall(twin, twin));
    const { frame, boxes } = await opened(t, ideas);

    for (const said of ["N", "Ne", "New words"]) await boxes.nth(at).fill(said);
    const written = wall(...shown.map((one) => twin.replace("Twin", one)).reverse());
    await eventually(() => ideas.sheet.text === written, "only that one is written");

    await reads(frame, shown);
    assert.equal(ideas.sheet.text, written);
  });
}

const TWIN = idea(BREAD, "Twin");
const TWINS = wall(TWIN, idea(MILK, "Milk"), TWIN);

test("the second of two that say the same is the one removed", async (t) => {
  const ideas = kept(TWINS);
  const { tool } = await opened(t, ideas);
  await tool(0, words.drop).click();
  const left = wall(TWIN, idea(MILK, "Milk"));
  await eventually(() => ideas.sheet.text === left, "the second one is gone");
});

test("the second of two that say the same is the one moved, and the first stays", async (t) => {
  const ideas = kept(TWINS);
  const { frame, boxes } = await opened(t, ideas);
  await boxes.nth(0).press(MOVE_DOWN);
  const moved = wall(TWIN, TWIN, idea(MILK, "Milk"));
  await eventually(() => ideas.sheet.text === moved, "the second one went down");
  await reads(frame, ["Milk", "Twin", "Twin"]);
});

test("the second of two that say the same is the only one removed when both are marked", async (t) => {
  const ideas = kept(TWINS, [mark(BREAD, "Twin", { said: "" })]);
  const { mine, frame, notes } = await opened(t, ideas);
  await notes.nth(0).getByRole("button", { name: words.dropIt }).click();
  const left = wall(TWIN, idea(MILK, "Milk"));
  await eventually(() => asked(mine, "docs.unflag").length === 1, "it is unmarked");
  await frame.locator(".bar").waitFor({ state: "detached" });
  assert.equal(ideas.sheet.text, left);
});

test("the second of two that say the same becomes one task, and the other is still an idea", async (t) => {
  const ideas = kept(TWINS);
  const { mine, frame, tool } = await opened(t, ideas, {
    answers: {
      "docs.moveEntry": ({ heading }) => {
        const first = new RegExp(`> \\[!IDEA\\] ${heading}\\n> .*\\n`);
        ideas.write(ideas.sheet.text.replace(first, ""));
        return { id: "made", removed: true, title: "Twin" };
      },
    },
  });
  await tool(0, words.task).click();
  await frame.getByRole("status").waitFor();
  await eventually(async () => (await wordsOf(frame)).length === 2, "one note less");

  assert.equal(asked(mine, "docs.moveEntry").length, 1);
  const shown = await wordsOf(frame);
  assert.equal(shown.filter((one) => one === "Twin").length, 1);
  assert.ok(shown.includes("Milk"));
});

test("does not touch another idea when the words pass through what it says", async (t) => {
  const ideas = kept(wall(idea(BREAD, "Buy"), idea(BREAD, "Bu")));
  const { boxes } = await opened(t, ideas);

  for (const said of ["Buy", "Buy b", "Buy bread"]) await boxes.nth(0).fill(said);
  const written = wall(idea(BREAD, "Buy"), idea(BREAD, "Buy bread"));
  await eventually(() => ideas.sheet.text === written, "only the one typed in changes");
});

test("shows the newest first, with Tisty's colours", async (t) => {
  const { mine, frame } = await opened(t, kept(TWO));
  await reads(frame, ["Milk", "Bread"]);
  const root = frame.locator("html");
  const teal = () => root.evaluate((one) => one.style.getPropertyValue("--tisty-hue-teal"));
  assert.equal(await teal(), lookIn("en").hues.teal);

  const look = lookIn("es");
  await mine.ask(frame, "look.changed", {
    ...look,
    dark: true,
    hues: { ...look.hues, teal: "#00aa88" },
  });
  await frame.getByRole("button", { name: wordsIn("es").add }).waitFor();
  assert.equal(await teal(), "#00aa88");
  assert.equal(await root.getAttribute("data-theme"), "dark");
  assert.equal(await root.evaluate((one) => one.style.colorScheme), "dark");
});

test("holds some with a pin, each painted on its own", async (t) => {
  const all = Array.from({ length: 24 }, (_, at) => idea(`2026-12-20 09:${10 + at}`, `Idea ${at}`));
  const { frame, notes } = await opened(t, kept(wall(...all)));
  await notes.nth(23).waitFor();
  const caps = await frame
    .locator(".pin radialGradient")
    .evaluateAll((found) => found.map((one) => one.id));
  assert.ok(caps.length > 1);
  assert.equal(new Set(caps).size, caps.length);
  assert.equal(await frame.locator(".pin, .hold").count(), 24);
});

test("draws nothing without a document", async (t) => {
  const { frame } = await opened(t, kept(TWO));
  const page = frame.page();
  const address = frame.url();
  const hello = helloIn("en", "sheet", ["docs.read", "docs.write"]);
  await page.goto(`${new URL(address).origin}/`);
  await page.evaluate(held, {
    address,
    hello: { ...hello, sheet: { ...hello.sheet, doc: null } },
    inDocument: false,
  });
  await page.evaluate(() => (window as unknown as Held).tisty.loaded);
  const again = page.frames().find((one) => one.url() === address);
  assert.ok(again);
  assert.ok(await page.evaluate(() => (window as unknown as Held).tisty.ask("ping", {})));
  const first = await page.evaluateHandle(() => ({
    call: (window as unknown as Held).tisty.next(),
  }));
  await nap();
  assert.equal(await again.locator("main").count(), 0);

  await page.evaluate(
    (doc) =>
      (window as unknown as Held).tisty.ask("sheet.changed", {
        doc,
        title: "Ideas",
        pageOfTitle: null,
        today: "2026-12-22",
        writable: true,
      }),
    SHOWN,
  );
  await again.locator("main").waitFor();
  assert.equal(await first.evaluate(async ({ call }) => (await call).method), "docs.get");
});

test("writes what is typed after a pause, and keeps it held meanwhile", async (t) => {
  const ideas = kept(TWO);
  const { mine, frame, boxes } = await opened(t, ideas);
  await boxes.nth(1).waitFor();
  const clock = await stopped(frame);

  await boxes.nth(1).fill("Rye bread");
  await eventually(() => asked(mine, "sheet.hold").length > 0, "it is held");
  const [last] = args(mine, "sheet.hold").slice(-1) as { text: string }[];
  assert.ok(last?.text.includes("Rye bread"));
  await clock.runFor(PAUSE_MS - 1);
  await nap();
  assert.equal(asked(mine, "docs.update").length, 0);
  await clock.runFor(1);
  await eventually(() => ideas.sheet.text.includes("> Rye bread"), "it is written");
});

test("adds one, gives it the cursor, and drops it when it is left empty", async (t) => {
  const { frame, boxes } = await opened(t, kept(TWO));
  await frame.getByRole("button", { name: words.add }).click();
  await reads(frame, ["", "Milk", "Bread"]);
  assert.equal(await focused(boxes.nth(0)), true);
  await frame.getByRole("heading", { level: 1 }).click();
  await reads(frame, ["Milk", "Bread"]);
});

test("gives a new one the cursor though its heading is the one of an older idea", async (t) => {
  const { mine, frame, boxes } = await opened(t, kept(TWO));
  await boxes.nth(1).waitFor();
  await frame.page().clock.setFixedTime(new Date(2026, 11, 20, 9, 30));
  await frame.evaluate(() => {
    Math.random = () => 6 / 12;
  });
  await frame.getByRole("button", { name: words.add }).click();
  await reads(frame, ["", "Milk", "Bread"]);
  assert.equal(await focused(boxes.nth(0)), true);
  await eventually(() => asked(mine, "sheet.hold").length > 0, "it is held");
  const [last] = args(mine, "sheet.hold").slice(-1) as { text: string }[];
  assert.equal(last?.text.split(`[!IDEA] ${BREAD}\n`).length, 3);
});

test("says why when the sheet could not be read, and shows it once it can", async (t) => {
  let why: "locked" | "failed" | null = "locked";
  const ideas = kept(TWO);
  const { frame, trouble, changed } = await opened(t, ideas, {
    answers: { "docs.get": () => (why ? refuses(why)() : ideas.answers["docs.get"]()) },
  });
  await trouble.getByText("is locked").waitFor();
  why = "failed";
  await changed();
  await trouble.getByText("could not be done").waitFor();

  why = null;
  await changed();
  await reads(frame, ["Milk", "Bread"]);
  assert.equal(await trouble.count(), 0);
});

test("draws a note's icons once it is reached, by the pointer or by the keyboard", async (t) => {
  const { frame, notes, boxes, tool } = await opened(t, kept(TWO));
  await boxes.nth(1).waitFor();
  const drawn = () =>
    Promise.all([0, 1].map((at) => notes.nth(at).locator(".tools .glyph").count()));
  const names = await notes
    .nth(0)
    .locator(".tools button")
    .evaluateAll((all) => all.map((one) => one.getAttribute("aria-label")));
  assert.equal(names.length, 3);
  assert.ok(names.every(Boolean));
  assert.deepEqual(await drawn(), [0, 0]);

  await frame.getByRole("button", { name: words.add }).focus();
  await frame.page().keyboard.press("Tab");
  await frame.page().keyboard.press("Tab");
  assert.equal(await focused(tool(0, words.file)), true);
  assert.deepEqual(await drawn(), [2, 0]);
  await notes.nth(1).hover();
  assert.deepEqual(await drawn(), [2, 2]);
});

test("moves one with the keyboard, and not past the end", async (t) => {
  const ideas = kept(TWO);
  const { mine, frame, boxes } = await opened(t, ideas);
  await boxes.nth(0).press("Alt+ArrowUp");
  await nap(PAUSE_MS + 200);
  await reads(frame, ["Milk", "Bread"]);
  assert.equal(asked(mine, "docs.update").length, 0);
  await boxes.nth(0).press(MOVE_DOWN);
  await reads(frame, ["Bread", "Milk"]);
  await eventually(
    () => ideas.sheet.text === wall(idea(MILK, "Milk"), idea(BREAD, "Bread")),
    "it is kept in its new place",
  );
});

test("slides the ones that change place, unless the person asked for less motion", async (t) => {
  const { frame, boxes } = await opened(t, kept(TWO));
  await boxes.nth(1).waitFor();
  const swap = async () => {
    const slid = await frame.evaluateHandle(() => {
      const seen: number[] = [];
      const look = (event: KeyboardEvent) => {
        if (event.key !== "ArrowDown") return;
        window.removeEventListener("keydown", look);
        for (const one of document.querySelectorAll(".sticky")) {
          const made = one.getAnimations().filter((move) => move.constructor === Animation);
          seen.push(made.length);
        }
      };
      window.addEventListener("keydown", look);
      return seen;
    });
    await boxes.nth(0).press(MOVE_DOWN);
    return slid.jsonValue();
  };

  await frame.page().emulateMedia({ reducedMotion: "no-preference" });
  assert.deepEqual(await swap(), [1, 1]);
  await reads(frame, ["Bread", "Milk"]);
  await frame.evaluate(async () => {
    await Promise.all(document.getAnimations().map((one) => one.finished));
  });

  await frame.page().emulateMedia({ reducedMotion: "reduce" });
  assert.deepEqual(await swap(), [0, 0]);
  await reads(frame, ["Milk", "Bread"]);
});

test("moves one that is dragged onto another, and not one barely touched", async (t) => {
  const { frame, notes } = await opened(t, kept(TWO));
  await roomy(frame);
  await notes.nth(1).waitFor();
  const middle = async (one: ReturnType<typeof notes.nth>) => {
    const box = await one.boundingBox();
    assert.ok(box);
    return [box.x + box.width / 2, box.y + box.height / 2] as const;
  };
  const [x, y] = await middle(notes.nth(0).locator(".when"));
  const to = await middle(notes.nth(1));
  const { mouse } = frame.page();

  await mouse.move(x, y);
  await mouse.down();
  await mouse.move(x + 3, y);
  await frame.locator(".sticky[data-lifted]").waitFor();
  assert.equal(await notes.nth(1).getAttribute("data-target"), "");
  await mouse.up();
  await frame.locator(".sticky[data-lifted]").waitFor({ state: "detached" });
  await reads(frame, ["Milk", "Bread"]);

  await mouse.move(x, y);
  await mouse.down();
  await mouse.move(...to, { steps: 4 });
  await frame.locator(".sticky[data-lifted]").waitFor();
  assert.equal(await notes.nth(1).getAttribute("data-target"), "");
  await mouse.up();
  await reads(frame, ["Bread", "Milk"]);
});

test("only shows them when it may not write, or when there is more than it was given", async (t) => {
  const ideas = kept(TWO);
  const { promise, resolve } = Promise.withResolvers<void>();
  let cut = false;
  const { frame, boxes, changed } = await opened(t, ideas, {
    answers: {
      "docs.get": async () => {
        await promise;
        const read = ideas.answers["docs.get"]();
        return { ...read, body: { text: ideas.sheet.text, cut } };
      },
    },
  });
  await changed({ writable: false });
  resolve();
  await reads(frame, ["Milk", "Bread"]);
  assert.equal(await boxes.count(), 0);
  assert.equal(await frame.getByRole("button", { name: words.add }).count(), 0);

  cut = true;
  ideas.write(TWO.replace("Milk", "Oat milk"));
  await changed();
  await reads(frame, ["Oat milk", "Bread"]);
  assert.equal(await boxes.count(), 0);
});

test("shows what someone else wrote when Tisty says the sheet changed", async (t) => {
  const ideas = kept(TWO);
  const { frame, boxes, changed } = await opened(t, ideas);
  await boxes.nth(1).waitFor();
  ideas.write(wall(idea(BREAD, "Bread")));
  await changed();
  await reads(frame, ["Bread"]);
});

test("says why it could not keep a change, and leaves it on the wall", async (t) => {
  const { mine, frame, boxes, trouble } = await opened(t, kept(TWO), {
    answers: { "docs.update": refuses("locked") },
  });
  await boxes.nth(1).fill("Rye bread");
  await trouble.getByText("is locked").waitFor();
  assert.equal(args(mine, "docs.update").length, 1);
  assert.ok((await wordsOf(frame)).includes("Rye bread"));
});
