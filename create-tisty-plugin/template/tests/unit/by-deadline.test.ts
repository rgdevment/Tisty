import assert from "node:assert/strict";
import { test } from "node:test";
import { byDeadline } from "../../src/core/by-deadline.ts";
import { task } from "../tasks.ts";

const titles = (tasks: readonly { title: string }[]) => tasks.map(({ title }) => title);

test("the soonest goes first, by the hour too, and the ones with no deadline last", () => {
  const tasks = [
    task("some day"),
    task("in the evening", { deadline: "2026-12-21T19:00" }),
    task("in January", { deadline: "2027-01-02" }),
    task("in the morning", { deadline: "2026-12-21T09:30" }),
  ];
  assert.deepEqual(titles(byDeadline(tasks)), [
    "in the morning",
    "in the evening",
    "in January",
    "some day",
  ]);
});

test("two alike keep the order Tisty gave them, and the list it is given stays as it was", () => {
  const tasks = [task("b"), task("a"), task("c", { deadline: "2026-12-21" })];
  assert.deepEqual(titles(byDeadline(tasks)), ["c", "b", "a"]);
  assert.deepEqual(titles(tasks), ["b", "a", "c"]);
});
