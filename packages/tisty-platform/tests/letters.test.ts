import { describe, expect, it } from "vitest";
import { keyOf, letterOf } from "../src/letters";

const typed = (key: string, code = "", altKey = false) => ({ key, code, altKey });

describe("letterOf", () => {
  it("lowercases a Latin letter", () => {
    expect(letterOf(typed("A", "KeyA"))).toBe("a");
    expect(letterOf(typed("z", "KeyZ"))).toBe("z");
  });

  it("reads a non-Latin letter from its physical code", () => {
    expect(letterOf(typed("ф", "KeyA"))).toBe("a");
    expect(letterOf(typed("Ы", "KeyS"))).toBe("s");
  });

  it("gives nothing for a Latin letter outside a-z", () => {
    expect(letterOf(typed("ñ", "Semicolon"))).toBe("");
  });

  it("gives nothing for a non-Latin letter when Alt is held", () => {
    expect(letterOf(typed("ф", "KeyA", true))).toBe("");
  });

  it("gives nothing for a named key", () => {
    expect(letterOf(typed("Escape", "Escape"))).toBe("");
  });
});

describe("keyOf", () => {
  it("takes the digit when the key writes a letter on that layout", () => {
    expect(keyOf(typed("à", "Digit0"))).toBe("0");
  });

  it("keeps the digit when the key writes a digit", () => {
    expect(keyOf(typed("1", "Digit1"))).toBe("1");
  });

  it("falls back to the lowercased key for a named key", () => {
    expect(keyOf(typed("Escape", "Escape"))).toBe("escape");
  });

  it("uses the code letter for a non-Latin letter", () => {
    expect(keyOf(typed("ф", "KeyA"))).toBe("a");
  });
});
