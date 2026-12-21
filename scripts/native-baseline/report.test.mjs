import assert from "node:assert/strict";
import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";
import { gathered, middle, p95, table } from "./report.mjs";

const drawn = (done) => ({ first: done / 2, done, step: 10, frames: 9, still: true });
const weight = (workingSet) => ({ workingSet, private: workingSet, main: 1, processes: 6 });
const view = (round, id, done) => ({ round, view: id, pulse: 80, restCpu: 1, rest: weight(300), open: drawn(done), viewCpu: 2, opened: weight(350) });

const inRoom = (files, work, counts) => {
  const room = mkdtempSync(join(tmpdir(), "native-baseline-"));
  try {
    for (const [name, rows] of Object.entries(files)) writeFileSync(join(room, name), rows.map((row) => `${JSON.stringify(row)}\n`).join(""));
    if (counts) writeFileSync(join(room, "counts.json"), JSON.stringify(counts));
    return work(room);
  } finally {
    rmSync(room, { recursive: true, force: true });
  }
};

test("the median and the p95 are those of the gauge", () => {
  assert.equal(middle([3, 1, 2]), 2);
  assert.equal(middle([4, 1, 2, 3]), 2.5);
  const hundred = Array.from({ length: 100 }, (_, n) => n + 1);
  assert.equal(p95(hundred), 95);
  assert.equal(p95([5, 1]), 5);
  assert.ok(Number.isNaN(p95([])));
});

test("the warm-up round is left out", () => {
  const rows = inRoom({ "views.jsonl": [view(0, "diario", 9000), view(1, "diario", 100), view(2, "diario", 200)] }, gathered);
  const open = rows.find((row) => row.group === "diario" && row.name === "open: drawn");
  assert.equal(open.runs, 2);
  assert.equal(open.median, 150);
});

test("what never came and what was refused are told, not averaged", () => {
  const saves = [{ round: 1, size: "small", pulse: 80, took: [700, -1, 720] }];
  const calls = [{ id: "read the diary", took: 5, refused: false }, { id: "read the diary", took: 1, refused: true }];
  const rows = inRoom({ "saves.jsonl": saves, "mcp.jsonl": [{ round: 1, pulse: 80, opened: 50, tools: 3, calls }] }, gathered);
  const small = rows.find((row) => row.name === "small document");
  assert.deepEqual([small.runs, small.lost, small.median], [2, 1, 710]);
  const read = rows.find((row) => row.name === "read the diary");
  assert.deepEqual([read.runs, read.lost, read.median], [1, 1, 5]);
});

test("beside an earlier run the change is told on the median", () => {
  const now = inRoom({ "views.jsonl": [view(1, "ideas", 110)] }, gathered);
  const before = inRoom({ "views.jsonl": [view(1, "ideas", 100)] }, gathered);
  const row = table(now, before).split("\n").find((line) => line.includes("| ideas | open: drawn"));
  assert.match(row, /\| 100 \| 10\.0 % \|$/);
});

test("a view that kept moving is not compared in silence with one that stopped", () => {
  const moving = view(1, "cerebro", 1800);
  moving.open.still = false;
  const now = inRoom({ "views.jsonl": [view(1, "cerebro", 900)] }, gathered);
  const before = inRoom({ "views.jsonl": [moving] }, gathered);
  assert.match(table(before), /open: drawn \(ms\), still moving/);
  assert.match(table(now, before), /-50\.0 % \(one kept moving and the other stopped: not the same rule\)/);
  assert.doesNotMatch(table(before, before), /not the same rule/);
});

test("cold and warm starts are told apart, with the disk beside the cold ones", () => {
  const start = (round, done) => ({ round, pulse: 80, disk: 90, window: done / 2, start: drawn(done) });
  const rows = inRoom({ "cold.jsonl": [start(0, 9000), start(1, 1500)], "warm.jsonl": [start(1, 700)] }, gathered);
  const median = (name) => rows.find((row) => row.name === name)?.median;
  assert.deepEqual([median("cold: drawn"), median("warm: drawn"), median("disk before a cold start")], [1500, 700, 90]);
});

test("a view whose nodes are known is also told node by node", () => {
  const one = view(1, "cerebro", 2000);
  one.opened.private = 400;
  const rows = inRoom({ "views.jsonl": [one] }, gathered, { cerebro: { nodes: 1000, links: 2500 } });
  const median = (name) => rows.find((row) => row.name === name)?.median;
  assert.equal(median("nodes drawn"), 1000);
  assert.equal(median("open: drawn, per node"), 2);
  assert.equal(median("private over rest, per node"), 102.4);
  assert.equal(median("cpu while open, per node"), 0.002);
});
