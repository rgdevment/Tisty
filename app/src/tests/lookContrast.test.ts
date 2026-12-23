import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { describe, expect, it } from "vitest";
import { THEME_TOKENS } from "../plugins/look";
import { LOOKS, TONES } from "../windowLook";
import { above } from "./above";
import { owned } from "./theme";

type Rgb = [number, number, number];
type Colour = { rgb: Rgb; alpha: number };
type Combo = { look: string; tone: string; theme: "light" | "dark" };
type Rule = { selector: string; specificity: number; declared: [string, string][] };

const AA = 4.5;

const looksCss = readFileSync(resolve(process.cwd(), "src/looks.css"), "utf8");

const rulesOf = (css: string): Rule[] =>
  [...css.replace(/\/\*[\s\S]*?\*\//g, "").matchAll(/([^{};]+)\{([^{}]*)\}/g)].flatMap(
    ([, head, body]) => {
      const declared = body
        .split(";")
        .map((line) => line.match(/^\s*(--[\w-]+)\s*:\s*([\s\S]+?)\s*$/))
        .filter((found) => found !== null)
        .map((found): [string, string] => [found[1], found[2].replace(/\s+/g, " ")]);
      return head
        .trim()
        .split(",")
        .map((one) => one.trim())
        .filter((selector) =>
          /^(:root)?(\[data-[\w-]+(="[\w-]+")?\]|:not\(\[data-plugin-theme\]\))*$/.test(selector),
        )
        .filter((selector) => selector !== "")
        .map((selector) => ({
          selector,
          specificity: (selector.match(/:root|\[/g) ?? []).length,
          declared,
        }));
    },
  );

const matches = (selector: string, combo: Combo): boolean =>
  [
    ...selector.replace(/:not\([^)]*\)\)?/g, "").matchAll(/\[data-([\w-]+)(?:="([\w-]+)")?\]/g),
  ].every(([, name, value]) => {
    const worn = (combo as Record<string, string>)[name];
    return worn !== undefined && (value === undefined || worn === value);
  });

const winners = (rules: Rule[], combo: Combo): Map<string, { value: string; selector: string }> => {
  const out = new Map<string, { value: string; selector: string }>();
  const applying = rules
    .filter((rule) => matches(rule.selector, combo))
    .sort((a, b) => a.specificity - b.specificity);
  for (const rule of applying)
    for (const [name, value] of rule.declared) out.set(name, { value, selector: rule.selector });
  return out;
};

const rules = rulesOf(
  owned(
    [
      above("packages/tisty-sheet/src/tokens.css"),
      resolve(process.cwd(), "src/index.css"),
      resolve(process.cwd(), "src/looks.css"),
    ]
      .map((file) => readFileSync(file, "utf8"))
      .join("\n"),
  ),
);

const resolver = (combo: Combo) => {
  const declared = winners(rules, combo);
  const read = (name: string): string => {
    const found = declared.get(name);
    if (!found) throw new Error(`${name} is not declared for ${Object.values(combo).join("/")}`);
    return found.value.replace(/var\((--[\w-]+)\)/g, (_, other: string) => read(other));
  };
  return read;
};

const coloursIn = (value: string): Colour[] =>
  [...value.matchAll(/#([0-9a-f]{6})\b|rgb\((\d+) (\d+) (\d+)(?: \/ ([\d.]+))?\)/gi)].map(
    ([, hex, r, g, b, a]) =>
      hex
        ? { rgb: [0, 2, 4].map((at) => parseInt(hex.slice(at, at + 2), 16)) as Rgb, alpha: 1 }
        : { rgb: [+r, +g, +b], alpha: a === undefined ? 1 : +a },
  );

const only = (value: string): Colour => {
  const found = coloursIn(value);
  if (found.length !== 1) throw new Error(`${value} is not one colour`);
  return found[0];
};

const over = (tint: Colour, base: Rgb): Rgb =>
  base.map((c, i) => tint.rgb[i] * tint.alpha + c * (1 - tint.alpha)) as Rgb;

const lin = (c: number) => (c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4);
const lum = ([r, g, b]: Rgb) =>
  0.2126 * lin(r / 255) + 0.7152 * lin(g / 255) + 0.0722 * lin(b / 255);
const ratio = (a: Rgb, b: Rgb) => {
  const [hi, lo] = [lum(a), lum(b)].sort((x, y) => y - x);
  return (hi + 0.05) / (lo + 0.05);
};

type Ground = { label: string; kind: string; rgb: Rgb };

const groundsOf = (combo: Combo): Ground[] => {
  const read = resolver(combo);
  const solid = (name: string) => only(read(`--tisty-${name}`)).rgb;
  const plain: Ground[] = ["desk", "bg", "panel", "sheet", "rail"].map((name) => ({
    label: name,
    kind: name,
    rgb: solid(name),
  }));
  const painted = coloursIn(read("--look-ground")).filter((one) => one.alpha === 1);
  const ground = painted.length ? painted : [only(read("--look-ground"))];
  ground.forEach((one, i) => {
    plain.push({ label: `ground#${i}`, kind: "ground", rgb: one.rgb });
  });
  coloursIn(read("--look-sides"))
    .filter((one) => one.alpha === 1)
    .forEach((one, i) => {
      plain.push({ label: `sides#${i}`, kind: "sides", rgb: one.rgb });
    });
  for (const block of coloursIn(read("--look-block")))
    if (block.alpha === 1) plain.push({ label: "block", kind: "block", rgb: block.rgb });
    else
      ground.forEach((one, i) => {
        plain.push({ label: `block/ground#${i}`, kind: "block", rgb: over(block, one.rgb) });
      });
  const active = only(read("--tisty-active"));
  const soft = only(read("--tisty-accent-soft"));
  return plain.flatMap((one) => [
    one,
    { ...one, label: `${one.label}+active`, rgb: over(active, one.rgb) },
    { ...one, label: `${one.label}+accent-soft`, rgb: over(soft, one.rgb) },
  ]);
};

const COMBOS: Combo[] = LOOKS.flatMap((look) =>
  TONES.flatMap((tone) => (["light", "dark"] as const).map((theme) => ({ look, tone, theme }))),
);

const named = (combo: Combo) => `${combo.look}/${combo.tone}/${combo.theme}`;

const hexOf = (rgb: Rgb) =>
  `#${rgb.map((c) => Math.round(c).toString(16).padStart(2, "0")).join("")}`;

const short = (ink: string, on: (ground: Ground) => boolean): string[] =>
  COMBOS.flatMap((combo) => {
    const read = resolver(combo);
    const colour = only(read(`--tisty-${ink}`)).rgb;
    return groundsOf(combo)
      .filter(on)
      .filter((ground) => ratio(colour, ground.rgb) < AA)
      .map(
        (ground) =>
          `${named(combo)} ${ink} ${read(`--tisty-${ink}`)} on ${ground.label} ${hexOf(ground.rgb)} = ${ratio(colour, ground.rgb).toFixed(3)}`,
      );
  });

describe("every look, tone and theme holds up where it is painted", () => {
  it("covers the eighteen combinations with real grounds", () => {
    expect(COMBOS).toHaveLength(18);
    for (const combo of COMBOS) {
      const grounds = groundsOf(combo);
      expect(grounds.length).toBeGreaterThanOrEqual(24);
      if (combo.look === "serene") {
        expect(grounds.filter((one) => one.kind === "ground")).toHaveLength(12);
        expect(grounds.filter((one) => one.label.startsWith("block/ground#"))).toHaveLength(12);
      }
    }
  });

  it.each(["soft", "faint", "accent"])("%s clears AA on every ground", (ink) => {
    expect(short(ink, () => true)).toEqual([]);
  });

  it("draws the amber of the sides at AA, on them and on their blocks", () => {
    const dim = COMBOS.flatMap((combo) => {
      const amber = only(resolver(combo)("--look-amber")).rgb;
      return groundsOf(combo)
        .filter(
          (one) => ["sides", "rail"].includes(one.kind) && !one.label.endsWith("+accent-soft"),
        )
        .filter((one) => ratio(amber, one.rgb) < AA)
        .map((one) => `${named(combo)} on ${one.label} = ${ratio(amber, one.rgb).toFixed(3)}`);
    });
    expect(dim).toEqual([]);
  });

  it.each(COMBOS)("tells the edge of Plan from Do's in $look/$tone/$theme", (combo) => {
    const read = resolver(combo);
    const [edge, urgent] = ["high-edge", "urgent"].map((name) => only(read(`--tisty-${name}`)).rgb);
    expect(ratio(edge, urgent)).toBeGreaterThanOrEqual(1.35);
    for (const one of groundsOf(combo).filter(({ kind }) => ["sheet", "desk"].includes(kind)))
      expect(ratio(edge, one.rgb), one.label).toBeGreaterThanOrEqual(3);
  });

  it("gives Symmetry sides of its own in every tone", () => {
    for (const tone of TONES)
      for (const theme of ["light", "dark"] as const) {
        const [symmetry, harmony] = ["symmetry", "harmony"].map((look) =>
          resolver({ look, tone, theme })("--look-sides"),
        );
        expect(symmetry, `${tone}/${theme}`).not.toBe(harmony);
      }
  });

  it.each(["urgent", "high"])("%s clears AA on desk, sheet, panel and block", (ink) => {
    expect(
      short(
        ink,
        (one) =>
          ["desk", "sheet", "panel", "block"].includes(one.kind) &&
          !one.label.endsWith("+accent-soft"),
      ),
    ).toEqual([]);
  });

  it.each(COMBOS)("keeps high apart from urgent in $look/$tone/$theme", (combo) => {
    const read = resolver(combo);
    const [high, urgent] = ["high", "urgent"].map((name) => only(read(`--tisty-${name}`)).rgb);
    expect(ratio(high, urgent)).toBeGreaterThanOrEqual(1.35);
  });

  it.each(COMBOS)("keeps the three greys apart in $look/$tone/$theme", (combo) => {
    const read = resolver(combo);
    const [ink, soft, faint] = ["ink", "soft", "faint"].map(
      (name) => only(read(`--tisty-${name}`)).rgb,
    );
    expect(ratio(ink, soft)).toBeGreaterThanOrEqual(1.35);
    expect(ratio(soft, faint)).toBeGreaterThanOrEqual(1.2);
  });
});

describe("how looks.css declares its colours", () => {
  const own = rulesOf(looksCss);
  const palette = [
    ...new Set(
      own.flatMap((rule) =>
        rule.declared.map(([name]) => name).filter((name) => name.startsWith("--tisty-own-")),
      ),
    ),
  ];

  it.each(COMBOS)("gives $look/$tone/$theme a whole palette of its own", (combo) => {
    const declared = winners(own, combo);
    expect(palette).toHaveLength(14);
    for (const name of palette) {
      const found = declared.get(name);
      expect(found, name).toBeDefined();
      if (name.startsWith("--tisty-own-accent")) continue;
      expect(found?.selector, name).toContain(`[data-tone="${combo.tone}"]`);
      if (combo.look === "serene") expect(found?.selector, name).toContain(`[data-look="serene"]`);
    }
  });

  it("never declares a plugin's token, which would beat the plugin's theme", () => {
    const taken = THEME_TOKENS.filter((token) =>
      new RegExp(`(^|[;{\\s])--tisty-${token}\\s*:`).test(looksCss),
    );
    expect(taken).toEqual([]);
  });

  it("drops its gradients under a plugin's theme", () => {
    const soft = own.filter((rule) =>
      rule.declared.some(
        ([name, value]) => name.startsWith("--look-") && value.includes("gradient("),
      ),
    );
    expect(soft.length).toBeGreaterThan(0);
    for (const rule of soft) expect(rule.selector).toContain(":not([data-plugin-theme])");
  });
});
