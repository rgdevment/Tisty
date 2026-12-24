import assert from "node:assert/strict";
import { describe, it } from "node:test";
import {
  asked,
  becomes,
  button,
  card,
  count,
  DOC,
  factOf,
  offered,
  onScreen,
  radio,
  says,
  sent,
  skillBody,
  skillDoc,
  skillMeter,
  text,
} from "../agents.ts";

const DAY_MS = 86_400_000;
const yesterday = () => new Date(Date.now() - DAY_MS).toISOString();

describe("a skill", () => {
  it("shows each folder with its state, and its use and cost", async (t) => {
    const { frame } = await card(t, {
      shown: skillDoc(),
      body: skillBody(),
      meters: { hooks: [], skills: [skillMeter({ lastAt: yesterday() })], countsSkills: true },
    });
    const folders = await frame
      .locator("code[title$='SKILL.md']")
      .evaluateAll((all) => all.map((one) => one.closest("div")?.textContent ?? ""));
    assert.equal(folders.length, 2);
    assert.ok(folders[0]?.includes(`${onScreen("~/.claude/skills")}In sync`), folders[0]);
    assert.ok(folders[0]?.includes("Claude Code1.5 kB · None yet"), folders[0]);
    assert.ok(
      folders[1]?.includes(`${onScreen("~/.agents/skills")}About to be written`),
      folders[1],
    );
    assert.ok(folders[1]?.includes("CodexGeminiOne copy they read together · 1.5 kB"), folders[1]);
    assert.equal(
      await factOf(frame, "Use"),
      "3 times in 30 days · last yesterday · the agent chose 2, you 1",
    );
    assert.equal(
      await factOf(frame, "In context"),
      "about 120 tokens always · about 900 more when used",
    );
  });

  it("checks its name, its description, its body and that it was never chosen", async (t) => {
    const { frame } = await card(t, {
      shown: skillDoc(),
      body: skillBody("other", "d".repeat(1025), 501),
      meters: { hooks: [], skills: [skillMeter({ byAgent: 0, byPerson: 3 })], countsSkills: true },
    });
    await says(frame, "Your agents find this skill by its folder, tidy: keep the same name.");
    await says(frame, "Its description is 1,025 characters long; the limit is 1,024.");
    await says(frame, "Its body is 501 lines long");
    await says(frame, "The agent has never chosen it by itself");
  });

  it("shows no use when skills are not counted", async (t) => {
    const { frame } = await card(t, {
      shown: skillDoc(),
      body: skillBody(),
      meters: { hooks: [], skills: [skillMeter({ byAgent: 0 })], countsSkills: false },
    });
    assert.ok((await factOf(frame, "For whom"))?.includes("All your agents"));
    assert.equal(await factOf(frame, "Use"), null);
    assert.equal(await factOf(frame, "In context"), null);
    assert.ok(!(await text(frame)).includes("never chosen"));
  });

  it("is taken out of this computer where it applies", async (t) => {
    const { mine, press } = await card(t, { shown: skillDoc({ here: "applied" }) });
    await press("Take it out of this computer");
    assert.deepEqual(asked(mine), [{ method: "agents.setHere", args: { id: DOC, here: false } }]);
  });

  it("changes whom it is for, showing what would be written for each choice", async (t) => {
    const { mine, frame, world, press } = await card(t, { shown: skillDoc() });
    const save = button(frame, "Save");
    await press("Change");
    assert.equal(await save.isDisabled(), true);
    await radio(frame, "Only the shared folder").click();
    await radio(frame, "Only Claude Code").click();
    await becomes(
      () => sent(mine, "agents.planSkill"),
      [
        { name: "tidy", from: "global", to: "global" },
        { name: "tidy", from: "global", to: "shared" },
        { name: "tidy", from: "global", to: "claude" },
      ],
    );
    await says(frame, onScreen("~/claude"));
    assert.equal(await save.isDisabled(), false);

    world.answer = "declined";
    await press("Save");
    assert.deepEqual(asked(mine), [
      { method: "agents.moveSkill", args: { id: DOC, to: "claude" } },
    ]);
    assert.equal(await offered(frame, "Save"), true);

    world.answer = "done";
    await press("Save");
    await becomes(() => offered(frame, "Save"), false);
  });

  it("waits for the plan from where it was moved to before it can be saved", async (t) => {
    let hold = false;
    let release = () => {};
    const planned = { items: [], next: null };
    const answers = {
      "agents.planSkill": () =>
        hold
          ? new Promise<typeof planned>((done) => {
              release = () => done(planned);
            })
          : planned,
    };
    const shown = skillDoc({ level: "shared" });
    const { mine, frame, world, press, tell } = await card(t, { shown }, { answers });
    const save = button(frame, "Save");
    await press("Give it to all");
    assert.equal(await save.isDisabled(), false);

    hold = true;
    world.shown = skillDoc({ level: "claude" });
    await tell();
    await becomes(() => sent(mine, "agents.planSkill").at(-1), {
      name: "tidy",
      from: "claude",
      to: "global",
    });
    assert.equal(await save.isDisabled(), true);
    release();
    await becomes(() => save.isDisabled(), false);
  });

  it("offers one not for everyone to give it to all, with «all» already chosen", async (t) => {
    const { mine, frame, press } = await card(t, { shown: skillDoc({ level: "shared" }) });
    await press("Give it to all");
    assert.equal(await radio(frame, "All your agents").isChecked(), true);
    assert.deepEqual(sent(mine, "agents.planSkill"), [
      { name: "tidy", from: "shared", to: "global" },
    ]);
    assert.equal(await offered(frame, "Give it to all"), false);
    await press("Save");
    assert.deepEqual(asked(mine), [
      { method: "agents.moveSkill", args: { id: DOC, to: "global" } },
    ]);
  });

  it("has no such link when it is already for everyone", async (t) => {
    const { frame } = await card(t, { shown: skillDoc() });
    assert.equal(await offered(frame, "Change"), true);
    assert.equal(await offered(frame, "Give it to all"), false);
  });
});

const MORE = "button[aria-label='More for this copy']";
const BELOW = 4;

describe("the menu of a skill's folder", () => {
  it("asks Tisty to open it under the button of its folder", async (t) => {
    const shown = skillDoc();
    const { mine, frame } = await card(t, { shown });
    const second = frame.locator(MORE).nth(1);
    await second.click();
    const at = await second.evaluate((one) => {
      const { left, bottom } = one.getBoundingClientRect();
      return { left, bottom };
    });
    await becomes(
      () => sent(mine, "card.openMenu"),
      [{ kind: "agent-place", path: shown.places[1]?.path, x: at.left, y: at.bottom + BELOW }],
    );
  });

  it("is not there with the folder off or a place not allowed", async (t) => {
    const { frame, world, open } = await card(t, { shown: skillDoc() });
    assert.equal(await count(frame, MORE), 2);
    world.shown = skillDoc({ folderOff: true });
    assert.equal(await count(await open(), MORE), 0);
    const [first] = skillDoc().places;
    assert.ok(first);
    world.shown = skillDoc({ places: [{ ...first, state: { kind: "no-consent" } }] });
    assert.equal(await count(await open(), MORE), 0);
  });
});
