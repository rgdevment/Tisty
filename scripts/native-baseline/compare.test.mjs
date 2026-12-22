import assert from "node:assert/strict";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";
import { compared, ENOUGH, judged, METRICS } from "./compare.mjs";

const metric = (name) => METRICS.find((one) => one.name === name);
const ROUNDS = 12;
const shaken = (round, by) => ((round * 7) % 5) * by - 2 * by;

const inRoom = (builds, work) => {
  const room = mkdtempSync(join(tmpdir(), "compare-"));
  try {
    for (const [build, files] of Object.entries(builds)) {
      mkdirSync(join(room, build));
      for (const [name, rows] of Object.entries(files)) {
        const text = Array.isArray(rows) ? rows.map((row) => `${JSON.stringify(row)}\n`).join("") : JSON.stringify(rows);
        writeFileSync(join(room, build, name), text);
      }
    }
    return work(room);
  } finally {
    rmSync(room, { recursive: true, force: true });
  }
};

const starts = (ms, { rounds = ROUNDS, by = 4 } = {}) => ({
  "warm.jsonl": Array.from({ length: rounds + 1 }, (_, round) => ({ round, start: { done: round === 0 ? 9e5 : ms + shaken(round, by) } })),
});
const views = (id, ms, still = true, nodes = undefined) => ({
  "views.jsonl": Array.from({ length: ROUNDS + 1 }, (_, round) => ({ round, view: id, rest: { private: 200 }, open: { done: ms + shaken(round, 3), still } })),
  ...(nodes ? { "counts.json": { [id]: { nodes } } } : {}),
});
const keyed = (took) => ({
  "saves.jsonl": Array.from({ length: ROUNDS + 1 }, (_, round) => ({ round, size: "small", took: Array.from({ length: 12 }, (_, n) => took(round, n)), typed: [] })),
});
const word = (was, now, name) => inRoom({ was, now }, (room) => judged(join(room, "was"), join(room, "now"), metric(name)));

test("a start that takes the same, more or less is told in one word", () => {
  assert.equal(word(starts(800), starts(805), "warm start").word, "same");
  assert.equal(word(starts(800), starts(1000), "warm start").word, "worse");
  assert.equal(word(starts(800), starts(600), "warm start").word, "better");
});

test("the noise is the greater of what the machine tells apart and its share", () => {
  assert.equal(word(starts(100), starts(100), "warm start").noise, 31);
  assert.equal(word(starts(2000), starts(2000), "warm start").noise, 100);
});

test("what was not measured is never told as the same", () => {
  assert.match(word(starts(800), {}, "warm start").why, /no runs/);
  assert.match(word(starts(800), starts(800, { rounds: ENOUGH - 1 }), "warm start").why, /rounds in common/);
  const lost = starts(800);
  lost["warm.jsonl"][3].start.done = -1;
  assert.match(word(starts(800), lost, "warm start").why, /1 of its runs never came/);
  const undone = word(starts(800, { by: 200 }), { "warm.jsonl": starts(860)["warm.jsonl"].reverse().map((row, at) => ({ ...row, round: at })) }, "warm start");
  assert.equal(undone.word, "not measured");
  for (const one of [word(starts(800), {}, "warm start"), word(starts(800), lost, "warm start")]) assert.equal(one.word, "not measured");
});

test("the memory of a document that was not read to its end is not told", () => {
  const read = (screens, { many = 40, first = 90 } = {}) => ({
    "diagrams.jsonl": Array.from({ length: ROUNDS + 1 }, (_, round) => ({ round, many, screens, open: { first }, read: { private: 300 + shaken(round, 1) } })),
  });
  const one = { many: 1 };
  assert.equal(word(read(3, one), read(3, one), "memory with 1 diagram").word, "same");
  assert.match(word(read(3, one), read(3, { many: 1, first: -1 }), "memory with 1 diagram").why, /never came/);
  assert.match(word(read(3, one), read(0, one), "memory with 1 diagram").why, /never came/);
  assert.equal(word(read(38), read(20), "memory with 40 diagrams").word, "same");
  for (const screens of [-1, 0, 1]) assert.match(word(read(38), read(screens), "memory with 40 diagrams").why, /never came/);
});

test("one view that stops and one that keeps moving are not held to each other", () => {
  assert.match(word(views("cerebro", 900, true), views("cerebro", 900, false), "opening the brain view").why, /two rules/);
});

test("a brain view that draws half the nodes in half the time is the same", () => {
  assert.equal(word(views("cerebro", 1800, false, 1000), views("cerebro", 900, false, 500), "opening the brain view").word, "same");
  assert.equal(word(views("cerebro", 1800, false, 1000), views("cerebro", 1800, false, 500), "opening the brain view").word, "worse");
  assert.match(word(views("cerebro", 1800, false, 1000), views("cerebro", 1800, false), "opening the brain view").why, /how many nodes/);
});

test("a save is held to its p95, which a slow one in ten moves and the median hides", () => {
  const even = keyed((round, n) => 740 + ((round + n) % 3));
  const slow = keyed((round, n) => (n === 5 ? 900 : 740 + ((round + n) % 3)));
  assert.equal(word(even, even, "p95 to save, short document").word, "same");
  assert.equal(word(even, slow, "p95 to save, short document").word, "worse");
});

test("every build is held to the one named, and the same runs always get the same word", () => {
  inRoom({ release: starts(800), main: starts(803), officials: starts(1000) }, (room) => {
    const told = compared(room, "release").find((one) => one.metric.name === "warm start").builds;
    assert.deepEqual(told.map(({ build, word: said }) => [build, said]), [["main", "same"], ["officials", "worse"]]);
    assert.deepEqual(compared(room, "release"), compared(room, "release"));
    assert.throws(() => compared(room, "1.60.0"), /no results of 1.60.0/);
  });
});
