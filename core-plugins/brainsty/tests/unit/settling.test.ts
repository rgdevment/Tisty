import assert from "node:assert/strict";
import { test } from "node:test";
import type { Step } from "../../src/core/settling.ts";
import { edgesOf, seeded, settle, weightsOf } from "../../src/core/settling.ts";
import { brainShaped } from "../../src/core/shape.ts";
import { TRIP } from "../brain.ts";

const laid = (): Step => {
  const { nodes, edges } = TRIP;
  let last: Step | undefined;
  settle({ ...seeded(nodes), edges: edgesOf(edges), weights: weightsOf(edges) }, (step) => {
    last = step;
  });
  assert.ok(last);
  return last;
};

test("the network comes to rest, each node in a place of its own", () => {
  const { x, y, done, iterations } = laid();
  assert.ok(done);
  assert.ok(iterations > 0);
  assert.equal(x.length, TRIP.nodes.length);
  assert.ok([...x, ...y].every(Number.isFinite));
  assert.equal(new Set([...x].map((one, at) => `${one} ${y[at]}`)).size, TRIP.nodes.length);
});

test("the same network rests in the same places every time", () => {
  assert.deepEqual([...laid().x], [...laid().x]);
});

test("its shape keeps every node, and none of them lost", () => {
  const { x, y } = brainShaped(laid());
  assert.equal(x.length, TRIP.nodes.length);
  assert.ok([...x, ...y].every(Number.isFinite));
});
