import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { describe, it } from "node:test";
import {
  added,
  amongOf,
  bornHeading,
  dropped,
  introOf,
  notesOf,
  ordered,
  rewritten,
  shifted,
} from "../../src/core/board.ts";
import { markOf } from "../../src/core/marks.ts";
import { HUES, hueOf, shapeOf, stampOf, whenOf } from "../../src/core/note.ts";
import { mark } from "../ideas.ts";

const read = (name: string) => readFileSync(new URL(`../${name}`, import.meta.url), "utf8");
const sheet = read("sheet.md").replaceAll("\r\n", "\n");
const said: {
  ideas: { heading: string; text: string }[];
  marks: { heading: string; text: string; stands: boolean }[];
} = JSON.parse(read("sheet.json"));

const ONE = { heading: "2026-12-20 09:30 · teal", text: "Bread" };
const TWO = { heading: "2026-12-21 09:30 · coral", text: "Milk\nand eggs" };
const BODY =
  "---\nview: notes\n---\n\n# Ideas\n\nLoose ones.\n\n> [!IDEA] 2026-12-20 09:30 · teal\n> Bread\n\n> [!IDEA] 2026-12-21 09:30 · coral\n> Milk\n> and eggs\n";

describe("the sheet as notes", () => {
  it("reads each idea and what is said before them", () => {
    assert.deepEqual(notesOf(BODY), [ONE, TWO]);
    assert.equal(introOf(BODY), "Loose ones.");
    assert.equal(introOf("Only words"), "Only words");
  });

  it("leaves an idea written inside a fence as code", () => {
    const fenced = `${BODY}\n\`\`\`\n> [!IDEA] no\n\`\`\`\n`;
    assert.equal(notesOf(fenced).length, 2);
    assert.deepEqual(notesOf("> ```\n> [!IDEA] no\n\n> [!IDEA] yes\n> a\n"), [
      { heading: "yes", text: "a" },
    ]);
  });

  it("adds, rewrites and drops one without touching the rest", () => {
    const three = { heading: "2026-12-22 · pink", text: "Tea" };
    assert.deepEqual(notesOf(added(three)(BODY)), [ONE, TWO, three]);
    assert.deepEqual(notesOf(rewritten(ONE, "Rye bread")(BODY)), [
      { ...ONE, text: "Rye bread" },
      TWO,
    ]);
    const left = dropped(ONE)(BODY);
    assert.deepEqual(notesOf(left), [TWO]);
    assert.equal(
      left.startsWith("---\nview: notes\n---\n\n# Ideas\n\nLoose ones.\n\n> [!IDEA]"),
      true,
    );
  });

  it("removes nothing for an idea that is no longer there", () => {
    assert.equal(dropped({ heading: "gone", text: "gone" })(BODY), BODY);
  });

  it("keeps what was written on an idea someone else changed or removed, beside theirs", () => {
    const theirs = rewritten(ONE, "Rye bread")(BODY);
    const mine = [rewritten(ONE, "Bread an"), rewritten({ ...ONE, text: "Bread an" }, "Bread and")];
    const both = mine.reduce((body, change) => change(body), theirs);
    assert.deepEqual(
      notesOf(both).map(({ text }) => text),
      ["Rye bread", TWO.text, "Bread and"],
    );
    assert.deepEqual(notesOf(rewritten(ONE, "Tea")(dropped(ONE)(BODY))), [
      TWO,
      { ...ONE, text: "Tea" },
    ]);
  });

  it("tells apart two that say the same, and takes neither's place once one is gone", () => {
    const twins = added(ONE)(BODY);
    assert.deepEqual(amongOf(notesOf(twins)), [
      { at: 0, of: 2 },
      { at: 0, of: 1 },
      { at: 1, of: 2 },
    ]);
    const second = { at: 1, of: 2 };
    const texts = (body: string) => notesOf(body).map(({ text }) => text);
    assert.deepEqual(texts(rewritten(ONE, "Tea", second)(twins)), ["Bread", TWO.text, "Tea"]);
    assert.deepEqual(texts(dropped(ONE, second)(twins)), ["Bread", TWO.text]);

    assert.deepEqual(texts(rewritten(ONE, "Tea", second)(BODY)), ["Bread", TWO.text, "Tea"]);
    assert.equal(dropped(ONE, second)(BODY), BODY);
  });

  it("writes nothing twice when it is already there, nor an idea with no words", () => {
    const there = rewritten(ONE, "Rye bread")(BODY);
    assert.equal(rewritten(ONE, "Rye bread")(there), there);
    assert.equal(rewritten(ONE, "")(there), there);
  });

  it("keeps the line endings the sheet came with", () => {
    const windows = BODY.replaceAll("\n", "\r\n");
    assert.ok(!rewritten(ONE, "Rye")(windows).replaceAll("\r\n", "").includes("\n"));
  });

  it("puts them in order, and one that came meanwhile last", () => {
    const three = { heading: "2026-12-22 · pink", text: "Tea" };
    assert.deepEqual(notesOf(ordered([TWO, ONE])(added(three)(BODY))), [TWO, ONE, three]);
    assert.deepEqual(shifted([1, 2, 3], 0, 2), [2, 3, 1]);
  });

  it("dates a new one and never gives it the colour of the last", () => {
    const at = new Date(2026, 11, 22, 9, 5);
    assert.equal(stampOf(at), "2026-12-22 09:05");
    const last = hueOf(TWO.heading);
    for (const roll of [0, 0.09, 0.5, 0.999]) {
      const heading = bornHeading(BODY, at, roll);
      assert.equal(heading.startsWith("2026-12-22 09:05 · "), true);
      assert.notEqual(hueOf(heading), last);
      assert.ok(hueOf(heading) < HUES.length);
    }
  });

  it("says when it was written, or what its heading says", () => {
    assert.equal(whenOf(ONE.heading, "en"), "Dec 20 · 09:30");
    assert.equal(whenOf("2026-12-22 · pink", "en"), "Dec 22");
    assert.equal(whenOf("Groceries · teal · left", "en"), "Groceries");
    assert.equal(whenOf(ONE.heading, "es"), "20 dic · 09:30");
    assert.equal(whenOf(ONE.heading, "en"), "Dec 20 · 09:30");
    assert.deepEqual(shapeOf(ONE.heading), shapeOf(ONE.heading));
    assert.notDeepEqual(shapeOf(ONE.heading, 1), shapeOf(ONE.heading));
  });
});

describe("the sheet Tisty reads too", () => {
  for (const [ending, body] of [
    ["a line feed", sheet],
    ["a carriage return and a line feed", sheet.replaceAll("\n", "\r\n")],
  ]) {
    it(`reads the same ideas and keeps the same marks, lines ending in ${ending}`, () => {
      const notes = notesOf(body);
      assert.deepEqual(notes, said.ideas);
      const marks = said.marks.map(({ heading, text }) => mark(heading, text));
      assert.deepEqual(
        marks.map((one) => notes.some((note) => markOf([one], note))),
        said.marks.map((one) => one.stands),
      );
    });
  }
});
