import { describe, expect, it } from "vitest";
import { CALLOUT_KINDS, calloutOf, recalled, unquoted } from "../src/callouts";

describe("the kind of a callout", () => {
  it.each(CALLOUT_KINDS)("reads %s from a quoted marker in either case", (kind) => {
    expect(calloutOf(`> [!${kind.toUpperCase()}]\n> text`)).toBe(kind);
    expect(calloutOf(`> [!${kind}]\n> text`)).toBe(kind);
  });

  it("reads a marker that carries words after it", () => {
    expect(calloutOf("> [!NOTE] A title\n> text")).toBe("note");
  });

  it("reads a marker alone on its block and one with Windows line ends", () => {
    expect(calloutOf("> [!WARNING]")).toBe("warning");
    expect(calloutOf("> [!CAUTION]\r\n> text\r\n")).toBe("caution");
  });

  it("reads an indented quote", () => {
    expect(calloutOf("  > [!TIP]\n  > text")).toBe("tip");
  });

  it("reads a colon fence in either case, with or without its closing", () => {
    expect(calloutOf(":::tip\nbody\n:::")).toBe("tip");
    expect(calloutOf(":::Important\nbody")).toBe("important");
  });

  it("gives nothing for an idea, an unknown kind, a plain quote or a plain block", () => {
    expect(calloutOf("> [!IDEA]\n> text")).toBeNull();
    expect(calloutOf("> [!FOO]\n> text")).toBeNull();
    expect(calloutOf(":::foo\nbody\n:::")).toBeNull();
    expect(calloutOf("> just a quote")).toBeNull();
    expect(calloutOf("plain text")).toBeNull();
    expect(calloutOf("")).toBeNull();
  });

  it("reads only the first line", () => {
    expect(calloutOf("> quote\n> [!NOTE]")).toBeNull();
  });
});

describe("a callout given another kind", () => {
  it("changes only the kind and keeps the rest of the block", () => {
    expect(recalled("> [!NOTE]\n> hi\n", "warning")).toBe("> [!WARNING]\n> hi\n");
  });

  it("keeps the words after the marker, the indent and the line ends", () => {
    expect(recalled("  > [!note] Some words\r\n  > body\r\n", "tip")).toBe(
      "  > [!TIP] Some words\r\n  > body\r\n",
    );
  });

  it("keeps the colon style and its closing", () => {
    expect(recalled(":::tip\nbody\n:::\n", "caution")).toBe(":::caution\nbody\n:::\n");
    expect(recalled(":::tip\nbody", "note")).toBe(":::note\nbody");
  });

  it("keeps a nested quote untouched", () => {
    expect(recalled("> [!NOTE]\n> > x\n> y", "important")).toBe("> [!IMPORTANT]\n> > x\n> y");
  });

  it("gives nothing for what is no callout", () => {
    expect(recalled("> [!IDEA]\n> x", "note")).toBeNull();
    expect(recalled("> [!FOO]\n> x", "note")).toBeNull();
    expect(recalled("> plain", "note")).toBeNull();
  });
});

describe("a callout taken out and its text left", () => {
  it("drops the marker and one level of quote", () => {
    expect(unquoted("> [!NOTE]\n> hi\n> there")).toBe("hi\nthere");
  });

  it("makes the words after the marker the first line", () => {
    expect(unquoted("> [!note] A title\n> body\n")).toBe("A title\nbody\n");
  });

  it("keeps the line ends of a Windows block", () => {
    expect(unquoted("> [!TIP]\r\n> a\r\n> b\r\n")).toBe("a\r\nb\r\n");
  });

  it("skips an empty quoted line right after the marker", () => {
    expect(unquoted("> [!NOTE]\n>\n> body")).toBe("body");
  });

  it("takes off one level of a nested quote only", () => {
    expect(unquoted("> [!NOTE]\n> > x\n> y")).toBe("> x\ny");
  });

  it("takes the opening and the closing off a colon fence", () => {
    expect(unquoted(":::tip\nbody\n:::\n")).toBe("body\n");
    expect(unquoted(":::tip\nbody\nmore\n:::")).toBe("body\nmore");
  });

  it("takes a colon fence that was never closed", () => {
    expect(unquoted(":::tip\nbody\nmore\n")).toBe("body\nmore\n");
  });

  it("leaves nothing of a callout that held no text", () => {
    expect(unquoted("> [!NOTE]")).toBe("");
    expect(unquoted(":::tip\n:::")).toBe("");
  });

  it("keeps the trailing breaks of the block", () => {
    expect(unquoted("> [!NOTE]\n> a\n\n\n")).toBe("a\n\n\n");
    expect(unquoted(":::tip\nx\r\n:::\r\n\r\n")).toBe("x\r\n\r\n");
  });

  it("gives nothing for what is no callout", () => {
    expect(unquoted("> [!IDEA]\n> x")).toBeNull();
    expect(unquoted("> [!FOO]\n> x")).toBeNull();
    expect(unquoted("> plain")).toBeNull();
    expect(unquoted("text")).toBeNull();
  });
});

describe("the tail of a block walked from its end", () => {
  it("keeps dropping a line cut by a lone carriage return", () => {
    expect(unquoted("> [!NOTE]\n> a\r> b")).toBe("b");
    expect(unquoted("> [!NOTE]\n> a\r> b\n")).toBe("b\n");
    expect(unquoted(":::tip\na\rb\n:::")).toBe("b");
    expect(unquoted("> [!NOTE]\r> a")).toBeNull();
  });

  it("keeps a trailing lone carriage return as part of the tail", () => {
    expect(unquoted("> [!NOTE]\n> a\r")).toBe("a\r");
    expect(unquoted("> [!NOTE]\n> a\r\r\n")).toBe("a\r\r\n");
  });

  it("mixes line endings inside one block", () => {
    expect(unquoted("> [!NOTE] t\n> a\n> b\r\n\r\n")).toBe("t\na\nb\r\n\r\n");
  });

  it("stays fast on a long run of blank lines", () => {
    const blocks = [`> [!NOTE] hi\n${"\n".repeat(100_000)}x`, `${"\n".repeat(100_000)}x`];
    for (const block of blocks) {
      const started = performance.now();
      unquoted(block);
      expect(performance.now() - started).toBeLessThan(200);
    }
  });
});
