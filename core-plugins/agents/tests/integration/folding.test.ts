import assert from "node:assert/strict";
import { describe, it } from "node:test";
import type { AgentDoc } from "tisty-api";
import { refuses } from "../../sdk/simulated.mjs";
import {
  becomes,
  button,
  card,
  changed,
  count,
  doc,
  focused,
  hookDoc,
  hookLook,
  meter,
  offered,
  outside,
  saying,
  says,
  sent,
  skillDoc,
  text,
} from "../agents.ts";

const edited = () => ({ shown: doc({ places: [outside()] }), lines: changed });
const has = async (frame: Parameters<typeof text>[0], part: string) =>
  (await text(frame)).includes(part);
const boxed = (frame: Parameters<typeof text>[0]) =>
  frame.evaluate(() => document.querySelector("dl")?.classList.contains("goes-on"));

describe("Escape and closing", () => {
  it("folds the comparison and gives the focus back to its button", async (t) => {
    const { frame, press, shut } = await card(t, edited());
    await press("See the file");
    await shut();
    assert.equal(await count(frame, "pre"), 0);
    assert.equal(await focused(frame), "See the file");
    await press("See the file");
    await press("Hide the file");
    assert.equal(await count(frame, "pre"), 0);
    assert.equal(await focused(frame), "See the file");
  });

  it("folds the last thing opened first", async (t) => {
    const shown = skillDoc({ places: [outside()] });
    const { frame, press, shut } = await card(t, { shown, lines: changed });
    await press("See the file");
    await press("Change");
    await shut();
    assert.equal(await offered(frame, "Save"), false);
    assert.equal(await count(frame, "pre"), 1);
    assert.equal(await focused(frame), "Change");
    await shut();
    assert.equal(await count(frame, "pre"), 0);
    assert.equal(await focused(frame), "See the file");
  });

  it("gives the focus back to «Change» on Cancel", async (t) => {
    const { frame, press } = await card(t, { shown: skillDoc() });
    await press("Change");
    await press("Cancel");
    assert.equal(await offered(frame, "Save"), false);
    assert.equal(await focused(frame), "Change");
  });

  it("folds the details of a hook's check", async (t) => {
    const { frame, press, shut } = await card(t, { shown: hookDoc() });
    await press("Verify");
    await shut();
    assert.equal(await has(frame, "Registered, runs this Tisty"), false);
    assert.equal(await focused(frame), "Verify");
  });

  it("says a hook's latest call ran an earlier version only while the new one waits", async (t) => {
    const OLDER = "ran an earlier version";
    const metered = (version: string | null) => ({
      hooks: [meter({ version })],
      skills: [],
      countsSkills: true,
    });
    const { frame, world, open } = await card(t, {
      shown: hookDoc(),
      hooked: hookLook({ state: "changed", version: "v2" }),
      meters: metered("v1"),
    });
    await says(frame, OLDER);
    for (const [state, version] of [
      ["changed", "v2"],
      ["changed", null],
      ["registered", "v1"],
    ] as const) {
      world.hooked = hookLook({ state, version: "v2" });
      world.meters = metered(version);
      const again = await open();
      await says(again, "4 of 5");
      assert.equal(await has(again, OLDER), false);
    }
  });

  it("folds the details of a hook's grade", async (t) => {
    const meters = { hooks: [meter()], skills: [], countsSkills: true };
    const { frame, press, shut } = await card(t, { shown: hookDoc(), meters });
    await press("Details");
    assert.equal(await offered(frame, "Hide details"), true);
    await shut();
    assert.equal(await focused(frame), "Details");
  });

  it("says why there is nothing to compare, and still shows the file", async (t) => {
    const { frame, press, tell } = await card(t, edited(), {
      answers: { "agents.getDiff": refuses("missing") },
    });
    await saying(frame, "It is not here, or this plugin may not see it.");
    await tell();
    await press("See the file");
    await says(frame, "It is not here");
    await press("The whole file");
    await becomes(() => has(frame, "It is not here"), false);
  });

  it("reads a distro again once a hook is registered there", async (t) => {
    const distros = [{ id: "{u}", name: "Ubuntu", state: "waiting" as const, kept: true }];
    const { mine, press } = await card(t, { shown: hookDoc(), hooked: hookLook({ distros }) });
    const looks = () =>
      sent(mine, "agents.getHook").filter((one) => "distro" in (one as object)).length;
    await press("Verify", 1);
    assert.equal(looks(), 1);
    await press("Register", 1);
    await becomes(looks, 2);
  });

  it("says a file may hold a secret, and not that a permission lacks", async (t) => {
    const { frame, press, tell } = await card(
      t,
      { shown: doc({ places: [outside()] }) },
      { answers: { "agents.getDiff": refuses("unfit", { cause: "secret" }) } },
    );
    await saying(frame, "Tisty does not let this plugin do that.");
    await tell();
    await press("See the file");
    await says(frame, "may hold a secret");
    assert.equal(await has(frame, "permission"), false);
  });

  for (const [language, brings, why] of [
    ["en", "Bring the change in", "Tisty does not bring it in. Take the secret out of that file"],
    ["es", "Traer el cambio", "ni Tisty lo trae. Quita el secreto de ese archivo"],
    ["fr", "Importer le changement", "Tisty ne l'importe pas. Retire le secret de ce fichier"],
  ] as const)
    it(`says why a file with a secret does not come in, in ${language}`, async (t) => {
      const secret = refuses("unfit", { cause: "secret" });
      const { frame, press } = await card(
        t,
        { shown: doc({ places: [outside()] }) },
        { language, answers: { "agents.getDiff": secret, "agents.keep": secret } },
      );
      const times = async () => (await text(frame)).split(why).length - 1;
      assert.equal(await times(), 0);
      await press(brings);
      await becomes(times, 1);
    });

  for (const cause of ["change", "link", null])
    it(`speaks of no secret when the cause is ${cause}`, async (t) => {
      const { frame, press, tell } = await card(
        t,
        { shown: doc({ places: [outside()] }) },
        { answers: { "agents.getDiff": refuses("unfit", { cause }) } },
      );
      await saying(frame, "That does not fit here.");
      await tell();
      await press("See the file");
      await says(frame, "That does not fit here.");
      assert.equal(await has(frame, "may hold a secret"), false);
    });

  it("forgets a failed read once another succeeds", async (t) => {
    let failing = true;
    const shown: AgentDoc = doc();
    const get = () => (failing ? refuses("timeout")() : shown);
    const { frame, tell } = await card(t, {}, { answers: { "agents.get": get } });
    await saying(frame, null);
    await tell();
    await says(frame, "took too long");
    failing = false;
    await tell();
    await says(frame, "Read by");
    assert.equal(await has(frame, "took too long"), false);
  });

  it("goes on with the box of the rows Tisty drew above, and has its own when there is none", async (t) => {
    const { frame, tell } = await card(t, {}, { rowsAbove: true });
    assert.equal(await boxed(frame), true);
    await tell({ rowsAbove: false });
    assert.equal(await boxed(frame), false);
  });

  it("says its height again after each change of the document", async (t) => {
    const { mine, frame, tell } = await card(t);
    const before = sent(mine, "card.resize").length;
    const height = await frame.evaluate(() =>
      Math.ceil(document.getElementById("root")?.getBoundingClientRect().height ?? Number.NaN),
    );
    await tell();
    assert.equal(sent(mine, "card.resize").length, before + 1);
    assert.deepEqual(sent(mine, "card.resize").at(-1), { height });
    assert.equal(await button(frame, "Copy the path").count(), 1);
  });
});
