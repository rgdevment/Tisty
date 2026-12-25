import assert from "node:assert/strict";
import { test } from "node:test";
import { asDraft, type Draft, joinedTo, woven } from "../../src/core/draft.ts";

const day = (text: string): Draft => ({ text, note: false });

test("a draft is read from what was kept, and nothing else is taken for one", () => {
  assert.deepEqual(asDraft({ text: "Rain", note: true }), { text: "Rain", note: true });
  assert.deepEqual(asDraft({ text: "Rain" }), day("Rain"));
  for (const other of [null, undefined, 7, "Rain", [], {}, { text: 7 }, { text: " \n" }]) {
    assert.equal(asDraft(other), null);
  }
});

test("a page with nothing of its own shows what another left, or that it was sent", () => {
  assert.deepEqual(woven(null, day("Rain"), null), day("Rain"));
  assert.deepEqual(woven(day("Rain"), day("Rain all day"), day("Rain")), day("Rain all day"));
  assert.equal(woven(day("Rain"), null, day("Rain")), null);
});

test("what is on the screen stays when nobody else wrote, or the other was sent", () => {
  assert.deepEqual(woven(day("Ra"), day("Ra"), day("Rain")), day("Rain"));
  assert.deepEqual(woven(day("Ra"), null, day("Rain")), day("Rain"));
  assert.equal(woven(day("Ra"), day("Ra"), null), null);
});

test("what another page went on writing outlives this one being emptied or sent", () => {
  assert.deepEqual(woven(day("Ra"), day("Rain"), null), day("Rain"));
});

test("the same words on both sides are kept once", () => {
  assert.deepEqual(woven(null, day("Rain"), day("Rain")), day("Rain"));
});

test("two that were written at once are both kept", () => {
  assert.deepEqual(woven(day("Ra"), day("Rain"), day("Ra, sun")), day("Rain, sun"));
  assert.deepEqual(woven(null, day("Rain"), day("Sun")), day("Rain\nSun"));
  assert.deepEqual(woven(day("Ra"), day("Rain"), day("Sun")), day("Rain\nSun"));
});

test("what was kept apart goes under the draft, and only once", () => {
  assert.equal(joinedTo(null, null), null);
  assert.deepEqual(joinedTo(null, { text: "Rain", note: true }), { text: "Rain", note: true });
  assert.deepEqual(joinedTo(day("Sun"), null), day("Sun"));
  assert.deepEqual(joinedTo(day("Sun"), day("Rain")), day("Sun\nRain"));
  assert.deepEqual(joinedTo(day("Sun\nRain"), day("Rain")), day("Sun\nRain"));
  assert.deepEqual(joinedTo(day("Raincoat"), day("Rain")), day("Raincoat\nRain"));
});
