import { readdirSync, readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

const TYPE = ["27", "21", "14.5", "13", "12.5", "11.5", "10.5", "9"];
const CORNERS = ["md", "full", "[10px]"];
const VEILS = ["10", "40", "70"];

const looked = ["src/ui", "src/ui/viewer", "src/plugins", "src"];

const sources = (): { name: string; body: string }[] =>
  looked.flatMap((where) =>
    readdirSync(where, { withFileTypes: true })
      .filter((one) => one.isFile() && /\.tsx$/.test(one.name))
      .map((one) => ({
        name: `${where}/${one.name}`,
        body: readFileSync(`${where}/${one.name}`, "utf8"),
      })),
  );

const strays = (of: RegExp, allowed: string[]): string[] =>
  sources().flatMap(({ name, body }) =>
    [...body.matchAll(of)]
      .map((hit) => hit[1] ?? "bare")
      .filter((one) => !allowed.includes(one))
      .map((one) => `${name}: ${one}`),
  );

// The column beside a sheet is drawn by the editor's package from its own stylesheet, which the window loads.
const SIDE = "../packages/tisty-editor/src/side.css";
const PX = { TYPE: ["21", "13", "12.5", "11.5", "10.5", "10", "9"], CORNERS: ["6", "10", "999"] };

describe("the column's own sheet keeps to the house's scale", () => {
  const sheet = readFileSync(SIDE, "utf8");
  const off = (of: RegExp, allowed: string[]) =>
    [...sheet.matchAll(of)].map((hit) => hit[1]).filter((one) => !allowed.includes(one));

  it("sets type at the house's sizes", () => {
    expect(off(/font-size:\s*([0-9.]+)px/g, PX.TYPE)).toEqual([]);
  });

  it("rounds corners the house's ways", () => {
    expect(off(/border-radius:\s*([0-9.]+)px/g, PX.CORNERS)).toEqual([]);
  });
});

describe("the house keeps one scale", () => {
  it("sets type at one of the eight sizes, and no other", () => {
    expect(strays(/\btext-\[([0-9.]+)px\]/g, TYPE)).toEqual([]);
  });

  it("never reaches for a named size, which a bracketed guard cannot see", () => {
    expect(strays(/\btext-(xs|sm|base|lg|[0-9]?xl)\b/g, [])).toEqual([]);
  });

  it("rounds a corner three ways, and no other", () => {
    expect(
      strays(/\brounded(?:-[trbl][lr]?)?-(\[[0-9]+px\]|none|sm|md|lg|xl|2xl|3xl|full)/g, CORNERS),
    ).toEqual([]);
  });

  it("never leaves a corner bare, which takes four pixels nothing else uses", () => {
    expect(strays(/\brounded(?:-[trbl][lr]?)?(?![-\w[])/g, [])).toEqual([]);
  });

  it("veils a colour at one of three strengths, and no other", () => {
    expect(
      strays(/\b(?:bg|text|border|ring|outline|fill|stroke)-[a-z-]+\/([0-9]+)/g, VEILS),
    ).toEqual([]);
  });
});

describe("the tone of the window", () => {
  it("is read by looks.css alone, so no view colours itself by it", () => {
    const sheets = readdirSync("src").filter((one) => one.endsWith(".css") && one !== "looks.css");
    const reading = [
      ...sheets.map((one) => ({ name: one, body: readFileSync(`src/${one}`, "utf8") })),
      ...sources(),
    ].filter(({ body }) => /data-tone|dataset\.tone/.test(body));
    expect(reading.map((one) => one.name)).toEqual([]);
  });
});

describe("the small letter", () => {
  const sheet = readFileSync("src/index.css", "utf8");
  const small = /([^{}]*)\{\s*font-family: var\(--font-small\);/.exec(sheet)?.[1].trim() ?? "";
  const dressed = (classes: string) => {
    const one = document.createElement("span");
    one.className = classes;
    return one.matches(small);
  };

  it.each(["9", "10.5", "11.5"])("dresses %spx, but never what asks for code", (size) => {
    expect(dressed(`text-[${size}px]`)).toBe(true);
    expect(dressed(`font-mono text-[${size}px]`)).toBe(false);
  });
});

describe("a tinted head", () => {
  const sheet = readFileSync("../packages/tisty-sheet/src/page.css", "utf8");

  it("draws what it holds in its own letters, and a name being written apart", () => {
    expect(sheet).toMatch(
      /thead th:not\(blockquote\.callout \*\) > \* \{\s*--tisty-ink: var\(--tisty-sheet\);\s*--tisty-accent: var\(--tisty-sheet\);/,
    );
    expect(sheet).toMatch(
      /thead th:not\(blockquote\.callout \*\) > \.table-input \{\s*--tisty-ink: inherit;\s*--tisty-accent: inherit;/,
    );
    expect(sheet).toContain("background: color-mix(in srgb, var(--design-ink) 30%, transparent);");
    expect(sheet).toContain("background: color-mix(in srgb, var(--tisty-sheet) 35%, transparent);");
    expect(sheet).toMatch(/thead th:has\(> \.table-input\) \{\s*background: var\(--tisty-sheet\);/);
  });
});

describe("a column with a design of one's own", () => {
  it("scrolls whole where it does not fit, so its fonts are never cut", () => {
    const sheet = readFileSync(SIDE, "utf8");
    expect(sheet).toMatch(/\.side:has\(\.side-own\) \{\s*overflow-y: auto;/);
    expect(sheet).toMatch(/\.side-top:has\(\.side-own\) \{\s*flex-shrink: 0;/);
  });
});

describe("the font of a design", () => {
  const sheet = readFileSync("../packages/tisty-sheet/src/page.css", "utf8");

  it("is the sheet's alone, and what keeps its own keeps the code's too", () => {
    expect(sheet).toMatch(/html\[data-designed\] \.page \{\s*font-family: var\(--design-font\);/);
    expect(sheet).not.toMatch(/html\[data-designed\] body \{[^}]*font-family/);
    expect(sheet).toMatch(/figure\.code,[^{]*\{\s*font-family: var\(--own-font\);/);
  });
});
