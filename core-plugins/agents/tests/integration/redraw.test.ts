import assert from "node:assert/strict";
import { describe, it, type TestContext } from "node:test";
import type { Frame } from "playwright-core";
import type { AgentDoc } from "tisty-api";
import { lookIn } from "../../sdk/simulated.mjs";
import es from "../../src/words/es.json" with { type: "json" };
import {
  asked,
  becomes,
  button,
  card,
  changed,
  count,
  DOC,
  doc,
  eventually,
  factOf,
  focused,
  hookDoc,
  hookLook,
  offered,
  onScreen,
  outside,
  place,
  radio,
  sent,
  skillDoc,
  type World,
} from "../agents.ts";

const TIMES = 3;
const DOWN = 120;
const MOST_TABS = 40;
const OTHER = "2026-01-02-other.md";
const LONG = "a line of the kept copy\n".repeat(200).trimEnd();

type Card = Awaited<ReturnType<typeof card>>;

/** Tells the card again, with something new to say so that it is seen to have drawn it. */
async function toldAgain(
  { mine, frame, world, tell }: Card,
  shown: (over: Partial<AgentDoc>) => AgentDoc,
  language = "en",
  label = "Not given to",
) {
  for (let time = 1; time <= TIMES; time += 1) {
    const marker = `Told ${time} in ${world.answer} ${mine.calls.length}`;
    world.shown = shown({ missed: [marker] });
    await mine.ask(frame, "look.changed", lookIn(language));
    await tell();
    await becomes(() => factOf(frame, label), marker);
  }
}

const inside = (frame: Frame) => frame.locator("body").click({ position: { x: 1, y: 1 } });
async function tabTo(frame: Frame, name: string) {
  await inside(frame);
  for (let tabs = 0; tabs < MOST_TABS; tabs += 1) {
    await frame.page().keyboard.press("Tab");
    if ((await focused(frame)) === name) return;
  }
  assert.fail(`Tab never reaches ${name}`);
}

const chosen = (frame: Frame) =>
  frame.evaluate(() => {
    const held = document.activeElement;
    return held instanceof HTMLInputElement && held.checked
      ? (held.closest("label")?.textContent ?? "")
      : "";
  });
const plan = (frame: Frame) => frame.locator(".plan code").allTextContents();

async function changing(t: TestContext) {
  const one = await card(t, { shown: skillDoc() });
  await tabTo(one.frame, "Change");
  await one.frame.page().keyboard.press("Enter");
  await one.frame.page().keyboard.press("Tab");
  await one.frame.page().keyboard.press("ArrowDown");
  await becomes(() => plan(one.frame), [onScreen("~/claude")]);
  return one;
}

describe("told again while the person is in it", () => {
  it("keeps the focus on the choice taken with the arrows, and goes on from there", async (t) => {
    const one = await changing(t);
    const { frame } = one;
    await toldAgain(one, skillDoc);
    assert.match(await chosen(frame), /^Only Claude Code/);
    assert.deepEqual(await plan(frame), [onScreen("~/claude")]);
    await frame.page().keyboard.press("ArrowDown");
    assert.match(await chosen(frame), /^Only the shared folder/);
    await becomes(() => plan(frame), [onScreen("~/shared")]);
    await toldAgain(one, skillDoc);
    assert.match(await chosen(frame), /^Only the shared folder/);
  });

  it("goes on in the other language with the same choice", async (t) => {
    const one = await changing(t);
    const { frame } = one;
    await toldAgain(one, skillDoc, "es", es.agentMissed);
    assert.ok((await chosen(frame)).startsWith(es.skillWhomClaude), await chosen(frame));
    assert.equal(await radio(frame, es.skillWhomClaude).isChecked(), true);
    assert.equal(await button(frame, es.skillSave).isDisabled(), false);
    assert.deepEqual(await plan(frame), [onScreen("~/claude")]);
  });

  it("keeps the focus on a link, and Enter still works", async (t) => {
    const one = await card(t, { shown: skillDoc() });
    await tabTo(one.frame, "Change");
    await toldAgain(one, skillDoc);
    assert.equal(await focused(one.frame), "Change");
    await one.frame.page().keyboard.press("Enter");
    await becomes(() => offered(one.frame, "Save"), true);
  });

  it("keeps the focus on a button, and Enter still works", async (t) => {
    const shown = (over: Partial<AgentDoc> = {}) => doc({ places: [outside()], ...over });
    const one = await card(t, { shown: shown(), lines: changed });
    await tabTo(one.frame, "Overwrite with Tisty");
    await toldAgain(one, shown);
    assert.equal(await focused(one.frame), "Overwrite with Tisty");
    await one.frame.page().keyboard.press("Enter");
    await becomes(() => asked(one.mine).map(({ args }) => args.keep), ["tisty"]);
  });

  it("leaves a kept copy where it was scrolled to, and what is selected in it", async (t) => {
    const copies = [{ copy: 1, bytes: 10, pinned: false }];
    const shown = (over: Partial<AgentDoc> = {}) => doc({ places: [place({ copies })], ...over });
    const one = await card(
      t,
      { shown: shown() },
      { answers: { "agents.getCopy": { body: { text: LONG, cut: false } } } },
    );
    const { frame, press } = one;
    await press("See");
    await frame.locator("li").getByRole("button", { name: "See", exact: true }).click();
    const kept = frame.locator("li pre");
    await kept.evaluate((pre, down) => {
      pre.scrollTop = down;
      getSelection()?.selectAllChildren(pre);
    }, DOWN);
    const left = () =>
      kept.evaluate((pre) => ({ top: pre.scrollTop, selected: getSelection()?.toString() }));
    assert.deepEqual(await left(), { top: DOWN, selected: LONG });
    await toldAgain(one, shown);
    assert.deepEqual(await left(), { top: DOWN, selected: LONG });
  });

  it("keeps the file open, and Escape shuts it and gives the focus back", async (t) => {
    const shown = (over: Partial<AgentDoc> = {}) => doc({ places: [outside()], ...over });
    const one = await card(t, { shown: shown(), lines: changed });
    const { frame, shut } = one;
    await tabTo(frame, "See the file");
    await frame.page().keyboard.press("Enter");
    await becomes(() => count(frame, "pre"), 1);
    await toldAgain(one, shown);
    assert.equal(await count(frame, "pre"), 1);
    await shut();
    assert.equal(await count(frame, "pre"), 0);
    assert.equal(await focused(frame), "See the file");
  });

  it("leaves nothing of the first document open on another, where Escape does nothing", async (t) => {
    const copies = [{ copy: 1, bytes: 10, pinned: false }];
    const skill = skillDoc({ places: [outside({ copies, folder: "{home}/.claude/skills" })] });
    const byId = (world: World) => ({
      "agents.get": ({ id }: { id: string }) => (id === DOC ? world.shown : skill),
    });
    const { mine, frame, press, tell } = await card(
      t,
      { shown: skill, lines: changed },
      { answers: byId },
    );
    await press("See");
    await press("See the file");
    await press("Change");
    await tell({ doc: OTHER });
    await eventually(
      () => sent(mine, "agents.getDiff").some((one) => (one as { id: string }).id === OTHER),
      "the other is read",
    );
    const open = async () => ({
      choosing: await offered(frame, "Save"),
      file: await count(frame, "pre"),
      copies: await count(frame, "li"),
    });
    const shut = { choosing: false, file: 0, copies: 0 };
    assert.deepEqual(await open(), shut);
    await frame.evaluate(() =>
      window.addEventListener("keydown", (pressed) => {
        document.body.dataset.taken = String(pressed.defaultPrevented);
      }),
    );
    await inside(frame);
    await frame.page().keyboard.press("Escape");
    await becomes(() => frame.evaluate(() => document.body.dataset.taken), "false");
    assert.deepEqual(await open(), shut);
  });
});

/** A skill on whose card something asked of Tisty has not been answered yet. */
async function waiting(t: TestContext) {
  let answer = () => {};
  const pending = new Promise<{ answer: "declined" }>((done) => {
    answer = () => done({ answer: "declined" });
  });
  const shown = skillDoc({ here: "applied", places: [outside()] });
  const one = await card(
    t,
    { shown, lines: changed },
    { answers: { "agents.setHere": () => pending } },
  );
  await one.press("See the file");
  await one.press("Change");
  await radio(one.frame, "Only Claude Code").click();
  await tabTo(one.frame, "Take it out of this computer");
  await one.frame.page().keyboard.press("Enter");
  await becomes(() => button(one.frame, "Save").isDisabled(), true);
  return { ...one, answer };
}

const WRITING = [
  "Take it out of this computer",
  "Bring the change in",
  "Overwrite with Tisty",
  "Save",
];
const disabled = (frame: Frame) =>
  Promise.all(WRITING.map((name) => button(frame, name).isDisabled()));

describe("while something asked is on its way", () => {
  it("lets nothing else be written until it ends", async (t) => {
    const { frame, answer } = await waiting(t);
    assert.deepEqual(await disabled(frame), [true, true, true, true]);
    answer();
    await becomes(() => disabled(frame), [false, false, false, false]);
  });

  it("does not lose the focus once it ends", async (t) => {
    const { mine, frame, answer } = await waiting(t);
    answer();
    await becomes(() => disabled(frame), [false, false, false, false]);
    await eventually(() => sent(mine, "tree.show").length > 0, "the sidebar is told");
    const held = await frame.evaluate(() =>
      document.activeElement === document.body
        ? "nothing: the page itself"
        : document.activeElement?.textContent,
    );
    assert.equal(held, "Take it out of this computer");
  });

  it("does not take the focus back from where the person moved it meanwhile", async (t) => {
    const { mine, frame, answer } = await waiting(t);
    await button(frame, "Cancel").focus();
    answer();
    await becomes(() => disabled(frame), [false, false, false, false]);
    await eventually(() => sent(mine, "tree.show").length > 0, "the sidebar is told");
    assert.equal(await focused(frame), "Cancel");
  });

  it("goes on where it was when the button pressed is another one by then", async (t) => {
    const one = await card(t, { shown: hookDoc(), hooked: hookLook() });
    const { frame, world } = one;
    await tabTo(frame, "Register");
    world.hooked = hookLook({ state: "registered" });
    await frame.page().keyboard.press("Enter");
    await becomes(() => offered(frame, "Take it out of the agents"), true);
    await becomes(() => focused(frame), "Take it out of the agents");
  });

  it("goes to what comes next when the button pressed is gone by then", async (t) => {
    const one = await card(t, { shown: skillDoc({ here: "applied" }) });
    const { frame, world } = one;
    await tabTo(frame, "Take it out of this computer");
    world.shown = skillDoc({ here: "away" });
    await frame.page().keyboard.press("Enter");
    await becomes(() => offered(frame, "Take it out of this computer"), false);
    const stops = await frame.locator("button, input").allTextContents();
    assert.equal(await focused(frame), stops.at(-1));
  });

  it("shuts with Escape only the last thing opened", async (t) => {
    const { frame, shut, answer } = await waiting(t);
    await inside(frame);
    await shut();
    assert.equal(await offered(frame, "Save"), false);
    assert.equal(await count(frame, "pre"), 1);
    answer();
  });
});
