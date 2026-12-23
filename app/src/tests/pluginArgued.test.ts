import { describe, expect, it } from "vitest";
import { argued } from "../plugins/argued";
import { BridgeRefusal } from "../plugins/bridge";

describe("argued", () => {
  it("reads no arguments as an empty object, whether none or null", () => {
    expect(argued(undefined, ["source"])).toEqual({});
    expect(argued(null, ["source"])).toEqual({});
    expect(argued(undefined, [])).toEqual({});
  });

  it("gives back the object when every key is known, or none is said", () => {
    const args = { source: "a", clicks: 2 };

    expect(argued(args, ["source", "clicks"])).toBe(args);
    expect(argued({}, [])).toEqual({});
    expect(argued({ source: undefined }, ["source"])).toEqual({ source: undefined });
  });

  it("refuses a key it does not know as invalid, even beside known ones", () => {
    for (const [args, known] of [
      [{ more: 1 }, []],
      [{ source: "a", more: 1 }, ["source"]],
      [{ Source: "a" }, ["source"]],
    ] as const)
      expect(() => argued(args, known)).toThrow(BridgeRefusal);
    expect(() => argued({ more: 1 }, [])).toThrow(expect.objectContaining({ code: "invalid" }));
  });

  it("refuses whatever is not an object as invalid", () => {
    for (const args of [[], ["source"], "source", "", 0, 3, true, false])
      expect(() => argued(args, ["source"])).toThrow(expect.objectContaining({ code: "invalid" }));
  });
});
