import assert from "node:assert/strict";
import { readdirSync, readFileSync, statSync } from "node:fs";
import { join } from "node:path";
import { describe, test } from "node:test";

const HERE = join(import.meta.dirname, "..", "..");
const PACKAGE = join(HERE, "package");
const LANGUAGES = ["en", "es", "fr"];
const KINDS: Record<string, string> = {
  mindmap: "diagramDiagramStartMindmap",
  schema: "diagramDiagramStartSchema",
  flowchart: "diagramDiagramStartFlow",
  classes: "diagramDiagramStartClasses",
  bars: "diagramDiagramStartBars",
  pie: "diagramDiagramStartPie",
  gantt: "diagramDiagramStartGantt",
  other: "diagramDiagramStartOther",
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

  test("is exactly what the lock file ships in production, by name and version", () => {
    assert.ok(shipped.length > 0);
    assert.deepEqual(
      manifest.bundles.map(({ name, version }: { name: string; version: string }) => ({
        name,
        version,
      })),
      shipped.map(({ name, version }) => ({ name, version })),
    );
  });

  test("names the licence each of them is under", () => {
    for (const one of shipped)
      if (one.license)
        assert.equal(
          manifest.bundles.find((bundled: { name: string }) => bundled.name === one.name)?.license,
          one.license,
        );
  });

  test("carries a notice for each of them", () => {
    const notices = readFileSync(join(PACKAGE, "NOTICES.txt"), "utf8");

    for (const { name, version } of manifest.bundles)
      assert.ok(notices.includes(`${name} ${version}\n`), name);
  });

  test("asks for the permission to bundle libraries, as required", () => {
    const asked = manifest.permissions.find(
      (one: { id: string }) => one.id === "libraries.bundled",
    );

    assert.equal(asked?.required, true);
  });
});

describe("what it takes from Tisty", () => {
  test("is the one Mermaid Tisty lends, at the address the drawing asks for", () => {
    assert.deepEqual(manifest.uses, ["mermaid@12"]);
    assert.ok(read("src", "api", "mermaid.ts").includes(`@uses/${manifest.uses[0]}/library.js`));
    assert.ok(!manifest.bundles.some((one: { name: string }) => one.name === "mermaid"));
  });

  test("claims the mermaid fence with a window, a picture and a page of its own", () => {
    assert.deepEqual(manifest.contributes.blocks, [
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
  test("is a mermaid diagram with one start for each kind the app starts with", () => {
    assert.equal(manifest.contributes.create.length, 1);
    assert.equal(creating.language, "mermaid");
    assert.deepEqual(
      starts.map((one) => one.id),
      Object.keys(KINDS),
    );
  });

  for (const language of LANGUAGES) {
    test(`starts, in ${language}, with what the app starts with`, () => {
      const studio = json("src", "words", "studio", `${language}.json`);
      for (const { id, source } of starts)
        assert.equal(read(siblingOf(source, language)), studio[KINDS[id]], id);
    });

    test(`titles itself, its folder and every start in ${language}`, () => {
      const said = json("locales", `${language}.json`).create[creating.id];

      assert.ok(said.title);
      assert.ok(said.folder);
      assert.deepEqual(
        Object.keys(said.starts),
        starts.map((one) => one.id),
      );
      for (const title of Object.values(said.starts)) assert.ok(title);
    });
  }

  test("is titled in English as the manifest says", () => {
    const said = json("locales", "en.json").create[creating.id];

    assert.equal(said.title, creating.title);
    assert.equal(said.folder, creating.folder.title);
    assert.deepEqual(said.starts, Object.fromEntries(starts.map((one) => [one.id, one.title])));
  });

  test("travels in the package with each start in every language", () => {
    for (const { source } of starts)
      for (const language of LANGUAGES) {
        const name = siblingOf(source, language);

        assert.ok(readFileSync(join(PACKAGE, name)).equals(readFileSync(join(HERE, name))), name);
      }
  });
});

describe("its words", () => {
  for (const language of LANGUAGES)
    test(`name the plugin and the block it draws in ${language}`, () => {
      const said = json("locales", `${language}.json`);

      assert.ok(said.name);
      assert.ok(said.description);
      assert.ok(said.blocks.mermaid);
    });

  test("are the manifest's own in English", () => {
    const en = json("locales", "en.json");

    assert.equal(en.name, manifest.name);
    assert.equal(en.description, manifest.description);
    assert.equal(en.blocks.mermaid, manifest.contributes.blocks[0].title);
  });

  test("title the block differently in each language Tisty speaks", () => {
    const titles = LANGUAGES.map((language) => json("locales", `${language}.json`).blocks.mermaid);

    assert.equal(new Set(titles).size, LANGUAGES.length);
  });
});

describe("the words of its header", () => {
  const bars: { id: string; title: string; reason?: string }[] = manifest.contributes.bars;
  const reasoned = bars.filter((one) => one.reason);

  for (const language of LANGUAGES)
    test(`say every button and reason the manifest declares in ${language}`, () => {
      const said = json("locales", `${language}.json`);

      assert.deepEqual(
        Object.keys(said.bars),
        bars.map((one) => one.id),
      );
      assert.deepEqual(
        Object.keys(said.reasons),
        reasoned.map((one) => one.id),
      );
      for (const word of [...Object.values(said.bars), ...Object.values(said.reasons)])
        assert.ok(word);
      assert.ok(said.bars.save.includes("{document}"));
    });

  test("are the manifest's own in English", () => {
    const en = json("locales", "en.json");

    assert.deepEqual(en.bars, Object.fromEntries(bars.map((one) => [one.id, one.title])));
    assert.deepEqual(en.reasons, Object.fromEntries(reasoned.map((one) => [one.id, one.reason])));
  });
});

describe("the built package", () => {
  const files = filesOf(PACKAGE).map((name) => name.replaceAll("\\", "/"));

  test("holds the pages the manifest names, and what travels beside them", () => {
    const [block] = manifest.contributes.blocks;

    for (const name of [
      block.entry,
      block.window,
      block.picture,
      "manifest.json",
      "LICENSE",
      "README.md",
    ])
      assert.ok(files.includes(name), name);
    for (const language of LANGUAGES) assert.ok(files.includes(`locales/${language}.json`));
  });

  test("keeps the files its plugin keeps, byte for byte", () => {
    for (const name of [
      "manifest.json",
      "LICENSE",
      "README.md",
      ...LANGUAGES.map((one) => `locales/${one}.json`),
    ])
      assert.ok(readFileSync(join(PACKAGE, name)).equals(readFileSync(join(HERE, name))), name);
  });

  test("carries no Mermaid of its own, only the address of the one Tisty lends", () => {
    for (const name of files.filter((one) => one.endsWith(".js"))) {
      const code = readFileSync(join(PACKAGE, name), "utf8");

      assert.doesNotMatch(code, /mermaidAPI|@mermaid-js|dagre-d3|mermaid\.core|Mermaid\.js/, name);
      assert.ok(statSync(join(PACKAGE, name)).size < 1 << 20, name);
    }
    assert.deepEqual(
      files.filter((one) => /mermaid/i.test(one)),
      [],
    );
  });

  test("holds no seal, since a person signs one later", () => {
    assert.ok(!files.includes("review.json"));
    assert.ok(!files.includes("listing.json"));
  });

  test("is within the caps of an archive", () => {
    const sizes = files.map((name) => statSync(join(PACKAGE, name)).size);

    assert.ok(files.length <= MOST_FILES);
    assert.ok(Math.max(...sizes) <= MOST_FILE_BYTES);
    assert.ok(sizes.reduce((sum, one) => sum + one, 0) <= MOST_TOTAL_BYTES);
  });
});
