import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import type { Look } from "tisty-api";
import { describe, expect, it } from "vitest";
import { KINDS, markup } from "../src/files";
import { adopt, fill, t } from "../src/locales";
import { wear } from "../src/look";
import en from "../src/words/en.json";
import es from "../src/words/es.json";
import fr from "../src/words/fr.json";

const SRC = join(import.meta.dirname, "../src");
const sources = readdirSync(SRC, { recursive: true, encoding: "utf8" })
  .filter((file) => /\.tsx?$/.test(file))
  .map((file) => readFileSync(join(SRC, file), "utf8"));

describe("the words the view says", () => {
  it("are the same ones in every language, each with its holes", () => {
    const holes = (said: string) => (said.match(/\{\{\w+\}\}/g) ?? []).sort();
    for (const other of [es, fr] as Record<string, string>[]) {
      expect(Object.keys(other).sort()).toEqual(Object.keys(en).sort());
      for (const [key, said] of Object.entries(en))
        expect(holes(other[key]), key).toEqual(holes(said));
    }
  });

  it("name every word the code asks for, and every kind of file", () => {
    const asked = sources.flatMap((code) =>
      [...code.matchAll(/\b(?:t|fill)\(\s*"(\w+)"/g)].map(([, key]) => key),
    );
    expect(asked.length).toBeGreaterThan(20);
    expect([...asked, ...Object.values(KINDS)].filter((key) => !(key in en))).toEqual([]);
  });

  it("follow the language Tisty speaks, and fall back to English", () => {
    adopt("es-CL");
    expect(t("brainstyFailed")).toBe(es.brainstyFailed);
    adopt("de");
    expect(t("brainstyFailed")).toBe(en.brainstyFailed);
    expect(fill("brainstyCounted", "3", "4")).toContain("3");
  });
});

describe("what the view wears", () => {
  it("has a drawing for every glyph the code names", () => {
    const named = sources.flatMap((code) =>
      [...code.matchAll(/<Glyph[^>]*?name="([\w-]+)"/g)].map(([, name]) => name),
    );
    expect(named.length).toBeGreaterThan(0);
    expect(named.filter((name) => !markup(name))).toEqual([]);
  });

  it("puts Tisty's colours on its root, and says whether they are dark", () => {
    const root = document.createElement("html");
    const look = {
      theme: { bg: "#101010" },
      hues: { teal: "#0a8" },
      urgent: "#c00",
      lift: "none",
      dark: true,
      language: "en",
    } as unknown as Look;

    wear(look, root);

    expect(root.dataset.theme).toBe("dark");
    expect(root.style.colorScheme).toBe("dark");
    expect(root.style.getPropertyValue("--tisty-bg")).toBe("#101010");
    expect(root.style.getPropertyValue("--tisty-hue-teal")).toBe("#0a8");
    expect(root.style.getPropertyValue("--tisty-urgent")).toBe("#c00");
  });
});
