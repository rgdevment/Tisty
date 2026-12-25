import assert from "node:assert/strict";
import { describe, it } from "node:test";
import type { Frame } from "playwright-core";
import type { TistyMethods } from "tisty-api";
import { lookIn, type Mine, refuses } from "../../sdk/simulated.mjs";
import { es } from "../../src/words/es.ts";
import {
  becomes,
  button,
  card,
  changed,
  count,
  doc,
  factOf,
  hookDoc,
  hookLook,
  offered,
  onScreen,
  outside,
  quiet,
  radio,
  readOf,
  says,
  sent,
  skillDoc,
  type World,
} from "../agents.ts";

const FAILED = "What Tisty says of failed, in the language of the person.";
const HOOK_UNREAD = "How this hook stands could not be read.";
const WORDS_UNREAD = "The words of this document could not be read.";
const PLAN_UNREAD = "Which files would change could not be read, so it cannot be saved yet.";
const TIMES = 3;

const alerts = (frame: Frame) => frame.locator("[role=alert]").allTextContents();
const failed = refuses("failed");

describe("a first reading that fails", () => {
  for (const rowsAbove of [false, true])
    it(`says why and reads again, with rows above: ${rowsAbove}`, async (t) => {
      let broken = true;
      const answers = (world: World) => ({
        "agents.get": () => (broken ? failed() : world.shown),
      });
      const { mine, frame, press, tell } = await card(t, {}, { answers });
      if (rowsAbove) await tell({ rowsAbove });
      assert.deepEqual(await alerts(frame), [`${FAILED}Try again`]);
      assert.equal(await count(frame, "dl"), 0);

      const before = sent(mine, "agents.get").length;
      broken = false;
      await press("Try again");
      await becomes(() => alerts(frame), []);
      assert.equal(sent(mine, "agents.get").length, before + 1);
      assert.ok((await count(frame, "dl")) > 0);
    });
});

describe("a document whose words cannot be read", () => {
  it("shows the rest, says so with the reason, and reads again", async (t) => {
    let broken = true;
    const answers = (world: World) => ({
      "docs.get": () => (broken ? failed() : readOf(world.body)),
    });
    const { frame, press } = await card(t, { shown: skillDoc() }, { answers });
    assert.deepEqual(await alerts(frame), [`${WORDS_UNREAD}${FAILED}Try again`]);
    assert.ok((await count(frame, "dl")) > 0);

    broken = false;
    await press("Try again");
    await becomes(() => alerts(frame), []);
  });
});

describe("a hook of which it cannot be read how it stands", () => {
  it("shows the rest, says so with the reason, and reads again", async (t) => {
    let broken = true;
    const answers = (world: World) => ({
      "agents.getHook": () => (broken ? failed() : world.hooked),
    });
    const { frame, press } = await card(t, { shown: hookDoc() }, { answers });
    assert.deepEqual(await alerts(frame), [`${HOOK_UNREAD}${FAILED}Try again`]);
    assert.ok(await factOf(frame, "This computer"));
    assert.equal(await offered(frame, "Verify"), false);

    broken = false;
    await press("Try again");
    await becomes(() => alerts(frame), []);
    assert.equal(await offered(frame, "Verify"), true);
  });

  it("asks nothing and says nothing of it without agents.hooks", async (t) => {
    const over = { shown: hookDoc(), hooked: hookLook({ state: "registered" }) };
    const answers = { "agents.getHook": failed };
    const { mine, frame } = await card(t, over, { answers, without: ["agents.hooks"] });
    assert.deepEqual(sent(mine, "agents.getHook"), []);
    assert.deepEqual(await alerts(frame), []);
  });
});

type Planned = TistyMethods["agents.planSkill"]["value"];
const planned: Planned = {
  items: [{ folder: "{home}/all", readers: ["Claude Code"], change: "add" }],
  next: null,
};

describe("what a change of whom a skill is for would write", () => {
  it("is asked again when it could not be known, and only then can be saved", async (t) => {
    let broken = true;
    const answers = { "agents.planSkill": () => (broken ? failed() : planned) };
    const shown = skillDoc({ level: "shared" });
    const { mine, frame, press } = await card(t, { shown }, { answers });
    await press("Give it to all");
    assert.deepEqual(await alerts(frame), [`${PLAN_UNREAD}${FAILED}Try again`]);
    assert.equal(await button(frame, "Save").isDisabled(), true);

    broken = false;
    await press("Try again");
    await says(frame, onScreen("~/all"));
    assert.deepEqual(await alerts(frame), []);
    assert.equal(await button(frame, "Save").isDisabled(), false);
    const choice = { name: "tidy", from: "shared", to: "global" };
    assert.deepEqual(sent(mine, "agents.planSkill"), [choice, choice]);
  });

  it("cannot be saved before it first arrives", async (t) => {
    let arrive = () => {};
    const pending = new Promise<Planned>((done) => {
      arrive = () => done(planned);
    });
    const answers = { "agents.planSkill": () => pending };
    const shown = skillDoc({ level: "shared" });
    const { frame, press } = await card(t, { shown }, { answers });
    await press("Give it to all");
    assert.equal(await radio(frame, "All your agents").isChecked(), true);
    assert.equal(await button(frame, "Save").isDisabled(), true);
    arrive();
    await becomes(() => button(frame, "Save").isDisabled(), false);
  });
});

describe("a choice whose plan is slow to come", () => {
  it("cannot be saved while what is shown is of the choice before", async (t) => {
    let arrive = () => {};
    const slow = new Promise<Planned>((done) => {
      arrive = () =>
        done({ ...planned, items: [{ ...planned.items[0], folder: "{home}/claude" }] });
    });
    const answers = {
      "agents.planSkill": ({ to }: { to: string }) => (to === "claude" ? slow : planned),
    };
    const { mine, frame, press } = await card(
      t,
      { shown: skillDoc({ level: "shared" }) },
      { answers },
    );
    await press("Give it to all");
    assert.equal(await button(frame, "Save").isDisabled(), false);
    await radio(frame, "Only Claude Code").click();
    await becomes(() => sent(mine, "agents.planSkill").length, 2);
    assert.equal(await button(frame, "Save").isDisabled(), true);
    arrive();
    await says(frame, onScreen("~/claude"));
    await becomes(() => button(frame, "Save").isDisabled(), false);
  });
});

/** Draws the card again and again, each time in another language so that it is seen to have. */
async function drawnAgain(mine: Mine, frame: Frame) {
  for (let time = 0; time < TIMES; time += 1) {
    await mine.ask(frame, "look.changed", lookIn("es"));
    await says(frame, es.cancel);
    await mine.ask(frame, "look.changed", lookIn("en"));
    await says(frame, "Cancel");
  }
  await quiet(mine);
}

describe("drawn again", () => {
  for (const [how, answer] of [
    ["known", () => planned],
    ["unknown", failed],
  ] as const)
    it(`asks neither how a file differs nor what would be written, once ${how}`, async (t) => {
      const shown = skillDoc({ places: [outside({ folder: "{home}/.claude/skills" })] });
      const answers = { "agents.planSkill": answer };
      const { mine, frame, press } = await card(t, { shown, lines: changed }, { answers });
      await press("Change");
      const asks = () => [
        sent(mine, "agents.getDiff").length,
        sent(mine, "agents.planSkill").length,
      ];
      assert.deepEqual(asks(), [1, 1]);
      await drawnAgain(mine, frame);
      assert.deepEqual(asks(), [1, 1]);
    });

  it("asks once how a file changed outside differs", async (t) => {
    const shown = doc({ places: [outside()] });
    const { mine, frame } = await card(t, { shown, lines: changed });
    for (let time = 0; time < TIMES; time += 1) {
      await mine.ask(frame, "look.changed", lookIn("es"));
      await says(frame, es.agentOverwrite);
      await mine.ask(frame, "look.changed", lookIn("en"));
      await says(frame, "Overwrite with Tisty");
    }
    await quiet(mine);
    assert.equal(sent(mine, "agents.getDiff").length, 1);
  });
});
