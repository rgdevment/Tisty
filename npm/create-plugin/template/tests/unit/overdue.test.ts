import assert from "node:assert/strict";
import { test } from "node:test";
import { dayOf, isOverdue } from "../../src/core/overdue.ts";
import { task } from "../tasks.ts";

test("a day is written as Tisty writes it, by the clock of the person", () => {
  assert.equal(dayOf(new Date(2026, 0, 5, 0, 1)), "2026-01-05");
  assert.equal(dayOf(new Date(2026, 11, 31, 23, 59)), "2026-12-31");
});

test("a task is overdue from the day after its deadline", () => {
  const late = (deadline: string | null) => isOverdue(task("x", { deadline }), "2026-12-21");
  assert.equal(late("2026-12-20T23:00"), true);
  assert.equal(late("2026-12-21T00:30"), false);
  assert.equal(late("2026-12-22"), false);
  assert.equal(late(null), false);
});
