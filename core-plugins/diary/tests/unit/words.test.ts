import assert from "node:assert/strict";
import { test } from "node:test";
import { inShort } from "../../src/core/in-short.ts";
import { wordsIn } from "../../src/words/index.ts";

test("a person reads English in a language it has no words for", () => {
  assert.equal(wordsIn("pt-BR"), wordsIn("en"));
  assert.equal(wordsIn("pt-BR").writing, "What happened today?");
  assert.equal(wordsIn("es-CL"), wordsIn("es"));
  assert.equal(wordsIn("fr-CA"), wordsIn("fr"));
});

test("why an entry was not kept is short enough for the quick capture in every language", () => {
  for (const language of ["en", "es", "fr"]) {
    const { lost, reasons } = wordsIn(language);
    for (const one of [lost, ...Object.values(reasons)]) assert.equal(inShort(one), one);
  }
});

test("a reason too long for the quick capture keeps its first whole sentences", () => {
  const first = `${"a".repeat(120)}.`;
  assert.equal(inShort(`${first} ${"b".repeat(60)}. Tail`), `${first} ${"b".repeat(60)}. Tail`);
  assert.equal(inShort(`${first} ${"b".repeat(90)}.`), first);
  assert.equal(inShort(`${"c".repeat(199)}. More`), `${"c".repeat(199)}.`);
  assert.equal(inShort("d".repeat(201)), null);
});
