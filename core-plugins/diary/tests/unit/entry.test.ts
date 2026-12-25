import assert from "node:assert/strict";
import { test } from "node:test";
import { leftAfter, onOneLine } from "../../src/core/entry.ts";

test("a note reads on one line, with one space where each line broke", () => {
  assert.equal(onOneLine("one\n two"), "one two");
  assert.equal(onOneLine("one  \n\n\n  two\nthree"), "one two three");
  assert.equal(onOneLine("one  two"), "one  two");
});

test("what was typed after what was sent stays, and words changed meanwhile stay whole", () => {
  assert.equal(leftAfter("One", "One"), "");
  assert.equal(leftAfter("One", "One\nTwo"), "Two");
  assert.equal(leftAfter("It rained", "Today: It rained"), "Today: It rained");
});
