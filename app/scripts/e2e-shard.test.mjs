import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { load } from "js-yaml";
import { scenariosIn, sliceOf } from "./e2e-shard.mjs";

const here = new URL("../e2e/", import.meta.url);
const files = scenariosIn(here);
const shardsOf = (list, total) => Array.from({ length: total }, (_, at) => sliceOf(list, { index: at + 1, total }));

test("the scenario files are found where `npm run e2e` finds them", () => {
  assert.ok(files.length > 20, `only ${files.length} files`);
  assert.ok(files.every((one) => one.endsWith(".e2e.mjs")));
  assert.ok(files.some((one) => one.startsWith("battery/")), "the battery is among them");
  assert.deepEqual(files, [...files].sort());
});

test("the slices together are every scenario file, each once", () => {
  for (const total of [1, 2, 3, 4, 5, 8]) {
    const slices = shardsOf(files, total);
    assert.deepEqual([...slices.flat()].sort(), files, `${total} slices`);
    assert.equal(new Set(slices.flat()).size, files.length, `${total} slices share no file`);
  }
});

test("the slices differ by one file at most", () => {
  for (const total of [2, 3, 4, 5, 8]) {
    const sizes = shardsOf(files, total).map((one) => one.length);
    assert.ok(Math.max(...sizes) - Math.min(...sizes) <= 1, `${total} slices: ${sizes}`);
  }
});

test("the battery is spread over the slices instead of sitting in one", () => {
  const battery = files.filter((one) => one.startsWith("battery/") && one !== "battery/kit.mjs");
  const holding = shardsOf(battery, 4).filter((one) => one.length > 0);
  assert.equal(holding.length, 4);
  assert.ok(shardsOf(files, 4).every((slice) => slice.some((one) => one.startsWith("battery/"))));
});

test("CI drives every slice of the scenarios, once each, and none of them stops the others", () => {
  const workflow = load(readFileSync(new URL("../../.github/workflows/ci.yml", import.meta.url), "utf8"));
  const job = workflow.jobs["desktop-drive"];
  const legs = job.strategy.matrix.include.map((leg) => leg.shard);
  const total = Number(legs[0].split("/")[1]);
  assert.deepEqual(legs, Array.from({ length: total }, (_, at) => `${at + 1}/${total}`));
  assert.ok(files.length >= total, "a slice without a file would fail");
  assert.equal(job.strategy["fail-fast"], false);
  assert.ok(job.steps.some((step) => /e2e-shard\.mjs --shard \$\{\{ matrix\.shard \}\}/.test(step.run ?? "")));
});
