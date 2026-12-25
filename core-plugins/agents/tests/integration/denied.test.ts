import assert from "node:assert/strict";
import { describe, it } from "node:test";
import { refuses, tisty } from "../../sdk/simulated.mjs";
import {
  answersOf,
  becomes,
  called,
  card,
  changed,
  count,
  doc,
  eventually,
  factOf,
  hookDoc,
  hookLook,
  offered,
  outside,
  place,
  quiet,
  says,
  skillDoc,
  text,
  type World,
  worldOf,
} from "../agents.ts";
import { shown, sidebar } from "../sidebar.ts";

const DENIED = "What Tisty says of denied, in the language of the person.";
const no = refuses("denied");
type Card = Awaited<ReturnType<typeof card>>;

const refused = (mine: Card["mine"], method: string) =>
  eventually(
    () => called(mine, method).some((one) => one.refused === "denied"),
    `${method} is refused`,
  );
const alerted = (frame: Card["frame"]) =>
  eventually(
    async () => (await frame.locator("[role=alert]").allTextContents()).join().includes(DENIED),
    "the person is told why",
  );

const distro = { id: "{u}", name: "Ubuntu", state: "waiting" as const, kept: true };
const ran = () => ({ shown: hookDoc(), hooked: hookLook({ state: "registered" }) });
const editedOutside = () => ({ shown: doc({ places: [outside()] }), lines: changed });

const writes: readonly (readonly [string, () => Partial<World>, readonly string[]])[] = [
  [
    "agents.addLead",
    () => ({ shown: doc({ places: [place({ state: { kind: "unled" } })] }) }),
    ["Put the line back"],
  ],
  ["agents.copyRule", () => ({ shown: doc({ copyTo: ["codex"] }) }), ["Copy to Codex's rule"]],
  ["agents.keep", editedOutside, ["Overwrite with Tisty"]],
  [
    "agents.moveSkill",
    () => ({ shown: skillDoc({ level: "shared" }) }),
    ["Give it to all", "Save"],
  ],
  [
    "agents.setHere",
    () => ({ shown: skillDoc({ here: "applied" }) }),
    ["Take it out of this computer"],
  ],
  ["agents.setHook", () => ({ shown: hookDoc() }), ["Register"]],
  ["agents.runHook", ran, ["Verify", "Try it once"]],
  [
    "agents.setHookEntry",
    () => ({
      shown: hookDoc(),
      hooked: hookLook({
        state: "registered",
        originals: [{ agent: "claude-code", path: "{home}/s.json", state: "offer" }],
      }),
    }),
    ["Take out Claude Code's entry"],
  ],
];

describe("what Tisty refuses on the card", () => {
  for (const [method, over, presses] of writes)
    it(`says why when ${method} is denied`, async (t) => {
      const { mine, frame, press } = await card(t, over(), { answers: { [method]: no } });
      for (const name of presses) await press(name);
      await refused(mine, method);
      await alerted(frame);
    });

  for (const [method, permission] of [
    ["agents.get", "agents.read"],
    ["agents.get", "docs.read"],
  ] as const)
    it(`says only why it could not be read without ${permission}`, async (t) => {
      const { mine, frame } = await card(t, {}, { without: [permission] });
      await refused(mine, method);
      await says(frame, DENIED);
      assert.equal(await count(frame, "dl"), 0);
    });

  it("says why when its words are denied, and shows the rest", async (t) => {
    const { mine, frame } = await card(t, {}, { answers: { "docs.get": no } });
    await refused(mine, "docs.get");
    await says(frame, DENIED);
    assert.ok((await count(frame, "dl")) > 0);
  });

  it("says nothing of how a hook runs without agents.hooks", async (t) => {
    const { mine, frame } = await card(t, ran(), { without: ["agents.hooks"] });
    assert.deepEqual(called(mine, "agents.getHook"), []);
    assert.equal(await count(frame, "[role=alert]"), 0);
    assert.equal(await factOf(frame, "This computer"), "Not registered here");
    assert.equal(await offered(frame, "Verify"), false);
  });

  it("shows a skill without its use when the figures are denied", async (t) => {
    const { mine, frame } = await card(
      t,
      { shown: skillDoc() },
      { answers: { "agents.getMeters": no } },
    );
    await refused(mine, "agents.getMeters");
    assert.equal(await factOf(frame, "Use"), null);
    assert.ok(await factOf(frame, "For whom"));
  });

  it("says why there is nothing to compare when the difference is denied", async (t) => {
    const { mine, frame, press } = await card(t, editedOutside(), {
      answers: { "agents.getDiff": no },
    });
    await press("See the file");
    await refused(mine, "agents.getDiff");
    await says(frame, DENIED);
  });

  it("says why a kept copy cannot be read", async (t) => {
    const copies = [{ copy: 1, bytes: 1, pinned: false }];
    const { mine, frame, press } = await card(
      t,
      { shown: doc({ places: [place({ copies })] }) },
      { answers: { "agents.getCopy": no } },
    );
    await press("See");
    await frame.locator("li").getByRole("button", { name: "See", exact: true }).click();
    await refused(mine, "agents.getCopy");
    await alerted(frame);
    assert.equal(await count(frame, "li pre"), 0);
  });

  it("shows the choices for a skill without what each would write", async (t) => {
    const { mine, frame, press } = await card(
      t,
      { shown: skillDoc() },
      { answers: { "agents.planSkill": no } },
    );
    await press("Change");
    await refused(mine, "agents.planSkill");
    assert.equal(await offered(frame, "Save"), true);
    assert.equal(await count(frame, ".plan"), 0);
    assert.ok(!(await text(frame)).includes("Written: a new copy"));
  });

  it("shuts the check of a distro and says why when it cannot be read", async (t) => {
    const hooked = hookLook({ distros: [distro] });
    const onlyHere = (world: World) => ({
      "agents.getHook": ({ distro }: { distro?: string }) => (distro ? no() : world.hooked),
    });
    const { mine, frame, press } = await card(
      t,
      { shown: hookDoc(), hooked },
      { answers: onlyHere },
    );
    await press("Verify", 1);
    await refused(mine, "agents.getHook");
    await alerted(frame);
    assert.equal(await count(frame, ".checked"), 0);
  });

  it("copies a rule for Cursor, and says so", async (t) => {
    const { mine, frame, press } = await card(t, { shown: doc({ clipboard: true }) });
    await press("Copy for Cursor");
    assert.deepEqual(
      called(mine, "ui.copy").map((one) => [one.args, one.refused]),
      [[{ text: "Use tabs" }, null]],
    );
    await says(frame, "Copied. Paste it in Cursor");
  });

  it("says why the words of a rule could not be copied", async (t) => {
    const shown = doc({ places: [place({ state: { kind: "fronted" } })] });
    const { mine, frame, press } = await card(t, { shown }, { answers: { "ui.copy": no } });
    await press("Copy its text");
    await refused(mine, "ui.copy");
    await alerted(frame);
    assert.equal(await count(frame, ".copying [role=status]"), 0);
  });

  it("says why neither a path nor a menu could be had without ui.cards", async (t) => {
    const without = ["ui.cards"];
    const mine = await tisty(t, {
      without,
      answers: { ...answersOf(worldOf({ shown: skillDoc() })) },
    });
    const frame = await mine.open("card.html");
    await refused(mine, "card.resize");
    await frame.getByRole("button", { name: "Copy the path" }).first().click();
    await refused(mine, "card.copyPath");
    await alerted(frame);
    await frame.getByRole("button", { name: "More for this copy" }).first().click();
    await refused(mine, "card.openMenu");
    await quiet(mine);
    await alerted(frame);
  });
});

const onceNo = <T>(then: () => T) => {
  let asked = false;
  return (): T => {
    if (asked) return then();
    asked = true;
    return no();
  };
};
const unalerted = (frame: Card["frame"]) =>
  eventually(
    async () => !(await frame.locator("[role=alert]").allTextContents()).join().includes(DENIED),
    "what was refused before is no longer said",
  );

describe("what was refused before", () => {
  it("is no longer said once a stopped distro is verified", async (t) => {
    const hooked = hookLook({ distros: [distro] });
    const answers = (world: World) => {
      const inDistro = onceNo(() => world.hooked);
      return {
        "agents.getHook": (args: { distro?: string }) => (args.distro ? inDistro() : world.hooked),
      };
    };
    const { frame, press } = await card(t, { shown: hookDoc(), hooked }, { answers });
    await press("Verify", 1);
    await alerted(frame);
    await press("Verify", 1);
    await unalerted(frame);
    assert.equal(await count(frame, ".checked"), 1);
  });

  it("is no longer said once a kept copy is read", async (t) => {
    const copies = [{ copy: 1, bytes: 1, pinned: false }];
    const read = () => ({ body: { text: "the whole file", cut: false } });
    const { frame, press } = await card(
      t,
      { shown: doc({ places: [place({ copies })] }) },
      { answers: { "agents.getCopy": onceNo(read) } },
    );
    await press("See");
    const see = frame.locator("li").getByRole("button", { name: "See", exact: true });
    await see.click();
    await alerted(frame);
    await see.click();
    await unalerted(frame);
  });

  const fronted = () => doc({ places: [place({ state: { kind: "fronted" } })] });
  for (const [method, shown, name] of [
    ["ui.copy", fronted, "Copy its text"],
    ["card.copyPath", skillDoc, "Copy the path"],
    ["card.openMenu", skillDoc, "More for this copy"],
  ] as const)
    it(`is no longer said once ${method} works`, async (t) => {
      const answers = { [method]: onceNo(() => null) };
      const { frame, press } = await card(t, { shown: shown() }, { answers });
      await press(name);
      await alerted(frame);
      await press(name);
      await unalerted(frame);
    });

  it("is no longer said once they try again", async (t) => {
    const planned = () => ({ items: [], next: null });
    const answers = { "agents.planSkill": onceNo(planned), "card.copyPath": no };
    const shown = skillDoc({ level: "shared" });
    const { frame, press } = await card(t, { shown }, { answers });
    const refusals = () => frame.locator("p.trouble").count();
    await press("Give it to all");
    await press("Copy the path");
    await eventually(async () => (await refusals()) === 1, "the path is refused");
    await press("Try again");
    await eventually(async () => (await refusals()) === 0, "the refusal is no longer said");
  });
});

describe("what Tisty refuses behind the sidebar", () => {
  for (const [method, permission] of [
    ["agents.check", "agents.read"],
    ["agents.list", "agents.read"],
    ["docs.listFolders", "docs.read"],
    ["tree.show", "ui.trees"],
  ] as const)
    it(`draws no rows of its own without ${permission}: ${method}`, async (t) => {
      const { mine } = await sidebar(t, { without: [permission] });
      await refused(mine, method);
      assert.equal(shown(mine), 0);
    });

  for (const [method, permission] of [
    ["agents.listHooks", "agents.hooks"],
    ["docs.list", "docs.read"],
  ] as const)
    it(`draws no rows of its own when ${method} is denied for ${permission}`, async (t) => {
      const { mine } = await sidebar(t, { answers: { [method]: no } });
      await refused(mine, method);
      assert.equal(shown(mine), 0);
    });

  for (const [command, method, permission] of [
    ["rule-new", "agents.createRule", "agents.write"],
    ["skill-new", "agents.createSkill", "agents.write"],
    ["hook-new", "agents.createHook", "agents.hooks"],
  ] as const)
    it(`tells Tisty ${command} was not done without ${permission}`, async (t) => {
      const { mine, run } = await sidebar(t, { without: [permission] });
      const said = await run(command);
      assert.equal(said.ok, false);
      await refused(mine, method);
      await becomes(() => called(mine, "ui.open").filter((one) => one.refused === null), []);
    });

  it("says rule-new was done though what it made cannot be opened without ui.open", async (t) => {
    const { mine, run } = await sidebar(t, { without: ["ui.open"] });
    const said = await run("rule-new");
    assert.equal(said.ok, true);
    await refused(mine, "ui.open");
    await becomes(() => shown(mine), 2);
  });
});
