import assert from "node:assert/strict";
import { describe, it } from "node:test";
import {
  asked,
  becomes,
  card,
  DOC,
  factOf,
  hookDoc,
  hookLook,
  meter,
  offered,
  says,
  sent,
  text,
} from "../agents.ts";

const shown = hookDoc();
const ubuntu = { id: "{u}", name: "Ubuntu", state: "waiting" as const, kept: true };
const metered = (over: Parameters<typeof meter>[0] = {}) => ({
  hooks: [meter(over)],
  skills: [],
  countsSkills: true,
});

describe("a hook", () => {
  it("leaves when it runs to Tisty, and registers it", async (t) => {
    const { mine, frame, press } = await card(t, { shown });
    assert.equal(await factOf(frame, "Runs"), null);
    await press("Register");
    assert.deepEqual(asked(mine), [{ method: "agents.setHook", args: { id: DOC, on: true } }]);
    assert.equal(await offered(frame, "Take it out of the agents"), false);
  });

  it("takes out a registered one", async (t) => {
    const hooked = hookLook({ state: "registered" });
    const { mine, press } = await card(t, { shown, hooked });
    await press("Take it out of the agents");
    assert.deepEqual(asked(mine), [{ method: "agents.setHook", args: { id: DOC, on: false } }]);
  });

  it("registers and takes out in a distro", async (t) => {
    const distros = [
      { id: "{u}", name: "Ubuntu", state: "registered" as const, kept: true },
      { id: "{d}", name: "Debian", state: "waiting" as const, kept: true },
    ];
    const hooked = hookLook({ state: "registered", distros });
    const { mine, press } = await card(t, { shown, hooked });
    await press("Take it out of the agents", 1);
    await press("Register");
    assert.deepEqual(
      asked(mine).map((one) => one.args),
      [
        { id: DOC, on: false, distro: "{u}" },
        { id: DOC, on: true, distro: "{d}" },
      ],
    );
  });

  it("verifies here and in a distro, and says when nothing can run it", async (t) => {
    const hooked = hookLook({ needs: "py", distros: [ubuntu] });
    const { mine, frame, press } = await card(t, { shown, hooked });
    assert.ok(!(await text(frame)).includes("Tisty finds nothing here"));
    await press("Verify");
    await says(frame, "Tisty finds nothing here to run a .py script.");
    await says(frame, "Claude Code · Registered, runs this Tisty");
    await press("Verify", 1);
    assert.ok(
      sent(mine, "agents.getHook").some(
        (one) => JSON.stringify(one) === JSON.stringify({ id: DOC, distro: "{u}" }),
      ),
    );
  });

  it("names the command Tisty looked for when an assistant is not here", async (t) => {
    const [seat] = hookLook().places;
    assert.ok(seat);
    const hooked = hookLook({
      places: [
        { ...seat, state: "not-installed", sought: "claude" },
        { ...seat, agent: "cursor", name: "Cursor", state: "not-installed" },
      ],
    });
    const { frame, press } = await card(t, { shown, hooked });
    await press("Verify");
    await says(
      frame,
      "Claude Code · Not found here: Tisty looks for its claude command on the PATH",
    );
    await says(frame, "Cursor · Not installed here");
  });

  it("says first that the door is closed, and what a Droid hook would override", async (t) => {
    const [seat] = hookLook().places;
    assert.ok(seat);
    const droid = {
      ...seat,
      agent: "factory",
      name: "Factory Droid",
      path: "{home}/.factory/hooks.json",
      state: "would-override" as const,
      wouldOverride: { why: "emptied" as const, event: "PreToolUse" },
    };
    const hooked = hookLook({ doorOpen: false, needs: "py", places: [droid], distros: [ubuntu] });
    const { frame, press } = await card(t, { shown, hooked });
    const firsts = () => frame.locator(".checked .amber:first-child").allTextContents();
    const shut = "The agents' door is closed, so the hook lets everything through without running";

    await press("Verify");
    await becomes(firsts, [shut]);
    await says(
      frame,
      "Factory Droid · Your ~/.factory/hooks.json leaves PreToolUse as an empty list, so take that list out and try again.",
    );
    assert.ok(!(await text(frame)).includes("Written your own way"));

    await press("Verify", 1);
    await becomes(firsts, [shut, shut]);
  });

  it("shows its score and opens the details", async (t) => {
    const hooked = hookLook({ state: "registered" });
    const { frame, press } = await card(t, { shown, hooked, meters: metered() });
    await says(frame, "4 of 5");
    assert.ok(!(await text(frame)).includes("Reliability"));
    await press("Details");
    await says(frame, "Reliability");
    await says(frame, "Every call was checked.");
    await press("Hide details");
    await becomes(async () => (await text(frame)).includes("Reliability"), false);
  });

  for (const [name, said] of [
    ["gemini-cli", "Gemini CLI"],
    ["copilot@work", "GitHub Copilot CLI · copilot@work"],
  ] as const)
    it(`names ${name} in its score as ${said}`, async (t) => {
      const hooked = hookLook({ state: "registered" });
      const { score } = meter();
      assert.ok(score);
      const part = { kind: "fits", grade: 2, why: "unasked", name, advice: null } as const;
      const meters = metered({ score: { ...score, parts: [part] } });
      const { frame, press } = await card(t, { shown, hooked, meters });
      await press("Details");
      await says(frame, `${said} calls it without your yes.`);
    });
});
