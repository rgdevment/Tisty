import { readdirSync, readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { describe, expect, it } from "vitest";

const src = join(dirname(fileURLToPath(import.meta.url)), "..", "src");
const files = readdirSync(src).filter((name) => name.endsWith(".ts"));

const code = (name: string): string =>
  readFileSync(join(src, name), "utf8").replace(/\/\*[\s\S]*?\*\/|\/\/.*/g, "");

const declared = new Map(
  files.flatMap((name) =>
    code(name)
      .split(/^(?=export (?:interface|type) \w)/m)
      .flatMap((text) => {
        const named = /^export (?:interface|type) (\w+)/.exec(text)?.[1];
        return named ? [[named, text] as const] : [];
      }),
  ),
);

// Where a plugin starts from: what it calls and answers, its two files and what its pages are sent.
const STARTS =
  /(?:Methods|Changed|Args|Answer|Data)$|^(?:PluginManifest|PluginLocale|TistyCall|Hello|Look|Refusal|BlockDecided|BlockPicture)$/;

describe("the public API", () => {
  it("carries no value a plugin could run, only types", async () => {
    expect(Object.keys(await import("../src/index"))).toEqual([]);
  });

  it("lists what a manifest may say of how a page opens as Tisty reads it", () => {
    const at = join(src, "..", "contract", "openrpc.json");
    const { words } = JSON.parse(readFileSync(at, "utf8"))["x-tisty-manifest"];
    for (const [type, kind] of [
      ["ViewHeader", "viewHeaders"],
      ["ViewOpening", "viewOpenings"],
      ["AheadMethod", "viewAhead"],
      ["CardAheadMethod", "cardAhead"],
    ]) {
      const said = [...(declared.get(type) ?? "").matchAll(/"([^"]+)"/g)].map(([, one]) => one);
      expect(said.sort(), type).toEqual([...words[kind]].sort());
    }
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

    expect([...declared.keys()].filter((one) => !reached.has(one)).sort()).toEqual([]);
  });

  it("writes its names in one style", () => {
    const all = files.map(code).join("\n");
    expect(all.match(/\b\w*[A-Za-z0-9]_[A-Za-z0-9]\w*/g) ?? []).toEqual([]);
    expect(all.match(/"[a-z]+[A-Z]\w*"/g) ?? []).toEqual([]);
  });

  it("declares each name once", () => {
    const names = files.flatMap((name) =>
      [...code(name).matchAll(/^export (?:interface|type) (\w+)/gm)].map(([, one]) => one),
    );
    expect(names.filter((one, at) => names.indexOf(one) !== at)).toEqual([]);
  });

  it("names every file in its index", () => {
    const index = readFileSync(join(src, "index.ts"), "utf8");
    for (const name of files.filter((one) => one !== "index.ts")) {
      expect(index).toContain(`export type * from "./${name.replace(/\.ts$/, "")}";`);
    }
  });
});
