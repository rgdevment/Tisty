import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { flagOn, judged, officialsIn } from "./installer-officials.mjs";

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
    "plugins/cerebro/manifest.json",
    "plugins\\cerebro\\review.json",
    "plugins\\cerebro\\deep\\view.js",
    "$PLUGINSDIR/System.dll",
    "resources/guide/en.md",
    "tisty.exe",
  ]);
  assert.deepEqual([...found.keys()], ["cerebro"]);
  assert.deepEqual(found.get("cerebro"), ["manifest.json", "review.json", "deep/view.js"]);
});
test("off and none passes", () => {
  assert.equal(judged(["tisty.exe", "$PLUGINSDIR/a.dll"], false).ok, true);
});
test("off and one fails and names it", () => {
  const { ok, said } = judged(["tisty.exe", "plugins/cerebro/manifest.json"], false);
  assert.equal(ok, false);
  assert.match(said, /cerebro/);
});
test("on and whole passes", () => {
  const paths = ["tisty.exe", "plugins/cerebro/manifest.json", "plugins\\cerebro\\review.json"];
  assert.equal(judged(paths, true).ok, true);
});
test("on and none fails", () => assert.equal(judged(["tisty.exe"], true).ok, false));
test("on and without its review fails", () => {
  assert.equal(judged(["tisty.exe", "plugins/cerebro/manifest.json"], true).ok, false);
});
test("an empty listing fails either way", () => {
  assert.equal(judged([], false).ok, false);
  assert.equal(judged([], true).ok, false);
});
test("the real features.toml holds the flag, on or off", () => {
  const features = readFileSync(new URL("../features.toml", import.meta.url), "utf8");
  assert.equal(typeof flagOn(features), "boolean");
});
