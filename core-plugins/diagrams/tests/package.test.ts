import { readdirSync, readFileSync, statSync } from "node:fs";
import { join } from "node:path";
import { describe, expect, it } from "vitest";
import { type Start, startOf } from "../../../packages/tisty-diagrams/src/starting";

const HERE = join(import.meta.dirname, "..");
const PACKAGE = join(HERE, "package");
const LANGUAGES = ["en", "es", "fr"];
const KINDS: Record<string, Start> = {
  mindmap: "mindmap",
  schema: "erDiagram",
  flowchart: "flowchart",
  classes: "classDiagram",
  bars: "bars",
  pie: "pie",
  gantt: "gantt",
  other: "other",
};

// What the archive of a plugin may hold, as Tisty's own limits say.
const MOST_FILES = 2_000;
const MOST_FILE_BYTES = 32 << 20;
const MOST_TOTAL_BYTES = 128 << 20;

const read = (...at: string[]) => readFileSync(join(HERE, ...at), "utf8");
const json = (...at: string[]) => JSON.parse(read(...at));
const manifest = json("manifest.json");
const [creating] = manifest.contributes.create;
const starts: { id: string; title: string; source: string }[] = creating.starts;
const siblingOf = (source: string, language: string) =>
  language === "en" ? source : source.replace(/\.mmd$/, `.${language}.mmd`);

const filesOf = (folder: string, within = ""): string[] =>
  readdirSync(join(folder, within), { withFileTypes: true }).flatMap((one) =>
    one.isDirectory() ? filesOf(folder, join(within, one.name)) : [join(within, one.name)],
  );

interface Entry {
  dev?: boolean;
  link?: boolean;
  version: string;
  license?: string;
}

describe("what the manifest bundles", () => {
  const shipped = Object.entries(json("package-lock.json").packages as Record<string, Entry>)
    .filter(([path, one]) => path && !one.dev && !one.link)
    .map(([path, one]) => ({
      name: path.replace(/^.*node_modules\//, ""),
      version: one.version,
      license: one.license,
    }))
    .sort((one, other) => (one.name < other.name ? -1 : 1));

  it("is exactly what the lock file ships in production, by name and version", () => {
    expect(shipped.length).toBeGreaterThan(0);
    expect(
      manifest.bundles.map(({ name, version }: { name: string; version: string }) => ({
        name,
        version,
      })),
    ).toEqual(shipped.map(({ name, version }) => ({ name, version })));
  });

  it("names the licence each of them is under", () => {
    for (const one of shipped)
      if (one.license)
        expect(
          manifest.bundles.find((bundled: { name: string }) => bundled.name === one.name)?.license,
        ).toBe(one.license);
  });

  it("carries a notice for each of them", () => {
    const notices = readFileSync(join(PACKAGE, "NOTICES.txt"), "utf8");

    for (const { name, version } of manifest.bundles)
      expect(notices, name).toContain(`${name} ${version}\n`);
  });

  it("asks for the permission to bundle libraries, as required", () => {
    const asked = manifest.permissions.find(
      (one: { id: string }) => one.id === "libraries.bundled",
    );

    expect(asked?.required).toBe(true);
  });
});

describe("what it takes from Tisty", () => {
  it("is the one Mermaid Tisty lends, at the address the drawing asks for", () => {
    expect(manifest.uses).toEqual(["mermaid@12"]);
    expect(read("src", "drawing.ts")).toContain(`@uses/${manifest.uses[0]}/library.js`);
    expect(manifest.bundles.map((one: { name: string }) => one.name)).not.toContain("mermaid");
  });

  it("claims the mermaid fence with a window, a picture and a page of its own", () => {
    expect(manifest.contributes.blocks).toEqual([
      {
        language: "mermaid",
        title: "Diagram",
        entry: "block.html",
        window: "window.html",
        picture: "picture.html",
      },
    ]);
  });
});

describe("what it creates", () => {
  it("is a mermaid diagram with one start for each kind the app starts with", () => {
    expect(manifest.contributes.create).toHaveLength(1);
    expect(creating.language).toBe("mermaid");
    expect(starts.map((one) => one.id)).toEqual(Object.keys(KINDS));
  });

  it.each(LANGUAGES)("starts, in %s, with what the app starts with", (language) => {
    for (const { id, source } of starts)
      expect(read(siblingOf(source, language)), id).toBe(startOf(KINDS[id], language));
  });

  it.each(LANGUAGES)("titles itself, its folder and every start in %s", (language) => {
    const said = json("locales", `${language}.json`).create[creating.id];

    expect(said.title).toBeTruthy();
    expect(said.folder).toBeTruthy();
    expect(Object.keys(said.starts)).toEqual(starts.map((one) => one.id));
    for (const title of Object.values(said.starts)) expect(title).toBeTruthy();
  });

  it("is titled in English as the manifest says", () => {
    const said = json("locales", "en.json").create[creating.id];

    expect(said.title).toBe(creating.title);
    expect(said.folder).toBe(creating.folder.title);
    expect(said.starts).toEqual(Object.fromEntries(starts.map((one) => [one.id, one.title])));
  });

  it("travels in the package with each start in every language", () => {
    for (const { source } of starts)
      for (const language of LANGUAGES) {
        const name = siblingOf(source, language);

        expect(readFileSync(join(PACKAGE, name)).equals(readFileSync(join(HERE, name))), name).toBe(
          true,
        );
      }
  });
});

describe("its words", () => {
  it.each(LANGUAGES)("name the plugin and the block it draws in %s", (language) => {
    const said = json("locales", `${language}.json`);

    expect(said.name).toBeTruthy();
    expect(said.description).toBeTruthy();
    expect(said.blocks.mermaid).toBeTruthy();
  });

  it("are the manifest's own in English", () => {
    const en = json("locales", "en.json");

    expect(en.name).toBe(manifest.name);
    expect(en.description).toBe(manifest.description);
    expect(en.blocks.mermaid).toBe(manifest.contributes.blocks[0].title);
  });

  it("title the block differently in each language Tisty speaks", () => {
    const titles = LANGUAGES.map((language) => json("locales", `${language}.json`).blocks.mermaid);

    expect(new Set(titles).size).toBe(LANGUAGES.length);
  });
});

describe("the words of its header", () => {
  const bars: { id: string; title: string; reason?: string }[] = manifest.contributes.bars;
  const reasoned = bars.filter((one) => one.reason);

  it.each(LANGUAGES)("say every button and reason the manifest declares in %s", (language) => {
    const said = json("locales", `${language}.json`);

    expect(Object.keys(said.bars)).toEqual(bars.map((one) => one.id));
    expect(Object.keys(said.reasons)).toEqual(reasoned.map((one) => one.id));
    for (const word of [...Object.values(said.bars), ...Object.values(said.reasons)])
      expect(word).toBeTruthy();
    expect(said.bars.save).toContain("{document}");
  });

  it("are the manifest's own in English", () => {
    const en = json("locales", "en.json");

    expect(en.bars).toEqual(Object.fromEntries(bars.map((one) => [one.id, one.title])));
    expect(en.reasons).toEqual(Object.fromEntries(reasoned.map((one) => [one.id, one.reason])));
  });
});

describe("the built package", () => {
  const files = filesOf(PACKAGE).map((name) => name.replaceAll("\\", "/"));

  it("holds the pages the manifest names, and what travels beside them", () => {
    const [block] = manifest.contributes.blocks;

    for (const name of [
      block.entry,
      block.window,
      block.picture,
      "manifest.json",
      "LICENSE",
      "README.md",
    ])
      expect(files, name).toContain(name);
    for (const language of LANGUAGES) expect(files).toContain(`locales/${language}.json`);
  });

  it("keeps the files its plugin keeps, byte for byte", () => {
    for (const name of [
      "manifest.json",
      "LICENSE",
      "README.md",
      ...LANGUAGES.map((one) => `locales/${one}.json`),
    ])
      expect(readFileSync(join(PACKAGE, name)).equals(readFileSync(join(HERE, name))), name).toBe(
        true,
      );
  });

  it("carries no Mermaid of its own, only the address of the one Tisty lends", () => {
    for (const name of files.filter((one) => one.endsWith(".js"))) {
      const code = readFileSync(join(PACKAGE, name), "utf8");

      expect(code, name).not.toMatch(/mermaidAPI|@mermaid-js|dagre-d3|mermaid\.core|Mermaid\.js/);
      expect(statSync(join(PACKAGE, name)).size, name).toBeLessThan(1 << 20);
    }
    expect(files.filter((one) => /mermaid/i.test(one))).toEqual([]);
  });

  it("holds no seal, since a person signs one later", () => {
    expect(files).not.toContain("review.json");
    expect(files).not.toContain("listing.json");
  });

  it("is within the caps of an archive", () => {
    const sizes = files.map((name) => statSync(join(PACKAGE, name)).size);

    expect(files.length).toBeLessThanOrEqual(MOST_FILES);
    expect(Math.max(...sizes)).toBeLessThanOrEqual(MOST_FILE_BYTES);
    expect(sizes.reduce((sum, one) => sum + one, 0)).toBeLessThanOrEqual(MOST_TOTAL_BYTES);
  });
});
