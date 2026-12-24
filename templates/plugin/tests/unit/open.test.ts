import assert from "node:assert/strict";
import { test } from "node:test";
import { openOf } from "../../src/open.ts";

const task = (title: string, closed = false) => ({ id: title, title, closed, list: null });

test("only the open tasks are left, by title", () => {
  const open = openOf([task("Water the plants"), task("Call home"), task("Pay the rent", true)]);
  assert.deepEqual(
    open.map(({ title }) => title),
    ["Call home", "Water the plants"],
  );
});

test("the list it is given stays as it was", () => {
  const tasks = [task("b"), task("a")];
  openOf(tasks);
  assert.deepEqual(
    tasks.map(({ title }) => title),
    ["b", "a"],
  );
});
