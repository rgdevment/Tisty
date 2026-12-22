import { readdirSync, readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { describe, expect, it } from "vitest";

const src = join(dirname(fileURLToPath(import.meta.url)), "..", "src");
const files = readdirSync(src).filter((name) => name.endsWith(".ts"));

const declared = new Map(
  files.flatMap((name) =>
    readFileSync(join(src, name), "utf8")
      .replace(/\/\*[\s\S]*?\*\/|\/\/.*/g, "")
      .split(/^(?=export (?:interface|type) \w)/m)
      .flatMap((text) => {
        const named = /^export (?:interface|type) (\w+)/.exec(text)?.[1];
        return named ? [[named, text] as const] : [];
      }),
  ),
);

// Where a plugin starts from: what it calls and answers, its two files and what its pages are sent.
const STARTS =
  /(?:Methods|Changed|Args|Asked|Answer|Data)$|^(?:PluginManifest|PluginLocale|Hello|Look|Refusal|BlockDecided|BlockPicture)$/;
// Still the window's, and here until the package takes its new name.
const LEAVING = ["Contributes", "OpenPlugin"];

describe("the public API", () => {
  it("carries no value a plugin could run, only types", async () => {
    expect(Object.keys(await import("../src/index"))).toEqual([]);
  });

  it("takes nothing but its own files", () => {
    for (const name of files) {
      const code = readFileSync(join(src, name), "utf8");
      const from = [...code.matchAll(/from\s+"([^"]+)"/g)].map(([, one]) => one);
      expect(
        from.filter((one) => !one.startsWith("./")),
        name,
      ).toEqual([]);
    }
  });

  it("holds only what a plugin gets to from its calls, its files or its pages", () => {
    const reached = new Set([...declared.keys()].filter((one) => STARTS.test(one)));
    for (const one of reached) {
      for (const [word] of (declared.get(one) ?? "").matchAll(/\w+/g)) {
        if (declared.has(word)) reached.add(word);
      }
    }

    expect([...declared.keys()].filter((one) => !reached.has(one)).sort()).toEqual(LEAVING);
  });

  it("names every file in its index", () => {
    const index = readFileSync(join(src, "index.ts"), "utf8");
    for (const name of files.filter((one) => one !== "index.ts")) {
      expect(index).toContain(`export type * from "./${name.replace(/\.ts$/, "")}";`);
    }
  });
});
