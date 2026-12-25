import { describe, expect, it } from "vitest";
import { plainToSee } from "../ui/unseen";

describe("what a name hides", () => {
  it.each([
    ["dm.\u202Eexe", "dm.⟨U+202E⟩exe"],
    ["a\u200Bb", "a⟨U+200B⟩b"],
    ["a\u200Db", "a⟨U+200D⟩b"],
    ["a\uFE0F", "a⟨U+FE0F⟩"],
    ["a\u{E0041}", "a⟨U+E0041⟩"],
    ["a\tb\u2028", "a⟨U+0009⟩b⟨U+2028⟩"],
    ["⟨U+200B⟩", "⟨U+27E8⟩U+200B⟩"],
  ])("is spelled out in %j", (said, shown) => {
    expect(plainToSee(said)).toBe(shown);
  });

  it.each(["notas/año nuevo.md", "日本語.md", "קובץ.md", "❤️.md", "👩‍💻 casa", "👩🏽‍💻", "1️⃣ first"])(
    "leaves %s as it is",
    (said) => {
      expect(plainToSee(said)).toBe(said);
    },
  );
});
