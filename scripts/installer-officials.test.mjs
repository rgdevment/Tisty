import assert from "node:assert/strict";
import { test } from "node:test";
import { readFileSync } from "node:fs";
import { fixed, judged, OFFICIALS, officialsIn } from "./installer-officials.mjs";

const read = (path) => readFileSync(new URL(`../${path}`, import.meta.url), "utf8");

test("the plugins of each path are found with / and \\ and $PLUGINSDIR is ignored", () => {
  const found = officialsIn([
    "plugins/brainsty/manifest.json",
    "plugins\\loose.json",
    "plugins\\brainsty\\deep\\view.js",
    "$PLUGINSDIR/System.dll",
    "resources/guide/en.md",
    "tisty.exe",
  ]);
  assert.deepEqual([...found.keys()], ["brainsty"]);
  assert.deepEqual(found.get("brainsty"), ["manifest.json", "deep/view.js"]);
});
const carrying = (ids) => ["tisty.exe", ...ids.map((id) => `plugins/${id}/manifest.json`)];

test("the officials are the five", () => {
  assert.deepEqual(OFFICIALS, ["agents", "brainsty", "diagrams", "diary", "ideas"]);
});
test("the five whole passes", () => {
  assert.equal(judged(carrying(OFFICIALS), OFFICIALS).ok, true);
});
test("with none fixed, an installer with none passes, and one that carries any fails and names it", () => {
  assert.equal(judged(["tisty.exe"], []).ok, true);
  const { ok, said } = judged(carrying(["diary"]), []);
  assert.equal(ok, false);
  assert.match(said, /diary/);
});
test("where the five are asked for, none fails", () => assert.equal(judged(["tisty.exe"], OFFICIALS).ok, false));
test("one missing fails and names it", () => {
  const { ok, said } = judged(carrying(OFFICIALS.filter((id) => id !== "diary")), OFFICIALS);
  assert.equal(ok, false);
  assert.match(said, /diary/);
  assert.doesNotMatch(said, /ideas/);
});
test("one with files but no manifest fails and names it", () => {
  const rest = carrying(OFFICIALS.filter((id) => id !== "diary"));
  const { ok, said } = judged([...rest, "plugins/diary/view.js"], OFFICIALS);
  assert.equal(ok, false);
  assert.match(said, /diary/);
  assert.doesNotMatch(said, /ideas/);
});
test("a strange one fails and names it", () => {
  const { ok, said } = judged(carrying([...OFFICIALS, "kanban"]), OFFICIALS);
  assert.equal(ok, false);
  assert.match(said, /kanban/);
});
test("an empty listing fails, whatever is asked for", () => {
  for (const wanted of [[], OFFICIALS]) assert.equal(judged([], wanted).ok, false);
});
test("only officials are fixed", () => {
  assert.deepEqual(fixed().filter((id) => !OFFICIALS.includes(id)), []);
});

test("a stable version is built with the five or not at all, on every system, and a candidate with those fixed", () => {
  const named = read("crates/tisty-plugin/src/bundled.rs").match(/ALL_OF_THEM: &str = "(\w+)"/)[1];
  const release = read(".github/workflows/release.yml");
  const [everywhere] = release.split(/^jobs:$/m);
  const stableAlone = "${{ startsWith(github.ref, 'refs/tags/v') && !contains(github.ref_name, '-') && '1' || '' }}";
  assert.ok(everywhere.split(/\r?\n/).includes(`  ${named}: ${stableAlone}`));
  assert.equal(release.split(`${named}:`).length, 3, "no job may take it back");
  assert.ok(release.includes(`installer-officials.mjs \${${named}:+--all} `));
  for (const script of ["app/src-tauri/build.rs", "crates/tisty-cli/build.rs"]) {
    const text = read(script);
    assert.match(text, /env::var\(ALL_OF_THEM\)/, script);
    assert.match(text, /rerun-if-env-changed=\{ALL_OF_THEM\}/, script);
  }
});
