import assert from "node:assert/strict";
import { test } from "node:test";
import { wordsOf } from "../../src/words.ts";

test("it speaks Spanish in any Spanish, and English in what it does not know", () => {
  assert.equal(wordsOf("es-CL").open(2), "Tareas abiertas: 2");
  assert.equal(wordsOf("de").open(2), "Open tasks: 2");
});
