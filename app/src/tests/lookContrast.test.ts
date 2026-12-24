import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { render, screen } from "@testing-library/react";
import { createElement, type ReactElement } from "react";
import { describe, expect, it, vi } from "vitest";
import { lookNow, THEME_TOKENS } from "../plugins/look";
import Axis from "../ui/Axis";
import { Loss } from "../ui/Banners";
import Only from "../ui/Only";
import SettingsNav from "../ui/SettingsNav";
import SideEdge from "../ui/SideEdge";
import { LOOKS, TONES } from "../windowLook";
import { above } from "./above";
import { owned } from "./theme";

vi.mock("@tauri-apps/api/core", () => ({ invoke: () => Promise.resolve(null) }));
vi.mock("@tauri-apps/api/window", () => ({ getCurrentWindow: () => ({}) }));

type Rgb = [number, number, number];
type Colour = { rgb: Rgb; alpha: number };
type Combo = { look: string; tone?: string; theme: "light" | "dark" };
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
    const worn = (combo as Record<string, string | undefined>)[name];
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

const TOKEN_FILES = [
  above("packages/tisty-sheet/src/tokens.css"),
  resolve(process.cwd(), "src/index.css"),
];
const rulesIn = (files: string[]) =>
  rulesOf(owned(files.map((file) => readFileSync(file, "utf8")).join("\n")));
const rules = rulesIn([...TOKEN_FILES, resolve(process.cwd(), "src/looks.css")]);
const bare = rulesIn(TOKEN_FILES);

const resolver = (combo: Combo, from = rules) => {
  const declared = winners(from, combo);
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

const THEMES = ["light", "dark"] as const;
const TONED: Combo[] = LOOKS.filter((look) => look !== "classic").flatMap((look) =>
  TONES.flatMap((tone) => THEMES.map((theme) => ({ look, tone, theme }))),
);
const CLASSIC: Combo[] = THEMES.map((theme) => ({ look: "classic", theme }));
const COMBOS: Combo[] = [...TONED, ...CLASSIC];

const named = (combo: Combo) => [combo.look, combo.tone, combo.theme].filter(Boolean).join("/");

const hexOf = (rgb: Rgb) =>
  `#${rgb.map((c) => Math.round(c).toString(16).padStart(2, "0")).join("")}`;

const short = (ink: string, on: (ground: Ground) => boolean): string[] =>
  TONED.flatMap((combo) => {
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
  it("covers the twenty combinations with real grounds", () => {
    expect(TONED).toHaveLength(18);
    expect(COMBOS).toHaveLength(20);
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
    const dim = TONED.flatMap((combo) => {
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

  // 1.60's own greys, left as they were: every place Classic falls short of AA, and by how much.
  const CLASSIC_MISSES = [
    "light faint on desk+active 4.25",
    "light faint on desk+accent-soft 4.33",
    "light accent on desk+active 4.19",
    "light accent on desk+accent-soft 4.27",
    "light urgent on desk+active 4.21",
    "light urgent on desk+accent-soft 4.30",
    "light amber on desk 4.36",
    "light amber on desk+active 3.82",
    "light amber on desk+accent-soft 3.90",
    "light amber on bg+active 4.44",
    "light amber on panel+active 4.29",
    "light amber on panel+accent-soft 4.37",
    "light amber on sheet+active 4.44",
    "light amber on rail+active 4.11",
    "light amber on rail+accent-soft 4.19",
    "dark faint on sheet+active 4.40",
    "dark accent on sheet+active 4.32",
    "dark urgent on sheet+active 4.34",
  ];

  it("misses AA in Classic only where 1.60 already did", () => {
    const misses = CLASSIC.flatMap((combo) => {
      const read = resolver(combo);
      const inks = ["soft", "faint", "accent", "urgent", "high", "amber"];
      return inks.flatMap((ink) => {
        const colour = only(read(ink === "amber" ? "--look-amber" : `--tisty-${ink}`)).rgb;
        return groundsOf(combo)
          .filter((one) => !/^(ground|sides|block)/.test(one.label))
          .filter((one) => ratio(colour, one.rgb) < AA)
          .map(
            (one) => `${combo.theme} ${ink} on ${one.label} ${ratio(colour, one.rgb).toFixed(2)}`,
          );
      });
    });
    expect(misses).toEqual(CLASSIC_MISSES);
  });

  it("paints Classic's ground, sides and blocks with grounds measured above", () => {
    for (const combo of CLASSIC) {
      const grounds = groundsOf(combo);
      const plain = grounds.filter((one) => !/^(ground|sides|block)/.test(one.label));
      const measured = new Set(plain.map((one) => hexOf(one.rgb)));
      for (const one of grounds) expect(measured, one.label).toContain(hexOf(one.rgb));
    }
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

  it.each(COMBOS)(
    "tells a plugin its shade, its block and its ink on the accent in $look/$tone/$theme",
    (combo) => {
      const read = resolver(combo);
      const root = document.createElement("div");
      root.dataset.theme = combo.theme;
      for (const name of [
        ...THEME_TOKENS.map((one) => `--tisty-${one}`),
        "--look-shade",
        "--look-block",
      ])
        root.style.setProperty(name, read(name));
      document.body.append(root);
      const look = lookNow(root);
      root.remove();

      expect(look.shade).toMatch(/^(inset )?0 [\d.]+(px)? .*rgb\(|^0 0 0 1px (#|rgb\()/);
      expect(look.shade).not.toContain("var(");
      expect(coloursIn(look.block)).toHaveLength(1);
      expect(ratio(only(look.onAccent).rgb, only(look.theme.accent).rgb)).toBeGreaterThanOrEqual(
        AA,
      );
      const ink = only(look.theme.ink).rgb;
      for (const one of groundsOf(combo).filter(({ label }) => label.startsWith("block")))
        expect(ratio(ink, one.rgb), one.label).toBeGreaterThanOrEqual(AA);
    },
  );

  it.each(COMBOS)("keeps the three greys apart in $look/$tone/$theme", (combo) => {
    const read = resolver(combo);
    const [ink, soft, faint] = ["ink", "soft", "faint"].map(
      (name) => only(read(`--tisty-${name}`)).rgb,
    );
    expect(ratio(ink, soft)).toBeGreaterThanOrEqual(1.35);
    expect(ratio(soft, faint)).toBeGreaterThanOrEqual(1.2);
  });
});

describe("Classic, which wears the tokens as they are", () => {
  const own = rulesOf(looksCss);
  const names = [
    ...new Set(
      own.flatMap((rule) =>
        rule.declared
          .map(([name]) => name)
          .filter((name) => /^--tisty-(own-|urgent$|high)/.test(name))
          .map((name) => name.replace("-own-", "-")),
      ),
    ),
  ];

  it.each(CLASSIC)("resolves every colour a tone sets as the tokens do, in $theme", (combo) => {
    const worn = resolver(combo);
    const tokens = resolver(combo, bare);
    expect(names).toHaveLength(17);
    for (const name of names) expect(worn(name), name).toBe(tokens(name));
    expect(worn("--look-amber")).toBe(tokens("--tisty-hue-amber"));
  });

  it.each(CLASSIC)("is reached by no rule of a tone, in $theme", (combo) => {
    const toned = own.filter((rule) => rule.selector.includes("data-tone"));
    expect(toned.length).toBeGreaterThan(0);
    expect(toned.filter((rule) => matches(rule.selector, combo))).toEqual([]);
  });

  it("frames the page on screen only, so print has no frame", () => {
    const pane = '[data-look="classic"] [data-shell]:not([data-focused]) > [data-pane]';
    const css = looksCss.replace(/\r\n/g, "\n");
    const onScreen = /@media screen \{\n([\s\S]*?)\n\}\n/.exec(css)?.[1] ?? "";
    expect(onScreen).toContain(pane);
    expect(css.replace(onScreen, "")).not.toContain(pane);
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

  it.each(TONED)("gives $look/$tone/$theme a whole palette of its own", (combo) => {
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

const SIDE = 304;

const across = (expression: string, gap: number): number =>
  (
    expression
      .replace(/_/g, " ")
      .replace(/var\(--tisty-side-live,\s*var\(--tisty-side(, 0px)?\)\)/g, String(SIDE))
      .replace(/var\(--look-gap(, 0px)?\)/g, String(gap))
      .match(/[+-]?\s*\b\d+/g) ?? []
  ).reduce((sum, term) => sum + Number(term.replace(/\s/g, "")), 0);

const drawn = <T>(element: ReactElement, read: () => T): T => {
  const { unmount } = render(element);
  const found = read();
  unmount();
  return found;
};

describe("what stands beside the sides makes room for their panel", () => {
  const app = readFileSync(resolve(process.cwd(), "src/App.tsx"), "utf8");
  const column = /\[grid-template-columns:(calc\(.+?\))_minmax/.exec(app)?.[1] ?? "";
  const margin = /\[data-look="serene"\] \[data-shell\] > aside \{\s*margin: ([^;]+);/.exec(
    looksCss,
  )?.[1];

  it.each(COMBOS)("by the panel's own margin in $look/$tone/$theme", (combo) => {
    const read = resolver(combo);
    const left = margin?.split(/\s+/).pop() ?? "";
    const kept =
      combo.look === "serene"
        ? parseFloat(left.replace(/var\((--[\w-]+)\)/, (_: string, name: string) => read(name)))
        : 0;
    const gap = parseFloat(read("--look-gap"));
    const edge = drawn(
      createElement(SideEdge, { width: SIDE, folded: false }),
      () => screen.getByRole("separator").style.left,
    );
    const notice = drawn(
      createElement(Loss, { said: "Not saved", onClose: () => {} }),
      () => (screen.getByRole("alert").parentElement as HTMLElement).style.left,
    );

    expect(across(column, gap) - SIDE).toBe(kept);
    expect(across(edge, gap) - SIDE + 1).toBe(kept);
    expect(across(notice, gap) - SIDE - 8).toBe(kept);
  });

  it("keeps the window's buttons in one place, folded or not", () => {
    const moved = [...looksCss.matchAll(/([^{}]*\[data-lights\][^{}]*)\{/g)].map((one) => one[1]);
    expect(moved.length).toBeGreaterThan(0);
    expect(moved.filter((selector) => selector.includes(":has("))).toEqual([]);
  });
});

describe("the small marks of a look", () => {
  it("raises Settings' search field above the sides in every light look", () => {
    const fill = drawn(
      createElement(SettingsNav, {
        tab: "summary",
        onTab: () => {},
        onBack: () => {},
        keeping: { finding: "", setFinding: () => {} } as never,
      }),
      () => /\bbg-([a-z]+)\b/.exec(screen.getByRole("searchbox").closest("label")?.className ?? ""),
    )?.[1];
    for (const combo of COMBOS.filter((one) => one.theme === "light")) {
      const read = resolver(combo);
      const field = lum(only(read(`--tisty-${fill}`)).rgb);
      const ground = coloursIn(read("--look-ground"))[0].rgb;
      for (const side of coloursIn(read("--look-sides")))
        expect(field, named(combo)).toBeGreaterThan(lum(over(side, ground)));
    }
  });

  it("draws no hairline under the chosen row", () => {
    const hairline = /([^{}/]*\[data-row\][^{}]*)::after\s*\{/.exec(looksCss)?.[1].trim() ?? "";
    const list = document.createElement("div");
    list.setAttribute("data-list", "");
    list.innerHTML = '<div data-row=""></div><div data-row="" class="bg-active"></div>';
    document.body.append(list);
    const [plain, chosen] = [...list.children].map((row) => row.matches(hairline));
    list.remove();

    expect(plain).toBe(true);
    expect(chosen).toBe(false);
  });

  it.each([
    ["grouping", createElement(Axis, { axis: "time", onChange: () => {} })],
    [
      "narrowing",
      createElement(Only, {
        lists: [{ id: "1", name: "Work" }],
        chosen: [],
        onChange: () => {},
      }),
    ],
  ])("draws the arrow of the %s button as readable as its word", (_, element) => {
    const { opacity, ink } = drawn(element, () => {
      const arrow = screen.getByText("▾");
      return {
        opacity: Number(/\bopacity-(\d+)\b/.exec(arrow.className)?.[1] ?? 100) / 100,
        ink: /\btext-(faint|soft|ink)\b/.exec(arrow.closest("button")?.className ?? "")?.[1],
      };
    });
    const dim = COMBOS.flatMap((combo) => {
      const read = resolver(combo);
      const colour = only(read(`--tisty-${ink}`)).rgb;
      return ["desk", "bg", "sheet", "panel"]
        .map((name) => only(read(`--tisty-${name}`)).rgb)
        .filter((ground) => ratio(over({ rgb: colour, alpha: opacity }, ground), ground) < AA)
        .map((ground) => `${named(combo)} on ${hexOf(ground)}`);
    });
    expect(dim).toEqual([]);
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

  it.each(TONED)(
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

  it.each(TONED)(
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

  it("never show under Classic", () => {
    const heads = [...sheet.matchAll(/^ *(:root\[data-material\][^{]*)\{/gm)].map(([, head]) =>
      head.trim(),
    );
    const root = document.documentElement;
    const dressed = (look: string, material: string) => {
      root.dataset.look = look;
      root.dataset.material = material;
      return heads.filter((head) => root.matches(head));
    };
    for (const material of ["mica", "vibrancy"]) {
      expect(dressed("classic", material)).toEqual([]);
      expect(dressed("harmony", material)).not.toEqual([]);
    }
    delete root.dataset.look;
    delete root.dataset.material;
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
