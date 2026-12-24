import assert from "node:assert/strict";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";
import { built, stepsOf } from "./plugins-rebuilt.mjs";

test("only plugins whose package.json has a build are rebuilt, in order", () => {
  const root = mkdtempSync(join(tmpdir(), "plugins-rebuilt-"));
  try {
    for (const [id, manifest] of [
      ["zeta", { scripts: { build: "node build.mjs" } }],
      ["alpha", { scripts: { build: "node build.mjs", check: "tsc -p ." } }],
      ["plain", { scripts: { test: "x" } }],
    ]) {
      mkdirSync(join(root, id));
      writeFileSync(join(root, id, "package.json"), JSON.stringify(manifest));
    }
    mkdirSync(join(root, "no-package"));
    assert.deepEqual(built(root), ["alpha", "zeta"]);
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
});

test("a missing plugins folder rebuilds nothing", () => {
  assert.deepEqual(built(join(tmpdir(), "no-such-plugins-folder")), []);
});

test("a plugin on the template's base is checked once, and any other step by step", () => {
  const named = (scripts) => stepsOf(scripts).map((args) => args.slice(0, 2).join(" "));
  assert.deepEqual(named({ check: "node sdk/check.mjs --official", build: "x", test: "x" }), ["run check"]);
  assert.deepEqual(named({ check: "tsc -p .", build: "x" }), ["ci --ignore-scripts", "run check", "run build"]);
  assert.deepEqual(named({ build: "x", test: "x" }), ["ci --ignore-scripts", "run build", "test"]);
});
