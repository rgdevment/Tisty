import assert from "node:assert/strict";
import { existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { after, test } from "node:test";
import { fileURLToPath } from "node:url";
import { atOdds, ended, judgedBy, misplaced, named, read, rebuilt, unmatched, untyped } from "../templates/plugin/tisty/check.mjs";
import { opened } from "../templates/plugin/tisty/pages.mjs";
import { RULES } from "../templates/plugin/tisty/rules.mjs";
import { typesIn } from "./plugin-kit.mjs";

const ROOT = fileURLToPath(new URL("..", import.meta.url));

const scratch = mkdtempSync(join(tmpdir(), "check-plugin-"));
after(() => rmSync(scratch, { recursive: true, force: true }));

const write = (folder, files) => {
  for (const [name, text] of Object.entries(files)) {
    mkdirSync(dirname(join(folder, name)), { recursive: true });
    writeFileSync(join(folder, name), text);
  }
  return folder;
};

const repository = (name, without = []) => {
  const files = {
    "manifest.json": "{}",
    "package.json": "{}",
    "package-lock.json": "{}",
    "src/index.ts": "",
    LICENSE: "",
    "README.md": "",
    "locales/en.json": "{}",
    "tests/open.test.ts": "",
  };
  for (const one of without) delete files[one];
  return write(join(scratch, name), files);
};

test("a repository with the whole structure has nothing misplaced", () => {
  assert.deepEqual(misplaced(repository("whole")), []);
});

test("each file and folder that is missing is named", () => {
  const wrong = misplaced(repository("bare", ["LICENSE", "src/index.ts", "locales/en.json", "tests/open.test.ts"]));
  assert.ok(wrong.includes("LICENSE is missing"));
  assert.ok(wrong.includes("src/index.ts is missing"));
  assert.ok(wrong.some((one) => one.startsWith("locales/")));
  assert.ok(wrong.some((one) => one.startsWith("tests/")));
});

test("a folder that holds no test or no english locale is named", () => {
  const folder = repository("hollow");
  write(folder, { "tests/helper.ts": "", "locales/es.json": "{}" });
  rmSync(join(folder, "tests/open.test.ts"));
  rmSync(join(folder, "locales/en.json"));
  assert.deepEqual(misplaced(folder), [
    "tests/ has no *.test.ts",
    "locales/ has no en.json, the language Tisty falls back to",
  ]);
});

test("a name that is a folder where a file belongs is missing", () => {
  const folder = repository("odd", ["LICENSE"]);
  mkdirSync(join(folder, "LICENSE"));
  assert.deepEqual(misplaced(folder), ["LICENSE is missing"]);
});

const scripts = { build: "node build.mjs", test: "node --test" };

test("a manifest and a package.json that agree have nothing at odds", () => {
  assert.deepEqual(atOdds({ version: "1.0.0", license: "MIT" }, { version: "1.0.0", license: "MIT", scripts }), []);
});

test("a version or a licence that differs is told with both values", () => {
  const wrong = atOdds({ version: "1.0.0", license: "MIT" }, { version: "1.0.1", license: "ISC", scripts });
  assert.deepEqual(wrong, [
    "manifest.json says the version is 1.0.0, and package.json 1.0.1",
    "manifest.json says the license is MIT, and package.json ISC",
  ]);
});

test("a build or test script that is missing is named", () => {
  const said = { version: "1", license: "MIT" };
  assert.deepEqual(atOdds(said, { ...said }), ["package.json has no build script", "package.json has no test script"]);
  assert.deepEqual(atOdds(said, { ...said, scripts: { build: "x" } }), ["package.json has no test script"]);
});

const METHODS = {
  "tasks.list": ["tasks.read"],
  "docs.list": ["docs.read"],
  "links.network": ["links.read"],
  "linked.status": ["linked.status", "linked.read", "linked.write", "linked.resolve"],
  "linked.ask": ["linked.status", "linked.read", "linked.write", "linked.resolve"],
  "linked.read": ["linked.read"],
  "settings.get": ["settings.own"],
  "ui.open": ["ui.open"],
  "ui.leave": ["ui.views"],
  "block.read": ["ui.blocks"],
};
const NONE = { commands: [], views: [], bars: [], blocks: [], settings: [] };

const told = (ids, contributes = {}, notYet = []) => ({
  permissions: ids.map((id) => ({ id, required: true, class: "minimal", not_yet: notYet.includes(id) })),
  methods: METHODS,
  contributes: { ...NONE, ...contributes },
});
const calling = (...names) => new Set(names);

test("a method is found in any quotes and only when it is one of Tisty's", () => {
  const found = named(
    [`call("tasks.list"); call('docs.list'); call(\`links.network\`);`, `const a = "not.a.method"; const b = "tasks.list";`],
    METHODS,
  );
  assert.deepEqual([...found].sort(), ["docs.list", "links.network", "tasks.list"]);
});

test("a name that only contains a method or has mixed quotes is not one", () => {
  assert.equal(named([`"xtasks.list.y" 'tasks.list" tasks.list`], METHODS).size, 0);
});

test("what is called and asked for matches", () => {
  assert.deepEqual(unmatched(told(["tasks.read"]), calling("tasks.list")), []);
});

test("a call whose permission is not asked for is named with what opens it", () => {
  const [wrong, ...rest] = unmatched(told([]), calling("tasks.list"));
  assert.equal(rest.length, 0);
  assert.match(wrong, /calls tasks\.list and manifest\.json does not ask for tasks\.read/);
});

test("a call that any of several permissions opens names all of them", () => {
  const [wrong] = unmatched(told([]), calling("linked.ask"));
  assert.match(wrong, /linked\.status or linked\.read or linked\.write or linked\.resolve/);
});

test("a permission that nothing calls is spare", () => {
  const [wrong, ...rest] = unmatched(told(["tasks.read"]), calling());
  assert.equal(rest.length, 0);
  assert.match(wrong, /asks for tasks\.read and the package calls none of tasks\.list/);
});

test("linked.ask is opened by linked.read alone", () => {
  assert.deepEqual(unmatched(told(["linked.read"]), calling("linked.ask", "linked.read")), []);
  assert.deepEqual(unmatched(told(["linked.status"]), calling("linked.ask")), []);
});

test("a ui permission needs something contributed, and no call", () => {
  assert.match(unmatched(told(["ui.commands"]), calling())[0], /contributes no commands/);
  assert.match(unmatched(told(["ui.views"]), calling())[0], /contributes no views/);
  assert.match(unmatched(told(["ui.bars"]), calling())[0], /contributes no bars/);
  assert.match(unmatched(told(["ui.blocks"]), calling())[0], /contributes no blocks/);
  assert.match(unmatched(told(["ui.capture"]), calling())[0], /contributes no captures/);
  assert.deepEqual(unmatched(told(["ui.commands"], { commands: [{ id: "a" }] }), calling()), []);
  assert.deepEqual(unmatched(told(["ui.views"], { views: [{ id: "a" }] }), calling()), []);
  assert.deepEqual(unmatched(told(["ui.blocks"], { blocks: [{ id: "a" }] }), calling()), []);
});

test("a call opened by a ui permission is matched by it", () => {
  assert.deepEqual(unmatched(told(["ui.views"], { views: [{ id: "a" }] }), calling("ui.leave")), []);
  assert.match(unmatched(told([]), calling("ui.leave"))[0], /does not ask for ui\.views/);
});

test("tasks.read and docs.read are not spare beside links.read", () => {
  const ids = ["links.read", "tasks.read", "docs.read"];
  assert.deepEqual(unmatched(told(ids), calling("links.network")), []);
  const [wrong, ...rest] = unmatched(told(["tasks.read", "links.read"], {}), calling("links.network"));
  assert.deepEqual([wrong, rest.length], [undefined, 0]);
});

test("tasks.read and docs.read are spare without links.read or a call", () => {
  assert.match(unmatched(told(["docs.read"]), calling())[0], /asks for docs\.read and the package calls none/);
  assert.match(unmatched(told(["docs.read", "tasks.read"]), calling("tasks.list"))[0], /docs\.read/);
});

test("settings.own needs a setting and a call to settings.get", () => {
  const one = { settings: [{ id: "a" }] };
  assert.match(unmatched(told(["settings.own"]), calling("settings.get"))[0], /contributes no settings/);
  assert.match(unmatched(told(["settings.own"], one), calling())[0], /calls none of settings\.get/);
  assert.deepEqual(unmatched(told(["settings.own"], one), calling("settings.get")), []);
});

test("a permission this Tisty opens nothing with yet is spare", () => {
  const wrong = unmatched(told(["docs.write"], {}, ["docs.write"]), calling());
  assert.equal(wrong.length, 1);
  assert.match(wrong[0], /asks for docs\.write and this Tisty opens nothing with it yet/);
});

test("docs.locked is for docs.read, which it widens", () => {
  assert.match(unmatched(told(["docs.locked"]), calling())[0], /not for docs\.read/);
  assert.deepEqual(unmatched(told(["docs.locked", "docs.read"]), calling("docs.list")), []);
});

test("a call and a spare permission are both told", () => {
  const wrong = unmatched(told(["docs.read"]), calling("tasks.list"));
  assert.equal(wrong.length, 2);
});

test("an old package never stands for what the build leaves", () => {
  const folder = write(join(scratch, "stale"), { "package/manifest.json": "old", "package/gone.js": "old" });
  assert.deepEqual(rebuilt(folder, () => true), { done: true, left: false });
  assert.equal(readFileSync(join(folder, "package/manifest.json"), "utf8"), "old", "what was there is not lost");

  const fresh = () => Boolean(write(folder, { "package/manifest.json": "new" }));
  assert.deepEqual(rebuilt(folder, fresh), { done: true, left: true });
  assert.equal(readFileSync(join(folder, "package/manifest.json"), "utf8"), "new");
  assert.ok(!existsSync(join(folder, "package/gone.js")));
  assert.ok(!existsSync(join(folder, "package.before")));
});

// Each page is opened in a headless Chromium under the policy Tisty writes, so these run together.
const POLICY = RULES.headers["Content-Security-Policy"];

const ANSWERS = `window.addEventListener("message", (event) => {
  const port = event.ports[0];
  if (!port) return;
  port.onmessage = ({ data }) => {
    if (data.kind === "call") port.postMessage({ kind: "reply", id: data.id, ok: true, value: "null" });
  };
});
`;

const page = (script = "") => `<!doctype html><title>x</title><script type="module" src="./view.js"></script>${script}`;
const view = (code = "") => ({ "view.html": page(), "view.js": ANSWERS + code });

const packed = (name, files, contributes = {}) => {
  const built = write(join(scratch, name), files);
  const kind = (path) => (path.endsWith(".html") ? "text/html; charset=utf-8" : "text/javascript; charset=utf-8");
  return {
    built,
    told: {
      id: "demo",
      entries: ["view.html"],
      permissions: [],
      methods: {},
      contributes: { commands: [], blocks: [], ...contributes },
      headers: Object.fromEntries(
        Object.keys(files).map((path) => [path, { "Content-Type": kind(path), "Content-Security-Policy": POLICY, "Access-Control-Allow-Origin": "*" }]),
      ),
    },
  };
};

const CASES = {
  good: view(),
  "an error in the console": view(`console.error("boom");`),
  "an uncaught error": view(`setTimeout(() => { throw new Error("uncaught boom"); }, 50);`),
  "a rejection nobody handles": view(`Promise.reject(new Error("rejected boom"));`),
  "a script from another host": { ...view(), "view.html": page(`<script src="https://example.invalid/x.js"></script>`) },
  "an inline script": { ...view(), "view.html": page(`<script>window.inline = 1;</script>`) },
  "a page that never answers": { "view.html": "<!doctype html><title>x</title>" },
  "a page that goes elsewhere": { ...view(`setTimeout(() => { location.href = "other.html"; }, 200);`), "other.html": "<!doctype html><title>y</title>" },
};

const asked = (name, files, entries, commands = []) => {
  const one = packed(name, files, { commands });
  one.told.entries = entries;
  return opened(one.built, one.told);
};

const results = Object.fromEntries(
  Object.entries(CASES).map(([name, files], at) => [name, asked(`page-${at}`, files, ["view.html"])]),
);
const PINGS = `window.addEventListener("message", (event) => {
  const port = event.ports[0];
  if (!port) return;
  port.onmessage = ({ data }) => {
    if (data.method === "ping") port.postMessage({ kind: "reply", id: data.id, ok: true, value: "null" });
  };
});`;
results["a command nobody answers"] = asked(
  "page-command",
  { "index.html": page().replace("view.js", "index.js"), "index.js": PINGS },
  ["index.html"],
  [{ id: "add" }],
);

const WRITES = `let kept;
window.addEventListener("message", (event) => {
  const port = event.ports[0];
  if (!port) return;
  port.onmessage = ({ data }) => {
    if (data.kind === "call") port.postMessage({ kind: "reply", id: data.id, ok: true, value: "null" });
    else if (!data.ok) console.error("refused " + data.error);
  };
  port.postMessage({ kind: "call", id: 1, method: "tasks.create", args: JSON.stringify({ title: "x" }) });
});`;
const writing = (name, permissions) => {
  const { built, told } = packed(name, { "view.html": page(), "view.js": WRITES });
  return opened(built, { ...told, permissions, methods: { "tasks.create": ["tasks.write"] } });
};
results["a write it asked for"] = writing("page-writes", [{ id: "tasks.write" }]);
results["a write it did not ask for"] = writing("page-denied", []);

test("a write the plugin asked for is done, and any other is denied", async () => {
  assert.deepEqual(await results["a write it asked for"], []);
  assert.deepEqual(await results["a write it did not ask for"], ["view.html: refused denied"]);
});

test("a good page passes", async () => {
  assert.deepEqual(await results.good, []);
});

for (const [name, text] of [
  ["an error in the console", /boom/],
  ["an uncaught error", /uncaught boom/],
  ["a rejection nobody handles", /rejected boom/],
  ["a script from another host", /example\.invalid|Content Security Policy/i],
  ["an inline script", /Content Security Policy|inline/i],
  ["a page that never answers", /did not answer Tisty in 5 s/],
  ["a page that goes elsewhere", /went to another page/],
]) {
  test(`${name} fails with a line naming the page`, async () => {
    const wrong = await results[name];
    assert.ok(wrong.length > 0, "nothing was told");
    assert.ok(wrong.every((one) => one.startsWith("view.html: ")), wrong.join("\n"));
    assert.ok(wrong.some((one) => text.test(one)), wrong.join("\n"));
  });
}

test("a command nobody answers fails with a line naming the page and the command", async () => {
  assert.deepEqual(await results["a command nobody answers"], ["index.html: did not answer the command add in 5 s"]);
});

const why = "It needs it.";
const asks = (...ids) => ids.map((id) => ({ id, required: true, why }));
const MANIFEST = {
  id: "demo-plugin",
  name: "Demo",
  version: "1.2.3",
  api: RULES.api,
  description: "Shows what a plugin may add.",
  author: { name: "Ana", url: "https://example.com" },
  repository: "https://example.com/demo",
  license: "MIT",
  tisty: ">=1.0.0",
  platforms: ["windows", "macos"],
  permissions: asks("tasks.read", "ui.views"),
  contributes: { views: [{ id: "open", title: "Open", icon: "list", entry: "view.html" }] },
};
const BLOCK = { language: "demo-plugin", title: "Chess", entry: "block.html", window: "board.html", picture: "paper.html" };
const HEARS = { id: "events.hear", required: true, why, on: "tasks" };
const COMMAND = { id: "add", title: "Add" };
const CAPTURE = { id: "idea", title: "Idea", icon: "leaf", hint: "What came to mind", to: "Your ideas" };
const PACKAGES = {
  "a view": {},
  "a command and every kind of file": {
    manifest: { permissions: asks("ui.commands"), contributes: { commands: [COMMAND] } },
    files: { "a/b.JS": "1", "c.svg": "<svg/>", "d.unknown": "x", LICENSE: "MIT", "e.woff2": "f", ".hidden": "x", "with space.js": "x" },
  },
  "a mode of the quick capture": { manifest: { permissions: asks("ui.capture"), contributes: { captures: [CAPTURE] } } },
  "a block with its window and its picture": { manifest: { permissions: asks("ui.blocks"), contributes: { blocks: [BLOCK] } } },
  "what only hears": { manifest: { permissions: [HEARS], contributes: {} } },
  "a view that hears too": { manifest: { permissions: [...asks("ui.views"), HEARS] } },
};
const PAGES = ["index.html", "view.html", "block.html", "board.html", "paper.html"];
const packageOf = (name, { manifest = {}, files = {}, without = [] } = {}) => {
  const all = { ...Object.fromEntries(PAGES.map((one) => [one, "<!doctype html>"])), ...files, "manifest.json": JSON.stringify({ ...MANIFEST, ...manifest }) };
  for (const one of without) delete all[one];
  return write(join(scratch, "packages", name), all);
};
const binary = judgedBy("cargo", ["run", "-q", "-p", "tisty-check-plugin", "--"], ROOT);

// The plugin's author has the first and Tisty the second: what one tells and the other does not would be found out late.
for (const [name, one] of Object.entries(PACKAGES)) {
  test(`${name} is told the same with Tisty's rules as with its program`, async () => {
    const built = packageOf(name, one);
    const [ours, theirs] = [read(built), await binary(built)];
    assert.equal(theirs.refused, undefined);
    assert.ok(Math.abs(ours.told.weight - theirs.told.weight) < 200, `${ours.told.weight} and ${theirs.told.weight}`);
    assert.deepEqual({ ...ours.told, weight: 0 }, { ...theirs.told, weight: 0 });
  });
}

for (const [name, one, text] of [
  ["a page that is not there", { without: ["view.html"] }, /has no view\.html, which Tisty opens/],
  ["a permission Tisty does not have", { manifest: { permissions: asks("ui.views", "tasks.burn") } }, /tasks\.burn/],
  ["an id of Tisty's", { manifest: { id: RULES.reserved[0] } }, /belongs to a plugin of Tisty/],
  ["a view it does not ask to add", { manifest: { permissions: asks("tasks.read") } }, /contributes views and does not ask for ui\.views/],
  ["a mode of the capture it does not ask to add", { manifest: { contributes: { captures: [CAPTURE] } } }, /contributes captures and does not ask for ui\.capture/],
  ["a library it does not ask to bring", { manifest: { bundles: [{ name: "sigma", version: "4.0.6", license: "MIT" }] } }, /bundles and libraries\.bundled go together/],
  ["a permission to bring libraries and none brought", { manifest: { permissions: asks("ui.views", "libraries.bundled") } }, /bundles and libraries\.bundled go together/],
  ["a seal of its own", { files: { [RULES.seals[0]]: "{}" } }, /which only Tisty adds/],
]) {
  test(`${name} is refused with and without Tisty's program`, async () => {
    const built = packageOf(`refused ${name}`, one);
    assert.match(read(built).refused.join("\n"), text);
    assert.ok((await binary(built)).refused);
  });
}

test("a package over what it may weigh is refused", () => {
  const files = { "big.js": Buffer.from(Array.from({ length: RULES.limits.packed_bytes + 9 }, () => Math.floor(Math.random() * 256))) };
  assert.match(read(packageOf("heavy", { files })).refused[0], /zipped, over the/);
});

test("a manifest is held to its type: a field missing, one unknown and a value that is none of its own", () => {
  assert.deepEqual(untyped(ROOT, MANIFEST), []);
  const { license: _, ...missing } = MANIFEST;
  assert.match(untyped(ROOT, missing).join("\n"), /license/);
  assert.match(untyped(ROOT, { ...MANIFEST, licence: "MIT" }).join("\n"), /licence/);
  assert.match(untyped(ROOT, { ...MANIFEST, platforms: ["amiga"] }).join("\n"), /amiga/);
});

test("what was not checked is never told as ready", () => {
  assert.deepEqual(ended({ failed: [], unchecked: [] }), { said: "ok the plugin is ready", code: 0 });
  const partly = ended({ failed: [], unchecked: ["its locales"] });
  assert.match(partly.said, /Not checked, and Tisty may still refuse it.*\n.*its locales/);
  assert.doesNotMatch(partly.said, /ready/);
  assert.equal(ended({ failed: ["x"], unchecked: ["y"] }).code, 1);
});

test("the API becomes one file of types under its own licence, and nothing it takes from outside goes unsaid", () => {
  const files = { "index.ts": `export type * from "./a";`, "b.ts": `import type {\n  A,\n} from "./a";\n// B.\nexport type B = A;\n`, "a.ts": "export type A = 1;\n" };
  const types = typesIn(files, "MIT");
  assert.match(types, /SPDX-License-Identifier: MIT/);
  assert.ok(types.endsWith("export type A = 1;\n\n// B.\nexport type B = A;\n"));
  assert.throws(() => typesIn({ "a.ts": `import type { X } from "elsewhere";\nexport type A = X;` }, "MIT"), /does not carry/);
});
