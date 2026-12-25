import assert from "node:assert/strict";
import { test } from "node:test";
import { judged, OFFICIALS, officialsIn } from "./installer-officials.mjs";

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
  assert.equal(judged(carrying(OFFICIALS)).ok, true);
});
test("none fails", () => assert.equal(judged(["tisty.exe"]).ok, false));
test("one missing fails and names it", () => {
  const { ok, said } = judged(carrying(OFFICIALS.filter((id) => id !== "diary")));
  assert.equal(ok, false);
  assert.match(said, /diary/);
  assert.doesNotMatch(said, /ideas/);
});
test("one with files but no manifest fails and names it", () => {
  const rest = carrying(OFFICIALS.filter((id) => id !== "diary"));
  const { ok, said } = judged([...rest, "plugins/diary/view.js"]);
  assert.equal(ok, false);
  assert.match(said, /diary/);
  assert.doesNotMatch(said, /ideas/);
});
test("a strange one fails and names it", () => {
  const { ok, said } = judged(carrying([...OFFICIALS, "kanban"]));
  assert.equal(ok, false);
  assert.match(said, /kanban/);
});
test("an empty listing fails", () => {
  assert.equal(judged([]).ok, false);
});
