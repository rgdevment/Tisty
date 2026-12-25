import assert from "node:assert/strict";
import { test } from "node:test";
import { byOwner } from "../../src/core/by-owner.ts";
import { task } from "../tasks.ts";

test("each task goes with whose it is, in the order it came", () => {
  const [rent, tests, home] = [task("rent"), task("tests", { owner: "agent" }), task("home")];
  assert.deepEqual(byOwner([rent, tests, home]), { person: [rent, home], agents: [tests] });
});
