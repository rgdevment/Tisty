import { CompletionContext } from "@codemirror/autocomplete";
import { EditorState } from "@codemirror/state";
import { describe, expect, it } from "vitest";
import { type FrontKey, fronting, frontSpan } from "../../src/edit/fronting";

const FRONTS: readonly FrontKey[] = [
  { key: "name", hint: "the name" },
  { key: "description", hint: "what it does" },
];

const at = (doc: string, explicit = false) => {
  const pos = doc.indexOf("|");
  const text = doc.replaceAll("|", "");
  const state = EditorState.create({ doc: text });
  return { state, context: new CompletionContext(state, pos, explicit) };
};

const asked = (doc: string, fronts: readonly FrontKey[] = FRONTS, explicit = false) => {
  const { context } = at(doc, explicit);
  return fronting(() => fronts)(context) as {
    from: number;
    to: number;
    options: { label: string; apply: string; detail: string }[];
  } | null;
};

describe("the span of a front block", () => {
  it("runs from its first key to the closing line", () => {
    const { state } = at("---\nname: x\n---\nBody");
    expect(frontSpan(state)).toEqual({ from: 4, to: 12 });
  });

  it("accepts a BOM and a closing line of three dots", () => {
    const { state } = at("﻿---\nname: x\n...\nBody");
    expect(frontSpan(state)).not.toBeNull();
  });

  it("is none without an opening line, without a closing line or in a one-line document", () => {
    expect(frontSpan(at("Body\n---\nname: x\n---").state)).toBeNull();
    expect(frontSpan(at("---\nname: x\nBody").state)).toBeNull();
    expect(frontSpan(at("---").state)).toBeNull();
  });
});

describe("suggesting the keys a front block lacks", () => {
  it("offers the missing keys when a word starts at the start of a line", () => {
    const result = asked("---\nna|\n---\nBody");
    expect(result?.from).toBe(4);
    expect(result?.to).toBe(6);
    expect(result?.options.map((one) => one.label)).toEqual(["name", "description"]);
  });

  it("inserts the key followed by a colon and a space", () => {
    const result = asked("---\nna|\n---\nBody");
    expect(result?.options[0].apply).toBe("name: ");
    expect(result?.options[0].detail).toBe("the name");
  });

  it("leaves out keys already written, whatever their case", () => {
    const result = asked("---\nName: x\nde|\n---\nBody");
    expect(result?.options.map((one) => one.label)).toEqual(["description"]);
  });

  it("offers nothing once every key is written", () => {
    expect(asked("---\nname: x\ndescription: y\nde|\n---\n")).toBeNull();
  });

  it("offers on an empty line only when asked for", () => {
    expect(asked("---\n|\n---\nBody")?.options).toHaveLength(2);
  });

  it("offers nothing mid-line after a key, a colon or spaces", () => {
    expect(asked("---\nname: x|\n---\nBody")).toBeNull();
    expect(asked("---\n  na|\n---\nBody")).toBeNull();
    expect(asked("---\nname:|\n---\nBody")).toBeNull();
  });

  it("offers nothing outside the block", () => {
    expect(asked("na|\n---\nname: x\n---\n")).toBeNull();
    expect(asked("---\nname: x\n---\nde|")).toBeNull();
  });

  it("offers nothing when there is no block or no key is asked for", () => {
    expect(asked("na|\nBody")).toBeNull();
    expect(asked("---\nna|\n---\n", [])).toBeNull();
  });

  it("asks for the keys again at each use", () => {
    let fronts: readonly FrontKey[] | undefined;
    const source = fronting(() => fronts);
    const { context } = at("---\nna|\n---\n");
    expect(source(context)).toBeNull();
    fronts = FRONTS;
    expect(source(context)?.options).toHaveLength(2);
  });
});
