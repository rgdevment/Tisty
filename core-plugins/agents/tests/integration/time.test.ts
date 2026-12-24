import assert from "node:assert/strict";
import { describe, it } from "node:test";
import type { Frame } from "playwright-core";
import type { AgentDoc } from "tisty-api";
import { lookIn, tisty } from "../../sdk/simulated.mjs";
import {
  answersOf,
  becomes,
  called,
  card,
  DOC,
  doc,
  eventually,
  factOf,
  place,
  quiet,
  roomy,
  sent,
  worldOf,
} from "../agents.ts";

const TALLEST = 2400;
const MANY = 100;

const later = () => {
  const waiting: ((said: AgentDoc) => void)[] = [];
  const answer = () => new Promise<AgentDoc>((done) => waiting.push(done));
  return { waiting, answer };
};
const opened = async (t: Parameters<typeof tisty>[0], get: () => Promise<AgentDoc>) => {
  const mine = await tisty(t, { answers: { ...answersOf(worldOf()), "agents.get": get } });
  const frame = await mine.open("card.html");
  await roomy(frame);
  return { mine, frame };
};
const heightOf = (frame: Frame) =>
  frame.evaluate(() =>
    Math.ceil(document.getElementById("root")?.getBoundingClientRect().height ?? Number.NaN),
  );
const taller = (frame: Frame) => frame.evaluate(() => document.body.classList.contains("taller"));
const copiesOf = (many: number) =>
  Array.from({ length: many }, (_, at) => ({ copy: at + 1, bytes: 10, pinned: false }));

describe("the card as time goes by", () => {
  it("never puts a stale answer of an earlier turn over a newer one", async (t) => {
    const { waiting, answer } = later();
    const { mine, frame } = await opened(t, answer);
    await eventually(() => waiting.length === 1, "it is asked");
    await mine.ask(frame, "card.changed", {
      doc: DOC,
      locked: false,
      editing: false,
      rowsAbove: false,
    });
    await eventually(() => waiting.length === 2, "it is asked again");
    waiting[1]?.(doc({ missed: ["Newer"] }));
    await becomes(() => factOf(frame, "Not given to"), "Newer");
    waiting[0]?.(doc({ missed: ["Stale"] }));
    await eventually(() => called(mine, "docs.get").length === 2, "the stale one is read through");
    await quiet(mine);
    assert.equal(await factOf(frame, "Not given to"), "Newer");
  });

  it("tells its height once read, again when it changes, and never more than 2400", async (t) => {
    const { waiting, answer } = later();
    const { mine, frame } = await opened(t, answer);
    const heights = () => sent(mine, "card.resize");
    await eventually(() => waiting.length === 1, "it is asked");
    await mine.ask(frame, "look.changed", lookIn("en"));
    await quiet(mine);
    assert.deepEqual(heights(), []);
    const places = [
      place({ copies: copiesOf(3) }),
      place({ path: "{home}/b.md", copies: copiesOf(MANY) }),
    ];
    waiting[0]?.(doc({ places }));
    await eventually(() => heights().length === 1, "it says its height");
    const first = await heightOf(frame);
    assert.deepEqual(heights(), [{ height: first }]);

    await mine.ask(frame, "look.changed", lookIn("en"));
    const see = frame.getByRole("button", { name: "See", exact: true });
    await see.first().click();
    await eventually(() => heights().length === 2, "it says it again");
    const second = await heightOf(frame);
    assert.ok(second > first);
    assert.deepEqual(heights(), [{ height: first }, { height: second }]);
    assert.equal(await taller(frame), false);

    await see.last().click();
    await eventually(() => heights().length === 3, "it says no more than the most");
    await quiet(mine);
    assert.ok((await heightOf(frame)) > TALLEST);
    assert.deepEqual(heights().at(-1), { height: TALLEST });
    assert.equal(await taller(frame), true);
  });

  it("says a height of 0 for a document that carries nothing of an agent", async (t) => {
    const { mine, frame } = await card(t, { shown: null });
    assert.equal(await frame.locator("#root").textContent(), "");
    assert.deepEqual(sent(mine, "card.resize"), [{ height: 0 }]);
  });
});
