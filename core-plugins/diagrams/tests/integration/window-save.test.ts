import assert from "node:assert/strict";
import { test } from "node:test";
import { refuses } from "../../sdk/simulated.mjs";
import { en } from "../../src/words/en.ts";
import {
  argsOf,
  asked,
  diagramWindow,
  eventually,
  FLOW,
  held,
  quiet,
  SEQUENCE,
  said,
} from "../diagrams.ts";

const MINE = `${SEQUENCE}  B->>A: adios\n`;
const MAP = "mindmap\n  root((Viaje))\n    Ruta\n";
const TABLE = "erDiagram\n  ORDER {\n    int id\n  }\n";
const writing = () => held<null>();
const kinds = (items: readonly { id: string; active?: boolean }[]) =>
  items.flatMap((one) => (one.active ? [one.id] : []));

test("the window tells Tisty there is nothing to save and the kind it holds, and draws no header", async (t) => {
  const page = await diagramWindow(t);

  assert.equal(page.nothingToSave(), true);
  assert.equal(await page.text.inputValue(), SEQUENCE);
  assert.deepEqual(kinds(page.items()), ["kind-other"]);
  assert.equal(await page.frame.locator("header").count(), 0);
  const shown = (await page.frame.locator("body").textContent()) ?? "";
  for (const word of [en.export, "Save to"]) assert.ok(!shown.includes(word), word);
  assert.equal(page.holds(), null);
});

test("changed text is not saved yet, and is held until it matches again", async (t) => {
  const page = await diagramWindow(t);

  await page.text.fill(MINE);
  await page.saveable(true);
  await page.says(MINE);

  await page.text.fill(SEQUENCE);
  await page.saveable(false);
  await page.says(null);
  await quiet();
  assert.equal(asked(page.mine, "block.hold").length, 3);
});

test("a closing line break is no change, as Rust writes the text back", async (t) => {
  const page = await diagramWindow(t, { source: "sequenceDiagram\n  A->>B: hola" });

  await page.text.fill("sequenceDiagram\n  A->>B: hola\n");
  await quiet();

  assert.equal(page.nothingToSave(), true);
  assert.equal(asked(page.mine, "block.hold").length, 1);
});

test("the kind held is named as the text goes from one to another", async (t) => {
  const page = await diagramWindow(t, { source: FLOW });
  await eventually(() => kinds(page.items()).join() === "kind-flowchart", "not named");

  await page.text.fill(SEQUENCE);

  await eventually(() => kinds(page.items()).join() === "kind-other", "not renamed");
});

test("the text is written once, with no save offered meanwhile, and is saved after", async (t) => {
  const write = writing();
  const page = await diagramWindow(t, { answers: { "block.update": write.answering } });
  await page.text.fill(MINE);
  await page.saveable(true);

  await page.save();
  await page.save();
  await eventually(() => page.writes().length === 1, "not written");
  await page.saveable(false);
  assert.equal(page.holds(), MINE);

  write.all[0].answer(null);

  await page.says(null);
  await quiet();
  assert.deepEqual(page.writes(), [{ source: MINE }]);
  assert.equal(page.nothingToSave(), true);
});

test("Control and S write, and keep the browser from saving the page", async (t) => {
  const page = await diagramWindow(t);
  await page.frame.evaluate(() => {
    window.addEventListener("keydown", (event) => {
      if (event.code === "KeyS") Reflect.set(window, "prevented", event.defaultPrevented);
    });
  });
  await page.text.fill(MINE);
  await page.saveable(true);

  await page.text.press("Control+s");

  await eventually(() => page.writes().length === 1, "not written");
  assert.deepEqual(page.writes(), [{ source: MINE }]);
  assert.equal(await page.frame.evaluate(() => Reflect.get(window, "prevented")), true);
});

test("a layout that writes no Latin letter writes with the key pressed", async (t) => {
  const page = await diagramWindow(t);
  await page.text.fill(MINE);
  await page.saveable(true);

  await page.frame.evaluate(() =>
    window.dispatchEvent(
      new KeyboardEvent("keydown", { key: "ы", code: "KeyS", ctrlKey: true, cancelable: true }),
    ),
  );

  await eventually(() => page.writes().length === 1, "not written");
});

test("nothing is written with nothing changed, with another key or without the command key", async (t) => {
  const page = await diagramWindow(t);
  await page.text.press("Control+s");
  await page.text.fill(MINE);
  await page.saveable(true);
  await page.text.press("Control+d");
  await page.text.press("s");
  await quiet();

  assert.deepEqual(page.writes(), []);
});

test("S pressed many times while writing writes only once", async (t) => {
  const write = writing();
  const page = await diagramWindow(t, { answers: { "block.update": write.answering } });
  await page.text.fill(MINE);
  await page.saveable(true);

  await page.text.press("Control+s");
  await page.text.press("Control+s");
  await eventually(() => write.all.length === 1, "not written");
  write.all[0].answer(null);
  await page.says(null);
  await page.text.press("Control+s");
  await quiet();

  assert.equal(page.writes().length, 1);
});

test("a refused write is said, stays unsaved and can be tried again", async (t) => {
  const write = writing();
  const page = await diagramWindow(t, { answers: { "block.update": write.answering } });
  await page.text.fill(MINE);
  await page.saveable(true);

  await page.save();
  await eventually(() => write.all.length === 1, "not written");
  write.all[0].refuse("denied");

  await page.alert.waitFor();
  assert.equal(await page.alert.textContent(), `${en.notSaved} ${said("denied")}`);
  await page.saveable(true);
  assert.equal(page.holds(), MINE);

  await page.save();
  await page.alert.waitFor({ state: "detached" });
  await eventually(() => write.all.length === 2, "not tried again");
  write.all[1].answer(null);

  await page.says(null);
  await page.saveable(false);
  assert.deepEqual(page.writes(), [{ source: MINE }, { source: MINE }]);
});

test("it is saved against the text written, not the one typed while it was being written", async (t) => {
  const write = writing();
  const page = await diagramWindow(t, { answers: { "block.update": write.answering } });
  const later = `${SEQUENCE}  B->>A: two\n`;
  await page.text.fill(`${SEQUENCE}  B->>A: one\n`);
  await page.saveable(true);

  await page.save();
  await eventually(() => write.all.length === 1, "not written");
  await page.text.fill(later);
  write.all[0].answer(null);

  await page.saveable(true);
  await quiet();
  assert.equal(page.holds(), later);
  assert.equal(page.nothingToSave(), false);
});

test("the header names each kind the manifest declares and whether Save has something to do", async (t) => {
  const page = await diagramWindow(t, { source: FLOW });
  await eventually(() => kinds(page.items()).join() === "kind-flowchart", "not named");

  assert.deepEqual(page.items(), [
    { kind: "bar", id: "kind-mindmap", active: false },
    { kind: "bar", id: "kind-erdiagram", active: false },
    { kind: "bar", id: "kind-flowchart", active: true },
    { kind: "bar", id: "kind-classdiagram", active: false },
    { kind: "bar", id: "kind-other", active: false },
    { kind: "bar", id: "save", disabled: true },
  ]);
});

test("the header is told again only when what it says changes", async (t) => {
  const page = await diagramWindow(t);
  await page.text.fill(`${SEQUENCE}  B->>A: one\n`);
  await page.saveable(true);
  await page.text.fill(`${SEQUENCE}  B->>A: two\n`);
  await page.says(`${SEQUENCE}  B->>A: two\n`);
  await quiet();

  const told = argsOf(page.mine, "ui.setItems").map((one) => JSON.stringify(one));
  assert.equal(told.length > 1, true);
  for (const [at, one] of told.entries()) assert.notEqual(one, told[at - 1]);
});

test("the window goes on working when Tisty takes no items", async (t) => {
  const page = await diagramWindow(t, { without: ["ui.bars"] });
  await page.text.fill(MINE);

  await page.save();

  await eventually(() => page.writes().length === 1, "not written");
});

test("the Save command is answered with nothing, and writes the text typed since it opened", async (t) => {
  const page = await diagramWindow(t);
  await page.text.fill(MINE);
  await page.saveable(true);

  const said = await page.save();

  assert.equal(said.value, null);
  await eventually(() => page.writes().length === 1, "not written");
  assert.deepEqual(page.writes(), [{ source: MINE }]);
});

const later = (ms: number) => new Promise((done) => setTimeout(done, ms));
const busy = () => {
  const at: number[] = [];
  const told: unknown[] = [];
  return {
    at,
    told,
    answer: (args: unknown) => {
      at.push(Date.now());
      told.push(args);
      return refuses("busy")();
    },
  };
};

test("a header Tisty is too busy for is told again, until the window hears otherwise", async (t) => {
  const tisty = busy();
  await diagramWindow(t, { answers: { "ui.setItems": tisty.answer } });

  await eventually(() => tisty.at.length >= 3, "it was told once");
  const first = tisty.at[0];
  await eventually(() => tisty.at.some((one) => one - first >= 1_500), "it was let go");
});

test("a header refused for another reason is not told again", async (t) => {
  const page = await diagramWindow(t, { answers: { "ui.setItems": refuses("failed") } });
  await later(2_000);

  assert.equal(asked(page.mine, "ui.setItems").length, 1);
});

test("newer news for the header is the only one that stays with Tisty", async (t) => {
  let full = true;
  const taken: { items: { id: string; disabled?: boolean }[] }[] = [];
  const page = await diagramWindow(t, {
    answers: {
      "ui.setItems": (args) => {
        const still = args.items.some((one) => "disabled" in one && one.disabled === true);
        if (full && still) return refuses("busy")();
        taken.push(args as never);
        return null;
      },
    },
  });

  await page.text.fill(MINE);
  await eventually(() => taken.length > 0, "the news was not told");
  full = false;
  await later(2_000);

  assert.equal(
    taken.at(-1)?.items.find((one) => one.id === "save")?.disabled,
    false,
    `Tisty last took ${JSON.stringify(taken.at(-1))}`,
  );
});

test("a refused write for being busy says it could not be saved", async (t) => {
  const page = await diagramWindow(t, { answers: { "block.update": refuses("busy") } });
  await page.text.fill(MINE);
  await page.saveable(true);

  await page.save();

  await page.alert.waitFor();
  assert.equal(await page.alert.textContent(), `${en.notSaved} ${said("busy")}`);
  assert.equal(await page.button(en.keepMine).count(), 0);
  assert.deepEqual(asked(page.mine, "block.get").length, 1);
});

test("a window Tisty will not let hold its words still writes them", async (t) => {
  const page = await diagramWindow(t, { answers: { "block.hold": refuses("denied") } });
  await page.text.fill(MINE);
  await page.saveable(true);

  await page.save();

  await eventually(() => page.writes().length === 1, "not written");
  await page.alert.waitFor({ state: "detached" });
});

const lets = (refused: (source: string | null) => boolean) => ({
  "block.hold": ({ source }: { source: string | null }) =>
    refused(source) ? refuses("denied")() : null,
});

test("words Tisty will not hold are said, and it is left to ask before closing, until it takes them", async (t) => {
  const page = await diagramWindow(t, { answers: lets((source) => source === MINE) });

  await page.text.fill(MINE);

  await page.alert.waitFor();
  assert.equal(await page.alert.textContent(), en.notHeld);
  await page.says("");

  const next = `${MINE}  A->>B: bien\n`;
  await page.text.fill(next);
  await page.alert.waitFor({ state: "detached" });
  await page.says(next);
});

test("a refusal that comes late, once newer words are held, says nothing", async (t) => {
  const first = held<null>();
  const page = await diagramWindow(t, {
    answers: {
      "block.hold": ({ source }) => (source === MINE ? first.answering() : null),
    },
  });
  const next = `${MINE}  A->>B: bien\n`;
  await page.text.fill(MINE);
  await eventually(() => first.all.length === 1, "the words are being held");
  await page.text.fill(next);
  await page.says(next);

  first.all[0].refuse("denied");
  await quiet();

  assert.equal(await page.alert.count(), 0);
  assert.equal(page.holds(), next);
});

test("a refusal to hear there is nothing to hold says nothing", async (t) => {
  const page = await diagramWindow(t, { answers: lets((source) => source === null) });
  await quiet();

  assert.equal(await page.alert.count(), 0);
  assert.deepEqual(argsOf(page.mine, "block.hold"), [{ source: null }]);
});

test("a name still being written is held before its field is left, and let go when it is left as it was", async (t) => {
  const page = await diagramWindow(t, { source: FLOW });
  const shape = page.frame.locator(".react-flow__node").first();
  const naming = shape.locator("input");

  await shape.dblclick();
  await naming.pressSequentially("Pay");
  await eventually(() => page.holds() !== null, "a half written name is not held");
  await page.text.waitFor();
  assert.equal(await page.text.inputValue(), FLOW);

  await naming.press("Escape");
  await page.says(null);
});

test("words of a panel still being written are held before their field is left", async (t) => {
  const page = await diagramWindow(t, { source: FLOW });
  await page.frame.locator(".react-flow__node").first().click();
  const said = page.frame.locator("aside input:not([type=checkbox])").first();

  await said.fill("Pay");
  await eventually(() => page.holds() !== null, "half written words are not held");
  assert.equal(await page.text.inputValue(), FLOW);
});

test("an idea still being named in the map is held before its field is left", async (t) => {
  const page = await diagramWindow(t, { source: MAP });
  await page.frame.locator("[data-idea]").first().dblclick();
  const naming = page.frame.locator("[data-idea] ~ input, input:not(aside input)").first();

  await naming.fill("Trip");
  await eventually(() => page.holds() !== null, "a half named idea is not held");
  assert.equal(await page.text.inputValue(), MAP);

  await naming.press("Escape");
  await page.says(null);
});

test("a field of a panel left with the same words lets go, and shows what the diagram has", async (t) => {
  const page = await diagramWindow(t, { source: TABLE });
  await page.frame.locator(".react-flow__node").getByText("id", { exact: true }).click();
  const type = page.frame.locator("#schema-type");

  await type.fill("int ");
  await eventually(() => page.holds() !== null, "half written words are not held");
  await type.press("Enter");
  await page.says(null);
  assert.equal(await type.inputValue(), "int");
  assert.equal(await page.text.inputValue(), TABLE);
});
