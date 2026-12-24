import assert from "node:assert/strict";
import { test } from "node:test";
import { wordsIn } from "../../src/words/index.ts";

test("every language says the same things, and one it has no words for reads English", () => {
  const names = Object.keys(wordsIn("en")).sort();
  for (const language of ["es", "fr"]) {
    assert.deepEqual(Object.keys(wordsIn(language)).sort(), names);
    for (const said of Object.values(wordsIn(language))) assert.ok(said);
    assert.notEqual(wordsIn(language).export, wordsIn("en").export);
  }
  assert.equal(wordsIn("es-CL"), wordsIn("es"));
  assert.equal(wordsIn("fr-CA"), wordsIn("fr"));
  assert.equal(wordsIn("pt-BR").export, "Export");
});
