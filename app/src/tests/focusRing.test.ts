import { readdirSync, readFileSync } from "node:fs";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { pointed } from "../pointed";
import { above } from "./above";

const sheet = readFileSync("src/index.css", "utf8").replace(/\/\*[\s\S]*?\*\//g, "");

const depthAt = (at: number) => {
  const before = sheet.slice(0, at);
  return before.split("{").length - before.split("}").length;
};

const tsx = (root: string): string[] =>
  readdirSync(root, { recursive: true, encoding: "utf8" })
    .map((one) => `${root}/${one.replace(/\\/g, "/")}`)
    .filter((one) => one.endsWith(".tsx") && !one.startsWith("src/tests/"));

describe("the one focus ring", () => {
  const rule = /\n:focus-visible:not\([^{}]*\{([^}]*)\}/.exec(sheet);

  it("sits outside any layer, so no utility takes it away", () => {
    expect(rule).not.toBeNull();
    expect(depthAt((rule?.index ?? 0) + 1)).toBe(0);
  });

  it("is an outline of two pixels in the ring's colour, not a shadow", () => {
    expect(rule?.[1]).toContain("outline: 2px solid var(--ring);");
    expect(rule?.[1]).not.toContain("box-shadow");
  });

  it("wears the accent, and the system's highlight under forced colours", () => {
    expect(sheet).toMatch(/:root \{\s*--ring: var\(--tisty-accent\);\s*\}/);
    expect(sheet).toMatch(
      /@media \(forced-colors: active\) \{\s*:root \{\s*--ring: Highlight;\s*\}\s*\}/,
    );
  });

  it("is never redrawn by a component", () => {
    const own = /(focus|focus-visible|focus-within):ring|focus-visible:outline-/;
    const drawn = [...tsx("src"), ...tsx(above("packages/tisty-diagrams/src"))].filter((one) =>
      own.test(readFileSync(one, "utf8")),
    );

    expect(drawn).toEqual([]);
  });
});

describe("the ring the kit gives every plugin", () => {
  const look = readFileSync(above("create-tisty-plugin/template/sdk/look.css"), "utf8").replace(
    /\/\*[\s\S]*?\*\//g,
    "",
  );
  const rule = /(?:^|\n)((?::where\()?:focus-visible[^{}]*)\{([^}]*)\}/.exec(look);

  it("is the accent's, out of any layer, and reaches a button", () => {
    const button = document.createElement("button");

    expect(rule?.[2]).toMatch(/outline: 2px solid var\(--tisty-accent\b/);
    expect(button.matches(rule?.[1].trim().replace(":focus-visible", "*") ?? "none")).toBe(true);
  });
});

describe("whether the focus came from the pointer", () => {
  const root = document.documentElement;

  let stop: () => void;

  beforeEach(() => {
    stop = pointed();
  });

  afterEach(() => stop());

  const fields = () => {
    document.body.innerHTML = '<input aria-label="one" /><input aria-label="two" />';
    return [...document.querySelectorAll("input")];
  };

  it("is quiet for the field the window opens on, until a key moves it", async () => {
    const [one, two] = fields();

    one.focus();
    expect(root.hasAttribute("data-pointed")).toBe(true);

    await userEvent.tab();
    expect(document.activeElement).toBe(two);
    expect(root.hasAttribute("data-pointed")).toBe(false);
  });

  it("says so after a press, and takes it back after a key", async () => {
    const [one, two] = fields();

    await userEvent.click(one);
    expect(root.hasAttribute("data-pointed")).toBe(true);

    await userEvent.tab();
    expect(document.activeElement).toBe(two);
    expect(root.hasAttribute("data-pointed")).toBe(false);
  });

  it("holds through typing until the focus moves", async () => {
    const [one] = fields();

    await userEvent.click(one);
    await userEvent.keyboard("words");
    expect(root.hasAttribute("data-pointed")).toBe(true);

    await userEvent.tab();
    expect(root.hasAttribute("data-pointed")).toBe(false);
  });

  const leave = () => window.dispatchEvent(new FocusEvent("blur"));

  it("forgets the press when the window is left", async () => {
    const [one, two] = fields();

    await userEvent.click(one);
    leave();
    two.focus();

    expect(root.hasAttribute("data-pointed")).toBe(false);
  });

  it("keeps what it said when the same field gets the focus back with the window", async () => {
    const [one] = fields();

    await userEvent.click(one);
    await userEvent.keyboard("a");
    leave();
    one.dispatchEvent(new FocusEvent("focusin", { bubbles: true }));

    expect(root.hasAttribute("data-pointed")).toBe(true);
  });
});
