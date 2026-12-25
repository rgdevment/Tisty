import assert from "node:assert/strict";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";
import { readFileSync } from "node:fs";
import { amissIn, importsIn, LICENCES, sourcesOf, unsaid } from "../../templates/plugin/sdk/deps.mjs";
import { amiss } from "./plugin-deps.mjs";

const manifest = (extra = {}) => ({
  name: "tisty-plugin-demo",
  dependencies: { sigma: "4.0.6" },
  devDependencies: { "tisty-api": "file:../../packages/tisty-api", vite: "8.4.1" },
  ...extra,
});

const lock = (packages = {}) => ({
  packages: {
    "": {},
    "node_modules/sigma": { version: "4.0.6", license: "MIT" },
    "node_modules/vite": { version: "8.4.1", license: "MIT", dev: true, hasInstallScript: true },
    "node_modules/tisty-api": { link: true },
    ...packages,
  },
});

const fine = [["demo/src/index.ts", `import Sigma from "sigma";\nimport type { Network } from "tisty-api";\nimport { call } from "./bridge";`]];

test("imports are read from static, re-exported, dynamic and bare forms", () => {
  assert.deepEqual(
    importsIn(`import a from "x";\nexport * from "./y";\nconst z = await import("z");\nimport "w/style.css";`),
    ["x", "./y", "z", "w/style.css"],
  );
});

test("a plugin that names everything it takes passes", () => {
  assert.deepEqual(amissIn("demo", manifest(), lock(), fine), []);
});

test("an install script in package.json is refused", () => {
  for (const step of ["preinstall", "install", "postinstall", "prepare"]) {
    const wrong = amissIn("demo", manifest({ scripts: { [step]: "node x.js" } }), lock(), fine);
    assert.equal(wrong.length, 1, step);
  }
});

test("a range instead of one exact version is refused", () => {
  for (const range of ["^4.0.6", "~4.0.6", "*", "latest", ">=4"]) {
    const wrong = amissIn("demo", manifest({ dependencies: { sigma: range } }), lock(), fine);
    assert.equal(wrong.length, 1, range);
  }
});

test("a plugin without a lockfile is refused", () => {
  assert.equal(amissIn("demo", manifest(), null, fine).length, 1);
});

test("a bundled package with an install script or a licence that does not fit the AGPL is refused", () => {
  assert.equal(amissIn("demo", manifest(), lock({ "node_modules/bad": { license: "MIT", hasInstallScript: true } }), fine).length, 1);
  for (const licence of ["GPL-2.0-only", "SSPL-1.0", "UNLICENSED", undefined]) {
    const wrong = amissIn("demo", manifest(), lock({ "node_modules/bad": { license: licence } }), fine);
    assert.equal(wrong.length, 1, String(licence));
  }
});

test("a build tool is not bundled, so its install script and licence are not asked about", () => {
  const tools = lock({ "node_modules/fsevents": { license: "Proprietary", dev: true, hasInstallScript: true } });
  assert.deepEqual(amissIn("demo", manifest(), tools, fine), []);
});

test("an import its package.json does not name is refused, scoped or not", () => {
  for (const from of ["graphology", "@scope/thing", "@scope/thing/deep", "sigmas"]) {
    const wrong = amissIn("demo", manifest(), lock(), [["demo/src/index.ts", `import x from "${from}";`]]);
    assert.equal(wrong.length, 1, from);
  }
  assert.deepEqual(amissIn("demo", manifest(), lock(), [["demo/src/index.ts", `import x from "sigma/rendering";`]]), []);
});

test("Tisty's own package is let in, whole or by one of its parts, and one that only sounds like it is not", () => {
  const from = (one) => amissIn("demo", manifest(), lock(), [["demo/src/index.ts", `import { a } from "${one}";`]]).length;
  assert.deepEqual(["tisty-api", "tisty-api/patience", "tisty-apis", "tisty-api-types"].map(from), [0, 0, 1, 1]);
});

test("a relative import that climbs out of the plugin's own folder is refused", () => {
  for (const from of ["../../app/src/core", "../../../packages/tisty-api/src/x", "../../other/src/a"]) {
    const wrong = amissIn("demo", manifest(), lock(), [["demo/src/index.ts", `import x from "${from}";`]]);
    assert.equal(wrong.length, 1, from);
  }
  assert.deepEqual(amissIn("demo", manifest(), lock(), [["demo/src/deep/a.ts", `import x from "../b";`]]), []);
});

test("only folders with a package.json are checked", () => {
  const root = mkdtempSync(join(tmpdir(), "plugin-deps-"));
  try {
    mkdirSync(join(root, "plain"));
    writeFileSync(join(root, "plain", "manifest.json"), "{}");
    mkdirSync(join(root, "coded", "src"), { recursive: true });
    writeFileSync(join(root, "coded", "package.json"), JSON.stringify(manifest()));
    writeFileSync(join(root, "coded", "src", "index.ts"), `import x from "left-pad";`);
    assert.deepEqual(amiss(root), [
      "coded: has no package-lock.json",
      "coded: coded/src/index.ts imports left-pad, which package.json does not name",
    ]);
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
});

test("a build tool named only in devDependencies cannot be imported by the bundled source", () => {
  const wrong = amissIn("demo", manifest(), lock(), [["demo/src/index.ts", `import { defineConfig } from "vite";`]]);
  assert.equal(wrong.length, 1);
});

test("a multi-line import is read through to its source", () => {
  assert.deepEqual(importsIn(`import {\n  a,\n  b,\n} from "multi";`), ["multi"]);
});

test("a root with no folder yet checks nothing", () => {
  assert.deepEqual(amiss(join(tmpdir(), "plugin-deps-not-there")), []);
});

const rustList = (name) => {
  const text = readFileSync(new URL("../../crates/tisty-plugin/src/license.rs", import.meta.url), "utf8");
  const body = text.match(new RegExp(`const ${name}: &\\[&str\\] = &\\[([^\\]]*)\\]`))[1];
  return [...body.matchAll(/"([^"]+)"/g)].map(([, one]) => one);
};

test("the licences are the ones Rust lists, the six endings of the GNU three and the four that go with ART", () => {
  const listed = rustList("LICENSES");
  const gnu = rustList("GNU");
  assert.deepEqual(gnu, ["LGPL-3.0", "GPL-3.0", "AGPL-3.0"]);
  const endings = gnu.flatMap((one) => [`${one}-only`, `${one}-or-later`]);
  assert.equal(endings.length, 6);
  const withArt = rustList("WITH_ART").map((one) => `${one} AND LicenseRef-ART-1.0`);
  assert.equal(withArt.length, 4);
  assert.deepEqual([...LICENCES].sort(), [...listed, ...endings, ...withArt].sort());
  for (const refused of ["0BSD", "Zlib", "Unlicense", "CC0-1.0", "GPL-2.0-only", "MIT-only", "GPL-3.0 AND LicenseRef-ART-1.0"]) {
    assert.equal(LICENCES.has(refused), false, refused);
  }
});

const plugin = (extra = {}) => ({ permissions: [{ id: "mcp.guide" }], bundles: [], ...extra });
const sealed = (packages = {}) => ({ packages: { "": {}, ...packages } });

test("a guide is asked for with mcp.guide and the other way round", () => {
  assert.deepEqual(unsaid("demo", plugin(), ["manifest.json", "guide.md"], sealed()), []);
  assert.equal(unsaid("demo", plugin(), ["manifest.json"], sealed()).length, 1);
  assert.equal(unsaid("demo", plugin({ permissions: [] }), ["manifest.json", "guide.md"], sealed()).length, 1);
  assert.deepEqual(unsaid("demo", plugin({ permissions: [] }), ["manifest.json"], sealed()), []);
});

test("a guide in one language alone is not the base guide", () => {
  const wrong = unsaid("demo", plugin(), ["manifest.json", "guide.en.md"], sealed());
  assert.equal(wrong.length, 1);
  assert.match(wrong[0], /no guide\.md/);
  assert.deepEqual(unsaid("demo", plugin(), ["manifest.json", "guide.md", "guide.en.md"], sealed()), []);
  assert.equal(unsaid("demo", plugin({ permissions: [] }), ["guide.en.md"], sealed()).length, 1);
});

const bundled = (extra = {}) => ({ version: "4.0.6", license: "MIT", ...extra });
const files = ["manifest.json", "guide.md"];

test("a bundled package the manifest does not declare is refused", () => {
  const wrong = unsaid("demo", plugin(), files, sealed({ "node_modules/sigma": bundled() }));
  assert.deepEqual(wrong, ["demo: bundles sigma 4.0.6 (MIT), which manifest.json does not declare"]);
});

test("a declared library the package does not bundle is refused", () => {
  const declared = plugin({ bundles: [{ name: "sigma", version: "4.0.6", license: "MIT" }] });
  assert.deepEqual(unsaid("demo", declared, files, sealed()), [
    "demo: declares sigma 4.0.6 (MIT), which it does not bundle",
  ]);
});

test("a declared library with another version or licence than the lockfile is refused twice over", () => {
  for (const said of [{ version: "4.0.7" }, { license: "ISC" }]) {
    const declared = plugin({ bundles: [{ name: "sigma", version: "4.0.6", license: "MIT", ...said }] });
    assert.equal(unsaid("demo", declared, files, sealed({ "node_modules/sigma": bundled() })).length, 2);
  }
});

test("a library declared as the lockfile has it passes, scoped or nested", () => {
  const declared = plugin({
    bundles: [
      { name: "sigma", version: "4.0.6", license: "MIT" },
      { name: "@scope/pack", version: "1.0.0", license: "ISC" },
    ],
  });
  const lockfile = sealed({
    "node_modules/sigma": bundled(),
    "node_modules/sigma/node_modules/@scope/pack": bundled({ version: "1.0.0", license: "ISC" }),
  });
  assert.deepEqual(unsaid("demo", declared, files, lockfile), []);
});

test("a library under an alias is named by its real package", () => {
  const lockfile = sealed({ "node_modules/my-sigma": { ...bundled(), name: "sigma" } });
  const under = (name) => plugin({ bundles: [{ name, version: bundled().version, license: bundled().license }] });
  assert.deepEqual(unsaid("demo", under("sigma"), files, lockfile), []);
  assert.equal(unsaid("demo", under("my-sigma"), files, lockfile).length, 2);
});

test("a build tool and a link are not what the plugin bundles", () => {
  const lockfile = sealed({
    "node_modules/vite": bundled({ dev: true }),
    "node_modules/tisty-api": { link: true },
  });
  assert.deepEqual(unsaid("demo", plugin(), files, lockfile), []);
});

test("a shared library named in uses may be imported without being in dependencies", () => {
  const source = [["demo/src/index.ts", `import mermaid from "mermaid";\nimport x from "other";`]];
  const wrong = amissIn("demo", manifest(), lock(), source, ["mermaid@11"]);
  assert.deepEqual(wrong, ["demo: demo/src/index.ts imports other, which package.json does not name"]);
  assert.equal(amissIn("demo", manifest(), lock(), [["demo/src/index.ts", `import m from "mermaid";`]]).length, 1);
  const scoped = [["demo/src/index.ts", `import m from "@scope/lib/deep";`]];
  assert.deepEqual(amissIn("demo", manifest(), lock(), scoped, ["@scope/lib@2"]), []);
});

test("a folder with only a manifest.json is checked for what it says of its package", () => {
  const root = mkdtempSync(join(tmpdir(), "plugin-deps-"));
  try {
    mkdirSync(join(root, "plain"));
    writeFileSync(join(root, "plain", "manifest.json"), JSON.stringify({ permissions: [{ id: "mcp.guide" }] }));
    assert.deepEqual(amiss(root), ["plain: asks for mcp.guide and has no guide.md"]);
    writeFileSync(join(root, "plain", "guide.md"), "# Guide");
    assert.deepEqual(amiss(root), []);
    writeFileSync(join(root, "plain", "manifest.json"), JSON.stringify({ bundles: [{ name: "x", version: "1.0.0", license: "MIT" }] }));
    assert.deepEqual(amiss(root), [
      "plain: has a guide and does not ask for mcp.guide",
      "plain: declares x 1.0.0 (MIT), which it does not bundle",
    ]);
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
});

test("the sources of a plugin are named under its own name, with forward slashes", () => {
  const root = mkdtempSync(join(tmpdir(), "plugin-deps-"));
  try {
    mkdirSync(join(root, "src", "deep"), { recursive: true });
    writeFileSync(join(root, "src", "index.ts"), "a");
    writeFileSync(join(root, "src", "deep", "more.tsx"), "b");
    writeFileSync(join(root, "src", "view.css"), "c");
    const found = sourcesOf(root, "demo").sort(([one], [other]) => one.localeCompare(other));
    assert.deepEqual(found, [
      ["demo/src/deep/more.tsx", "b"],
      ["demo/src/index.ts", "a"],
    ]);
    assert.deepEqual(sourcesOf(join(root, "nothing"), "demo"), []);
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
});
