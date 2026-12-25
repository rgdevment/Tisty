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

  it("registers again in a distro once its check shows an assistant that does not run it", async (t) => {
    const [seat] = hookLook().places;
    assert.ok(seat);
    const places = [{ ...seat, state: "apart" as const }];
    const distros = [{ ...ubuntu, state: "registered" as const }];
    const hooked = hookLook({ state: "registered", places, distros });
    const { mine, frame, press } = await card(t, { shown, hooked });
    const registers = () => frame.getByRole("button", { name: "Register", exact: true }).count();
    await becomes(registers, 1);
    await says(frame, "Registered, not checked");
    await press("Verify", 1);
    await becomes(async () => (await text(frame)).includes("Registered, not checked"), false);
    await becomes(registers, 2);
    await press("Register", 1);
    assert.deepEqual(asked(mine), [
      { method: "agents.setHook", args: { id: DOC, on: true, distro: "{u}" } },
    ]);
  });

  it("says a hook changed in a distro even while its earlier check is open", async (t) => {
    const at = (state: "registered" | "changed") =>
      hookLook({ state: "registered", distros: [{ ...ubuntu, state }] });
    let here = at("registered");
    const { frame, press, tell } = await card(
      t,
      { shown, hooked: here },
      {
        answers: {
          "agents.getHook": (args: { distro?: string }) => (args.distro ? at("registered") : here),
        },
      },
    );
    await press("Verify", 1);
    await becomes(async () => (await text(frame)).includes("not checked"), false);
    here = at("changed");
    await tell();
    await says(frame, "Changed since you registered it");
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

  it("says why an assistant does not run it without being asked, and not that it is registered", async (t) => {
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
    const why = "Factory Droid · Your ~/.factory/hooks.json leaves PreToolUse as an empty list";
    const alone = await card(t, {
      shown,
      hooked: hookLook({ state: "registered", places: [droid] }),
    });
    await says(alone.frame, "Not registered here");
    await says(alone.frame, why);

    await alone.press("Register");
    assert.deepEqual(sent(alone.mine, "agents.setHook"), [{ id: DOC, on: true }]);

    const none = await card(t, { shown, hooked: hookLook({ state: "registered", places: [] }) });
    await says(none.frame, "Not registered here");

    const both = await card(t, {
      shown,
      hooked: hookLook({ state: "registered", places: [seat, droid] }),
    });
    await says(both.frame, "Registered, except in Factory Droid");
    await says(both.frame, why);
    assert.ok(!(await text(both.frame)).includes("Registered, runs this Tisty"));
    await both.press("Verify");
    await becomes(async () => (await text(both.frame)).split(why).length - 1, 1);
  });

  for (const [language, said] of [
    ["en", "Registered, except in "],
    ["es", "Registrado, menos en "],
    ["fr", "Enregistré, sauf dans "],
  ] as const)
    it(`names every assistant that does not run it, however long its name, in ${language}`, async (t) => {
      const [seat] = hookLook().places;
      assert.ok(seat);
      const names = ["work", "a-home-with-quite-a-long-name-of-its-own", "third"].map(
        (home) => `GitHub Copilot CLI · copilot@${home}`,
      );
      for (const missed of [["Factory Droid"], names]) {
        const places = missed.map((name) => ({
          ...seat,
          agent: name,
          name,
          state: "unread" as const,
        }));
        const hooked = hookLook({ state: "registered", places: [seat, ...places] });
        const { frame } = await card(t, { shown, hooked }, { language });
        await says(frame, said + missed.join(", "));
        const spills = () =>
          frame.evaluate(() => {
            const { scrollWidth, clientWidth } = document.documentElement;
            return scrollWidth > clientWidth;
          });
        await becomes(spills, false);
      }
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
