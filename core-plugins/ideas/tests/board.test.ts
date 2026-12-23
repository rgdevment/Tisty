import { describe, expect, it } from "vitest";
import said from "../../../fixtures/ideas/sheet.json";
import sheet from "../../../fixtures/ideas/sheet.md?raw";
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
} from "../src/board";
import { markOf } from "../src/marks";
import { HUES, hueOf, shapeOf, stampOf, whenOf } from "../src/note";

const ONE = { heading: "2026-12-20 09:30 · teal", text: "Bread" };
const TWO = { heading: "2026-12-21 09:30 · coral", text: "Milk\nand eggs" };
const BODY =
  "---\nview: notes\n---\n\n# Ideas\n\nLoose ones.\n\n> [!IDEA] 2026-12-20 09:30 · teal\n> Bread\n\n> [!IDEA] 2026-12-21 09:30 · coral\n> Milk\n> and eggs\n";

describe("the sheet as notes", () => {
  it("reads each idea and what is said before them", () => {
    expect(notesOf(BODY)).toEqual([ONE, TWO]);
    expect(introOf(BODY)).toBe("Loose ones.");
    expect(introOf("Only words")).toBe("Only words");
  });

  it("leaves an idea written inside a fence as code", () => {
    const fenced = `${BODY}\n\`\`\`\n> [!IDEA] no\n\`\`\`\n`;
    expect(notesOf(fenced)).toHaveLength(2);
    expect(notesOf("> ```\n> [!IDEA] no\n\n> [!IDEA] yes\n> a\n")).toEqual([
      { heading: "yes", text: "a" },
    ]);
  });

  it("adds, rewrites and drops one without touching the rest", () => {
    const three = { heading: "2026-12-22 · pink", text: "Tea" };
    expect(notesOf(added(three)(BODY))).toEqual([ONE, TWO, three]);
    expect(notesOf(rewritten(ONE, "Rye bread")(BODY))).toEqual([
      { ...ONE, text: "Rye bread" },
      TWO,
    ]);
    const left = dropped(ONE)(BODY);
    expect(notesOf(left)).toEqual([TWO]);
    expect(left.startsWith("---\nview: notes\n---\n\n# Ideas\n\nLoose ones.\n\n> [!IDEA]")).toBe(
      true,
    );
  });

  it("removes nothing for an idea that is no longer there", () => {
    expect(dropped({ heading: "gone", text: "gone" })(BODY)).toBe(BODY);
  });

  it("keeps what was written on an idea someone else changed or removed, beside theirs", () => {
    const theirs = rewritten(ONE, "Rye bread")(BODY);
    const mine = [rewritten(ONE, "Bread an"), rewritten({ ...ONE, text: "Bread an" }, "Bread and")];
    const both = mine.reduce((body, change) => change(body), theirs);
    expect(notesOf(both).map(({ text }) => text)).toEqual(["Rye bread", TWO.text, "Bread and"]);
    expect(notesOf(rewritten(ONE, "Tea")(dropped(ONE)(BODY)))).toEqual([
      TWO,
      { ...ONE, text: "Tea" },
    ]);
  });

  it("tells apart two that say the same, and takes neither's place once one is gone", () => {
    const twins = added(ONE)(BODY);
    expect(amongOf(notesOf(twins))).toEqual([
      { at: 0, of: 2 },
      { at: 0, of: 1 },
      { at: 1, of: 2 },
    ]);
    const second = { at: 1, of: 2 };
    const texts = (body: string) => notesOf(body).map(({ text }) => text);
    expect(texts(rewritten(ONE, "Tea", second)(twins))).toEqual(["Bread", TWO.text, "Tea"]);
    expect(texts(dropped(ONE, second)(twins))).toEqual(["Bread", TWO.text]);

    expect(texts(rewritten(ONE, "Tea", second)(BODY))).toEqual(["Bread", TWO.text, "Tea"]);
    expect(dropped(ONE, second)(BODY)).toBe(BODY);
  });

  it("writes nothing twice when it is already there, nor an idea with no words", () => {
    const there = rewritten(ONE, "Rye bread")(BODY);
    expect(rewritten(ONE, "Rye bread")(there)).toBe(there);
    expect(rewritten(ONE, "")(there)).toBe(there);
  });

  it("keeps the line endings the sheet came with", () => {
    const windows = BODY.replaceAll("\n", "\r\n");
    expect(rewritten(ONE, "Rye")(windows).replaceAll("\r\n", "")).not.toContain("\n");
  });

  it("puts them in order, and one that came meanwhile last", () => {
    const three = { heading: "2026-12-22 · pink", text: "Tea" };
    expect(notesOf(ordered([TWO, ONE])(added(three)(BODY)))).toEqual([TWO, ONE, three]);
    expect(shifted([1, 2, 3], 0, 2)).toEqual([2, 3, 1]);
  });

  it("dates a new one and never gives it the colour of the last", () => {
    const at = new Date(2026, 11, 22, 9, 5);
    expect(stampOf(at)).toBe("2026-12-22 09:05");
    const last = hueOf(TWO.heading);
    for (const roll of [0, 0.09, 0.5, 0.999]) {
      const heading = bornHeading(BODY, at, roll);
      expect(heading.startsWith("2026-12-22 09:05 · ")).toBe(true);
      expect(hueOf(heading)).not.toBe(last);
      expect(hueOf(heading)).toBeLessThan(HUES.length);
    }
  });

  it("says when it was written, or what its heading says", () => {
    expect(whenOf(ONE.heading, "en")).toBe("Dec 20 · 09:30");
    expect(whenOf("2026-12-22 · pink", "en")).toBe("Dec 22");
    expect(whenOf("Groceries · teal · left", "en")).toBe("Groceries");
    expect(whenOf(ONE.heading, "es")).toBe("20 dic · 09:30");
    expect(whenOf(ONE.heading, "en")).toBe("Dec 20 · 09:30");
    expect(shapeOf(ONE.heading)).toEqual(shapeOf(ONE.heading));
    expect(shapeOf(ONE.heading, 1)).not.toEqual(shapeOf(ONE.heading));
  });
});

describe("the sheet Tisty reads too", () => {
  for (const [ending, body] of [
    ["a line feed", sheet],
    ["a carriage return and a line feed", sheet.replaceAll("\n", "\r\n")],
  ]) {
    it(`reads the same ideas and keeps the same marks, lines ending in ${ending}`, () => {
      const notes = notesOf(body);
      expect(notes).toEqual(said.ideas);
      const marks = said.marks.map(({ heading, text }) => ({
        heading,
        text,
        mark: { at: "1970-01-01T00:00:00Z", body: "" },
      }));
      expect(marks.map((one) => notes.some((note) => markOf([one], note)))).toEqual(
        said.marks.map((one) => one.stands),
      );
    });
  }
});
