import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { flagOn, judged, OFFICIALS, officialsIn } from "./installer-officials.mjs";

const toml = (value) => `[x]\nplugins = ${value}\nrelay = true\n`;

test("the flag is read from the file's value", () => {
  assert.equal(flagOn(toml("true")), true);
  assert.equal(flagOn(toml("false")), false);
});
test("TISTY_FLAGS turns it on and off", () => {
  assert.equal(flagOn(toml("false"), "plugins"), true);
  assert.equal(flagOn(toml("true"), "-plugins"), false);
  assert.equal(flagOn(toml("false"), "relay,phone,plugins"), true);
});
test("spaces around the names do not matter", () => {
  assert.equal(flagOn(toml("false"), " relay , plugins "), true);
  assert.equal(flagOn(toml("true"), "relay, - plugins"), false);
  assert.equal(flagOn("  plugins   =   true  \n"), true);
});
test("other names change nothing", () => {
  assert.equal(flagOn(toml("false"), "relay,phone"), false);
  assert.equal(flagOn(toml("true"), "-relay"), true);
  assert.equal(flagOn(toml("false"), "pluginsx"), false);
});
test("a file without the flag throws", () => {
  assert.throws(() => flagOn("relay = true\n"), /plugins/);
  assert.throws(() => flagOn(toml("false"), "", "nothing"), /nothing/);
});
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
test("off and none passes", () => {
  assert.equal(judged(["tisty.exe", "$PLUGINSDIR/a.dll"], false).ok, true);
});
test("off and one fails and names it", () => {
  const { ok, said } = judged(["tisty.exe", "plugins/brainsty/manifest.json"], false);
  assert.equal(ok, false);
  assert.match(said, /brainsty/);
});
const carrying = (ids) => ["tisty.exe", ...ids.map((id) => `plugins/${id}/manifest.json`)];

test("the officials are the five", () => {
  assert.deepEqual(OFFICIALS, ["agents", "brainsty", "diagrams", "diary", "ideas"]);
});
test("on and the five whole passes", () => {
  assert.equal(judged(carrying(OFFICIALS), true).ok, true);
});
test("on and none fails", () => assert.equal(judged(["tisty.exe"], true).ok, false));
test("on and one missing fails and names it", () => {
  const { ok, said } = judged(carrying(OFFICIALS.filter((id) => id !== "diary")), true);
  assert.equal(ok, false);
  assert.match(said, /diary/);
  assert.doesNotMatch(said, /ideas/);
});
test("on and one with files but no manifest fails and names it", () => {
  const rest = carrying(OFFICIALS.filter((id) => id !== "diary"));
  const { ok, said } = judged([...rest, "plugins/diary/view.js"], true);
  assert.equal(ok, false);
  assert.match(said, /diary/);
  assert.doesNotMatch(said, /ideas/);
});
test("on and a strange one fails and names it", () => {
  const { ok, said } = judged(carrying([...OFFICIALS, "kanban"]), true);
  assert.equal(ok, false);
  assert.match(said, /kanban/);
});
test("an empty listing fails either way", () => {
  assert.equal(judged([], false).ok, false);
  assert.equal(judged([], true).ok, false);
});
test("the real features.toml holds the flag, on or off", () => {
  const features = readFileSync(new URL("../features.toml", import.meta.url), "utf8");
  assert.equal(typeof flagOn(features), "boolean");
});
