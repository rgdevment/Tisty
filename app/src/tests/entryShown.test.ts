import { describe, expect, it } from "vitest";
import { entryShown } from "../userHooks";

describe("the entry as the person reads it", () => {
  it("drops the indent the other lines share and the first line's start", () => {
    expect(entryShown('  {\n      "type": "command",\n      "command": "x"\n    }')).toBe(
      '{\n  "type": "command",\n  "command": "x"\n}',
    );
  });

  it("works for tabs and keeps a deeper indent relative to the shallowest", () => {
    expect(entryShown('\t{\n\t\t"a": 1,\n\t\t\t"b": 2\n\t}')).toBe('{\n\t"a": 1,\n\t\t"b": 2\n}');
  });

  it("reads CRLF lines and writes them back with LF", () => {
    expect(entryShown('{\r\n    "a": 1\r\n  }')).toBe('{\n  "a": 1\n}');
  });

  it("leaves a single line as it is, trimmed at its start", () => {
    expect(entryShown('   { "a": 1 }')).toBe('{ "a": 1 }');
    expect(entryShown("")).toBe("");
  });

  it("ignores blank lines for the shared indent and empties them", () => {
    expect(entryShown('{\n    "a": 1,\n   \n\n    "b": 2\n  }')).toBe(
      '{\n  "a": 1,\n\n\n  "b": 2\n}',
    );
  });
});
