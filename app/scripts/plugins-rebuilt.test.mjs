import assert from "node:assert/strict";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";
import { fileURLToPath } from "node:url";
import { built, CHECK, offTheBase } from "./plugins-rebuilt.mjs";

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

test("a plugin that carries the sdk has to be held by its check, and one that does not carry it is refused", () => {
  const root = mkdtempSync(join(tmpdir(), "plugins-based-"));
  try {
    for (const [id, check, carries] of [
      ["held", CHECK, true],
      ["round", "tsc -p .", true],
      ["warned", "node sdk/check.mjs", true],
      ["old", "tsc -p .", false],
    ]) {
      mkdirSync(join(root, id, carries ? "sdk" : "src"), { recursive: true });
      writeFileSync(join(root, id, "package.json"), JSON.stringify({ scripts: { build: "x", check } }));
    }
    assert.deepEqual(offTheBase(root), ["old", "round", "warned"]);
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
});

test("a missing plugins folder rebuilds nothing", () => {
  assert.deepEqual(built(join(tmpdir(), "no-such-plugins-folder")), []);
});

test("every official plugin is on the base", () => {
  const root = fileURLToPath(new URL("../../core-plugins/", import.meta.url));
  assert.deepEqual(built(root), ["agents", "brainsty", "diagrams", "diary", "ideas"]);
  assert.deepEqual(offTheBase(root), []);
});
