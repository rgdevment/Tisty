import assert from "node:assert/strict";
import { test } from "node:test";
import { ending, family, pictured } from "../../src/core/files.ts";
import { remembered } from "../../src/core/remembered.ts";
import { wordsIn } from "../../src/words/index.ts";

test("the view speaks the language of Tisty, and English when it has no words in it", () => {
  assert.equal(wordsIn("es-CL").brainstyOpen, "Abrir");
  assert.equal(wordsIn("fr").brainstyOpen, "Ouvrir");
  assert.equal(wordsIn("de").brainstyOpen, "Open");
});

test("a file is known by its ending, whatever the case and what follows it", () => {
  assert.equal(ending("attachments/Map.PNG?v=2"), "png");
  assert.equal(family("xlsx"), "sheet");
  assert.equal(family("odd"), "plain");
  assert.ok(pictured("a.heic") && !pictured("a.pdf"));
});

test("what is told the same again is not done again", () => {
  let times = 0;
  const twice = remembered((one: number) => {
    times += 1;
    return one * 2;
  });
  assert.deepEqual([twice(2), twice(2), twice(3), twice(2)], [4, 4, 6, 4]);
  assert.equal(times, 3);
});
