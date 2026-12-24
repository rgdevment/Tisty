import { expect, it } from "vitest";
import { letterOf } from "../src/ui/keys.ts";

it("reads a letter from the key, or from its place when the key writes none", () => {
  expect(letterOf({ code: "KeyM", key: "A" })).toBe("a");
  expect(letterOf({ code: "KeyM", key: "Ь" })).toBe("m");
  expect(letterOf({ code: "Digit1", key: "1" })).toBe("");
});
