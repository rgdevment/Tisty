import assert from "node:assert/strict";
import { readdirSync } from "node:fs";
import { test } from "node:test";
import { fileURLToPath } from "node:url";
import { ALLOWED, IDS, decisions, inTree, judged, said } from "./officials-by-name.mjs";

const hits = (text, path = "app/src/a.ts") => decisions([{ path, text }]).map((hit) => hit.line);

test("comparing a plugin's id with an official's is a decision", () => {
  assert.deepEqual(hits('if (plugin.id === "brain") open();'), [1]);
  assert.deepEqual(hits('if ("ideas" !== owner.id) return;'), [1]);
  assert.deepEqual(hits('if record.id == "diary" {'), [1]);
  assert.deepEqual(hits('if manifest.id().as_str() != "agents" {'), [1]);
  assert.deepEqual(hits('pluginCall("diagrams", "store.list");'), [1]);
  assert.deepEqual(hits('const MODE = { "plugin:ideas/idea": "idea" };'), [1]);
  assert.deepEqual(hits('if (["brain", "diary"].includes(plugin.id)) return;'), [1]);
});

test("so are a set or a table held by id, a pattern and the start of an id", () => {
  assert.deepEqual(hits("if (OFFICIAL.has(plugin.id)) return;"), [1]);
  assert.deepEqual(hits("const needs = NEEDS[plugin.id];"), [1]);
  assert.deepEqual(hits('if matches!(record.id.as_str(), "agents" | "diary") {', "crates/a.rs"), [1]);
  assert.deepEqual(hits('if (plugin.id.startsWith("brain")) return;'), [1]);
  assert.deepEqual(hits('if id.starts_with("brain") {', "crates/a.rs"), [1]);
});

test("asking whether the person turned an official off is not: it gives a plugin nothing", () => {
  assert.deepEqual(hits('if (hasWent("agents")) return true;'), []);
});

test("it knows every official there is", () => {
  const all = readdirSync(new URL("../core-plugins", import.meta.url), { withFileTypes: true });
  const ids = all.filter((one) => one.isDirectory() && one.name !== "node_modules").map((one) => one.name);
  assert.ok(ids.length > 0);
  assert.deepEqual(ids.filter((id) => !IDS.includes(id)), []);
});

test("a folder, a page or a kind of document with the same word is not", () => {
  assert.deepEqual(hits('if (place === "diary") return;'), []);
  assert.deepEqual(hits('const tile = { page: "agents" };'), []);
  assert.deepEqual(hits('if (chosen.named === "brainsty") return;'), []);
  assert.deepEqual(hits('pub const DIARY: &str = "diary";'), []);
});

test("a constant that names an official is followed wherever it is used, but not where it is brought in", () => {
  const sources = [
    { path: "app/src/host.ts", text: 'export const BRAIN_PLUGIN = "brain";' },
    { path: "app/src/stage.ts", text: 'import {\n  BRAIN_PLUGIN,\n} from "./host";\nconst ahead = owner.id === BRAIN_PLUGIN;' },
  ];
  assert.deepEqual(
    decisions(sources).map((hit) => `${hit.path}:${hit.line}`),
    ["app/src/host.ts:1", "app/src/stage.ts:4"],
  );
});

test("choosing by the id and listing several officials are decisions", () => {
  assert.deepEqual(hits('match record.id.as_str() {\n    "brain" => ahead(),\n    _ => {}\n}', "crates/a.rs"), [2]);
  assert.deepEqual(hits('switch (plugin.id) {\n  case "diary":\n}'), [2]);
  assert.deepEqual(hits('pub const OWN: [&str; 3] = [\n    "agents",\n    "brainsty",\n    "diary",\n];', "crates/a.rs"), [1]);
});

test("comments and a crate's own tests are left out", () => {
  assert.deepEqual(hits('// plugin.id === "brain"'), []);
  assert.deepEqual(hits('#[cfg(test)]\nmod tests {\n    fn a() { assert!(id == "brain"); }\n}', "crates/a.rs"), []);
});

test("what is allowed passes, and an allowance nothing uses is named", () => {
  const allowed = [{ file: "a.ts", has: "one", why: "x" }, { file: "b.ts", has: "two", why: "y" }];
  const seen = [{ path: "a.ts", line: 1, said: "one" }, { path: "a.ts", line: 2, said: "three" }];
  assert.deepEqual(judged(seen, allowed), { refused: [seen[1]], stale: [allowed[1]] });
});

test("every allowance says why", () => {
  for (const one of ALLOWED) assert.ok(one.file && one.has && one.why, one.has);
});

test("in this repository no official is treated by its name outside what is allowed", () => {
  assert.deepEqual(said(inTree(fileURLToPath(new URL("..", import.meta.url)))), []);
});
