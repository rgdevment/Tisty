import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { themeCss } from "../plugins/theming";
import { lit } from "../ui/lit";
import { above } from "./above";

vi.mock("../core", async (original) => ({
  ...(await original<typeof import("../core")>()),
  docDrawn: (body: string) => Promise.resolve(`<h1>${body}</h1><p>Words</p>`),
}));

import { webPage } from "../ui/webPage";

const htmlOf = async (...asked: Parameters<typeof webPage>) => (await webPage(...asked)).html;

const TOKENS = readFileSync(above("packages/tisty-sheet/src/tokens.css"), "utf8");
// The at-rules at its head are Tailwind's, for the bundler to read.
const WINDOW = readFileSync(resolve(process.cwd(), "src/index.css"), "utf8").replace(
  /^@(import|source|custom-variant)[^;]*;$/gm,
  "",
);

// What the page is drawn with, read from the files: a test run gives an empty text for an imported stylesheet.
const SHEET = above("packages/tisty-sheet/src/shell.ts");
const DRAWN = [
  ...[...readFileSync(SHEET, "utf8").matchAll(/"\.\/(\w+\.css)\?raw"/g)].map(([, file]) =>
    resolve(SHEET, "..", file),
  ),
  resolve(process.cwd(), "src/ui/taskpage.css"),
]
  .map((file) => readFileSync(file, "utf8"))
  .join("\n");

const ROOT = document.documentElement;
const dress = (css: string) => {
  const style = document.createElement("style");
  style.className = "dressed";
  style.textContent = css;
  document.head.append(style);
};

const said = (css: string): Map<string, string> =>
  new Map(
    [...css.matchAll(/(--tisty-[a-z0-9-]+)\s*:\s*([^;}]+)/g)].map(([, name, value]) => [
      name,
      value.trim(),
    ]),
  );

const resolved = (tokens: Map<string, string>, name: string): string | undefined => {
  const value = tokens.get(name);
  const points = value?.match(/^var\((--tisty-[a-z0-9-]+)\)$/)?.[1];
  return points ? resolved(tokens, points) : value;
};

const THEME = {
  light: { ink: "#111111", accent: "#222222", sheet: "#333333", bg: "#444444" },
  dark: { ink: "#555555", accent: "#666666", sheet: "#777777", bg: "#888888" },
};

beforeEach(() => {
  dress(TOKENS);
  dress(WINDOW);
});

afterEach(() => {
  for (const one of document.querySelectorAll("style.dressed")) one.remove();
  ROOT.removeAttribute("data-theme");
  ROOT.removeAttribute("data-plugin-theme");
});

describe.each([
  ["light", false],
  ["light", true],
  ["dark", false],
  ["dark", true],
] as const)("what leaves a %s window, a plugin's theme worn: %s", (theme, plugged) => {
  beforeEach(() => {
    if (theme === "dark") ROOT.setAttribute("data-theme", "dark");
    if (!plugged) return;
    ROOT.setAttribute("data-plugin-theme", "sepia");
    dress(themeCss(THEME));
  });

  it("defines every colour the exported page asks for", async () => {
    const page = new DOMParser().parseFromString(await htmlOf(["Plan"], "Plan"), "text/html");
    const tokens = said(page.head.querySelector("style")?.textContent ?? "");
    const asked = new Set(
      [...`${DRAWN}${page.documentElement.outerHTML}`.matchAll(/var\((--tisty-[a-z0-9-]+)\)/g)].map(
        ([, name]) => name,
      ),
    );

    // A design of the document's own brings this one, and only its pages ask for it.
    asked.delete("--tisty-heading");

    expect(asked).toContain("--tisty-ink");
    expect([...asked].filter((name) => !resolved(tokens, name))).toEqual([]);
  });

  it("wears Tisty's own light colours", () => {
    const tokens = said(lit());
    const colour = (name: string) => resolved(tokens, `--tisty-${name}`);

    expect(
      ["rail", "desk", "sheet", "ink", "soft", "faint", "accent", "bg", "panel"].map(colour),
    ).toEqual([
      "#f6f6f8",
      "#eceef1",
      "#ffffff",
      "#1d1d1f",
      "#57575c",
      "#67676b",
      "#0060e3",
      "#ffffff",
      "#fbfbfd",
    ]);
    expect(["line", "hair", "hover", "accent-soft", "active", "hue-red"].map(colour)).toEqual([
      "rgb(0 0 0 / 0.16)",
      "rgb(0 0 0 / 0.09)",
      "rgb(0 0 0 / 0.035)",
      "rgb(0 96 227 / 0.08)",
      "rgb(0 0 0 / 0.06)",
      "#c62f45",
    ]);
  });
});
