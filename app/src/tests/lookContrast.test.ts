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

describe("the sides over the system's material", () => {
  const sheet = readFileSync(resolve(process.cwd(), "src/material.css"), "utf8");
  const veilOf = (material: string) => {
    const said = sheet.match(
      new RegExp(`data-material="${material}"\\] \\{\\s*--veil: ([\\d.]+);`),
    );
    if (!said) throw new Error(`${material} has no veil`);
    return +said[1];
  };
  // What Windows itself paints for Mica where it cannot tint it, measured in a virtual machine.
  const MICA = { light: [243, 243, 243], dark: [32, 32, 32] } satisfies Record<string, Rgb>;
  // Apple bounds no material, so vibrancy answers for the darkest and the brightest there can be.
  const BLACK: Rgb = [0, 0, 0];
  const WHITE: Rgb = [255, 255, 255];

  const sidesOver = (combo: Combo, back: Rgb, veil: number): Ground[] => {
    const read = resolver(combo);
    const veiled = (one: Colour) => over({ ...one, alpha: veil }, back);
    const grounds = coloursIn(read("--look-ground")).filter((one) => one.alpha === 1);
    const laid = coloursIn(read("--look-sides")).flatMap((side) =>
      side.alpha === 1 ? [veiled(side)] : grounds.map((one) => over(side, veiled(one))),
    );
    const active = only(read("--tisty-active"));
    const soft = only(read("--tisty-accent-soft"));
    return laid.flatMap((rgb, i) => [
      { label: `sides#${i}`, kind: "sides", rgb },
      { label: `sides#${i}+active`, kind: "sides", rgb: over(active, rgb) },
      { label: `sides#${i}+accent-soft`, kind: "sides", rgb: over(soft, rgb) },
    ]);
  };

  const worst = (combo: Combo, ink: string, back: Rgb, veil: number) => {
    const colour = only(resolver(combo)(`--tisty-${ink}`)).rgb;
    return Math.min(...sidesOver(combo, back, veil).map((one) => ratio(colour, one.rgb)));
  };

  const INKS = ["soft", "faint", "accent", "urgent"];

  it.each(COMBOS)(
    "read at 4.5 over Mica in $look/$tone/$theme, near what they do solid",
    (combo) => {
      const veil = veilOf("mica");
      for (const ink of INKS) {
        const now = worst(combo, ink, MICA[combo.theme], veil);
        expect(now, ink).toBeGreaterThanOrEqual(AA);
        expect(now / worst(combo, ink, MICA[combo.theme], 1), ink).toBeGreaterThanOrEqual(0.97);
      }
    },
  );

  it.each(COMBOS)(
    "read at 4.5 over anything vibrancy lets through in $look/$tone/$theme",
    (combo) => {
      const veil = veilOf("vibrancy");
      for (const ink of INKS)
        for (const back of [BLACK, WHITE])
          expect(worst(combo, ink, back, veil), ink).toBeGreaterThanOrEqual(AA);
    },
  );

  it("keep the window's ground until the shell with the sides is drawn", () => {
    const bare = [...sheet.matchAll(/^ *& (#root[^{]*?) \{/gm)].map(([, head]) => head);
    expect(bare).toEqual(["#root:has(> [data-shell])", "#root:has(> [data-shell])::before"]);
  });

  it("stay opaque under a plugin's theme and in high contrast", () => {
    const heads = [...sheet.matchAll(/^ *(:root\[data-material\][^{]*)\{/gm)].map(
      ([, head]) => head,
    );
    expect(heads.length).toBeGreaterThan(0);
    for (const head of heads) expect(head).toContain(":not([data-plugin-theme])");
    expect(sheet).toContain("@media screen and (forced-colors: none)");
  });
});
