import assert from "node:assert/strict";
import { test } from "node:test";
import { wordsIn } from "../../src/words/index.ts";

test("it speaks each language of Tisty, and English in one it does not know", () => {
  assert.equal(wordsIn("es-CL").count(2), "2 tareas abiertas");
  assert.equal(wordsIn("fr").count(2), "2 tâches ouvertes");
  assert.equal(wordsIn("en").count(2), "2 open tasks");
  assert.equal(wordsIn("de").count(2), "2 open tasks");
});

test("one task is told in the singular", () => {
  assert.deepEqual(
    ["en", "es", "fr"].map((language) => wordsIn(language).count(1)),
    ["1 open task", "1 tarea abierta", "1 tâche ouverte"],
  );
});

test("a day is the one Tisty wrote, wherever the person lives", () => {
  assert.match(wordsIn("en").day("2026-12-21"), /\b21\b/);
  assert.match(wordsIn("es").day("2026-12-21T00:30"), /\b21\b/);
});
