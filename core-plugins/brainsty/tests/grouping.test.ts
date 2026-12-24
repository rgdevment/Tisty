import { describe, expect, it } from "vitest";
import { EVERYTHING, hiddenBy } from "../src/core/sifting.ts";
import { networkOf } from "./shapes.ts";

const network = networkOf({
  nodes: [
    { id: "a.md", kind: "doc", title: "A", group: "f1" },
    { id: "CLAUDE.md", kind: "doc", title: "CLAUDE", group: "a1" },
    { id: "01A", kind: "task", title: "bread", group: "l1" },
    { id: "#home", kind: "tag", title: "home" },
  ],
  edges: [[0, 3, 3]],
});

describe("the folders of the agents", () => {
  it("leaves out what sits in the folders asked, and nothing else", () => {
    const today = new Date("2026-11-19");

    expect(hiddenBy(network, EVERYTHING, today, new Set(["a1"]))).toEqual([
      false,
      true,
      false,
      false,
    ]);
    expect(hiddenBy(network, EVERYTHING, today)).toEqual([false, false, false, false]);
  });
});
