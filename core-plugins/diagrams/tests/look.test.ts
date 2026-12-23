import type { Look } from "tisty-api";
import { beforeEach, describe, expect, it } from "vitest";
import { wear } from "../src/look";

const look = (over: Partial<Look> = {}) =>
  ({
    theme: { bg: "#fff", ink: "#111" },
    dark: false,
    language: "en",
    hues: { teal: "#0a8" },
    urgent: "#c00",
    ...over,
  }) as unknown as Look;

let root: HTMLElement;

beforeEach(() => {
  root = document.createElement("html");
});

describe("the look a frame wears", () => {
  it("sets the colour scheme of the root to follow dark, and the theme with it", () => {
    wear(look({ dark: true }), root);
    expect(root.style.colorScheme).toBe("dark");
    expect(root.dataset.theme).toBe("dark");

    wear(look({ dark: false }), root);
    expect(root.style.colorScheme).toBe("light");
    expect(root.dataset.theme).toBe("light");
  });

  it("takes the words from size, and keeps the last ones when none is given", () => {
    wear(look({ size: 15 }), root);
    expect(root.style.getPropertyValue("--words")).toBe("15px");

    wear(look(), root);
    expect(root.style.getPropertyValue("--words")).toBe("15px");
  });

  it("gives the colours under --tisty-, and leaves out what is not said", () => {
    wear(look({ lift: "#eee" }), root);

    expect(root.style.getPropertyValue("--tisty-bg")).toBe("#fff");
    expect(root.style.getPropertyValue("--tisty-ink")).toBe("#111");
    expect(root.style.getPropertyValue("--tisty-hue-teal")).toBe("#0a8");
    expect(root.style.getPropertyValue("--tisty-urgent")).toBe("#c00");
    expect(root.style.getPropertyValue("--tisty-lift")).toBe("#eee");

    wear(look({ urgent: "" }), root);
    expect(root.style.getPropertyValue("--tisty-urgent")).toBe("#c00");
  });
});
