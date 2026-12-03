import { EditorState } from "@codemirror/state";
import { describe, expect, it } from "vitest";
import { anchored } from "../../src/edit/formatting";

const at = (doc: string) => anchored(EditorState.create({ doc }), doc.length);

describe("a # typed inside the address of a link", () => {
  it("is an anchor while the address is still open", () => {
    expect(at("[a](")).toBe(true);
    expect(at("[a](page")).toBe(true);
    expect(at("see [a](page.md")).toBe(true);
  });

  it("is no anchor once the address is closed, broken by a space or never opened", () => {
    expect(at("[a](page)")).toBe(false);
    expect(at("[a](page )")).toBe(false);
    expect(at("[a](page b")).toBe(false);
    expect(at("plain words")).toBe(false);
    expect(at("")).toBe(false);
  });

  it("stays fast on a long line", () => {
    const started = performance.now();
    at("](".repeat(50_000));
    at("a".repeat(100_000));
    expect(performance.now() - started).toBeLessThan(200);
  });
});
