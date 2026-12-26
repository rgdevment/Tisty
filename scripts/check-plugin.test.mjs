import assert from "node:assert/strict";
import { execFile, spawnSync } from "node:child_process";
import { cpSync, existsSync, mkdirSync, mkdtempSync, readdirSync, readFileSync, rmSync, symlinkSync, writeFileSync } from "node:fs";
import { stripTypeScriptTypes } from "node:module";
import { tmpdir } from "node:os";
import { basename, dirname, join } from "node:path";
import { after, mock, test } from "node:test";
import { fileURLToPath, pathToFileURL } from "node:url";
import { promisify } from "node:util";
import { build, version } from "vite";
import { disordered } from "../npm/create-plugin/template/sdk/base.mjs";
import { atOdds, endedApart, ended, judgedBy, lacking, leaving, misplaced, mistyped, named, OFFICIAL, rebuilt, rewritten, unmatched, untyped } from "../npm/create-plugin/template/sdk/check.mjs";
import { covered, mapsOf, ran, ranInNode, tied, together } from "../npm/create-plugin/template/sdk/coverage.mjs";
import { dead, formsIn } from "../npm/create-plugin/template/sdk/forms.mjs";
import { changesIn, untold } from "../npm/create-plugin/template/sdk/changes.mjs";
import { printsOf, touched } from "../npm/create-plugin/template/sdk/kit.mjs";
import { noticesOf } from "../npm/create-plugin/template/sdk/notices.mjs";
import { opened } from "../npm/create-plugin/template/sdk/pages.mjs";
import { misnamed, read, tooEarly, unfiled } from "../npm/create-plugin/template/sdk/reading.mjs";
import { RULES } from "../npm/create-plugin/template/sdk/rules.mjs";
import { ANSWERS as ANSWERED, answering, BY_NAME, eventually, helloIn, kept, refuses, simulated, tisty } from "../npm/create-plugin/template/sdk/simulated.mjs";
import { besideKinds, idle, oneWay, tested, thin } from "../npm/create-plugin/template/sdk/testing.mjs";
import { newest, replaced, updated } from "../npm/create-plugin/template/sdk/update.mjs";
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
    "tests/unit/open.test.ts": "",
    "tests/integration/calls.test.ts": "",
    "tests/e2e/whole.test.ts": "",
  };
  for (const one of without) delete files[one];
  return write(join(scratch, name), files);
};

test("a repository with the whole structure has nothing misplaced", () => {
  assert.deepEqual(misplaced(repository("whole")), []);
});

test("the tests in none of the three folders are named, as the check does not run them", () => {
  const folder = repository("tests beside");
  assert.deepEqual(besideKinds(folder), []);
  const beside = ["a.test.ts", "b.test.tsx", "more/c.test.mjs", "z.test.ts"];
  write(folder, { "tests/tasks.ts": "", ...Object.fromEntries(beside.map((one) => [`tests/${one}`, ""])) });
  assert.deepEqual(besideKinds(folder), ["this check does not run the tests outside tests/unit/, tests/integration/, tests/e2e/: a.test.ts, b.test.tsx, more/c.test.mjs and 1 more"]);
});

test("each file and folder that is missing is named", () => {
  const wrong = misplaced(repository("bare", ["LICENSE", "README.md", "locales/en.json", "tests/unit/open.test.ts"]));
  assert.ok(wrong.includes("LICENSE is missing"));
  assert.ok(wrong.includes("README.md is missing"));
  assert.ok(wrong.some((one) => one.startsWith("locales/")));
  assert.ok(wrong.some((one) => one.startsWith("tests/")));
});

test("a folder that holds no test or no english locale is named", () => {
  const folder = repository("hollow");
  write(folder, { "tests/unit/helper.ts": "", "tests/open.test.ts": "", "locales/es.json": "{}" });
  rmSync(join(folder, "tests/unit/open.test.ts"));
  rmSync(join(folder, "tests/e2e"), { recursive: true });
  rmSync(join(folder, "locales/en.json"));
  assert.deepEqual(misplaced(folder), [
    "tests/unit/ has no *.test.ts",
    "tests/e2e/ has no *.test.ts",
    "locales/ has no en.json, the language Tisty falls back to",
  ]);
});

test("a test Node would leave out is named, and one beside the three kinds is not", () => {
  const folder = repository("drawn");
  write(join(folder, "tests"), { "unit/deep/wall.test.tsx": "", "wall.test.tsx": "" });
  const wrong = misplaced(folder);
  assert.equal(wrong.length, 1);
  assert.match(wrong[0], /^tests\/unit\/deep\/wall\.test\.tsx would never run/);
});

test("a name that is a folder where a file belongs is missing", () => {
  const folder = repository("odd", ["LICENSE"]);
  mkdirSync(join(folder, "LICENSE"));
  assert.deepEqual(misplaced(folder), ["LICENSE is missing"]);
});

const scripts = { types: "tsc -p .", build: "node build.mjs", test: "node --test" };

test("a manifest and a package.json that agree have nothing at odds", () => {
  assert.deepEqual(atOdds({ version: "1.0.0", license: "MIT" }, { version: "1.0.0", license: "MIT", scripts }), []);
});

test("a licence that names an annex asks for it, and any other asks for none", () => {
  const folder = repository("under the terms");
  const license = "MIT AND LicenseRef-ART-1.0";
  assert.deepEqual(lacking(folder, { license: "MIT" }), []);
  assert.match(lacking(folder, { license }).join(), /ART\.md is missing/);
  write(folder, { "ART.md": "the terms" });
  assert.deepEqual(lacking(folder, { license }), []);
});

test("a version or a licence that differs is told with both values", () => {
  const wrong = atOdds({ version: "1.0.0", license: "MIT" }, { version: "1.0.1", license: "ISC", scripts });
  assert.deepEqual(wrong, [
    "manifest.json says the version is 1.0.0, and package.json 1.0.1",
    "manifest.json says the license is MIT, and package.json ISC",
  ]);
});

test("a script of types, of build or of tests that is missing is named", () => {
  const said = { version: "1", license: "MIT" };
  assert.deepEqual(atOdds(said, { ...said }), ["package.json has no types script", "package.json has no build script", "package.json has no test script"]);
  assert.deepEqual(atOdds(said, { ...said, scripts: { types: "x", build: "x" } }), ["package.json has no test script"]);
});

const METHODS = {
  "tasks.list": ["tasks.read"],
  "docs.list": ["docs.read"],
  "links.getNetwork": ["links.read"],
  "linked.check": ["linked.status", "linked.read", "linked.write", "linked.resolve"],
  "linked.ask": ["linked.status", "linked.read", "linked.write", "linked.resolve"],
  "linked.get": ["linked.read"],
  "settings.get": ["settings.own"],
  "ui.open": ["ui.open"],
  "ui.leave": ["ui.views"],
  "ui.setItems": ["ui.bars", "ui.views"],
  "block.get": ["ui.blocks"],
  "permissions.check": [],
};
const NONE = { commands: [], views: [], bars: [], blocks: [], settings: [] };

const told = (ids, contributes = {}) => ({
  id: "demo-plugin",
  permissions: ids.map((id) => ({ id, required: true, class: "minimal" })),
  methods: METHODS,
  contributes: { ...NONE, ...contributes },
});
const calling = (...names) => new Set(names);

test("a method is found in any quotes and only when it is one of Tisty's", () => {
  const found = named(
    [`call("tasks.list"); call('docs.list'); call(\`links.getNetwork\`);`, `const a = "not.a.method"; const b = "tasks.list";`],
    METHODS,
  );
  assert.deepEqual([...found].sort(), ["docs.list", "links.getNetwork", "tasks.list"]);
});

test("a method named with a capital inside is found, so its permission is not told as asked for nothing", () => {
  const methods = { "docs.addEntry": ["docs.write"], "platform.listWsl": ["platform.wsl"] };
  const found = named([`call("docs.addEntry", {}); call("platform.listWsl", {});`], methods);
  assert.deepEqual([...found].sort(), ["docs.addEntry", "platform.listWsl"]);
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

test("what no permission opens may be called with none", () => {
  assert.deepEqual(unmatched(told([]), calling("permissions.check")), []);
});

test("what goes away is told with what to use instead, and what stays is not", () => {
  const gone = {
    calls: { "tasks.list": { since: "1.1", instead: "tasks.search" } },
    permissions: { "tasks.read": { since: "1.2", instead: "tasks.see" } },
  };
  const [call, permission, ...rest] = leaving(told(["tasks.read", "linked.read"]), calling("tasks.list", "linked.get"), gone);
  assert.equal(rest.length, 0);
  assert.match(call, /^the package calls tasks\.list, .* since 1\.1: use tasks\.search$/);
  assert.match(permission, /^manifest\.json asks for tasks\.read, .* since 1\.2: use tasks\.see$/);
  assert.deepEqual(leaving(told(["tasks.read"]), calling("constructor"), {}), []);
});

test("a permission that nothing calls is spare", () => {
  const [wrong, ...rest] = unmatched(told(["tasks.read"]), calling());
  assert.equal(rest.length, 0);
  assert.match(wrong, /asks for tasks\.read and the package calls none of tasks\.list/);
});

test("linked.ask is opened by linked.read alone", () => {
  assert.deepEqual(unmatched(told(["linked.read"]), calling("linked.ask", "linked.get")), []);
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

test("ui.setItems is opened by a view or by an option of a menu", () => {
  const board = { views: [{ id: "a" }] };
  assert.deepEqual(unmatched(told(["ui.views"], board), calling("ui.setItems")), []);
  assert.deepEqual(unmatched(told(["ui.bars"], { bars: [{ id: "a" }] }), calling("ui.setItems")), []);
  assert.match(unmatched(told([]), calling("ui.setItems"))[0], /does not ask for ui\.bars or ui\.views/);
});

test("a call that needs two permissions is refused without the second, in the check and in the simulated Tisty", async () => {
  const pairs = [
    ["agents.listSessions", "agents.sessions", "tasks.read"],
    ["card.copyPath", "ui.cards", "ui.copy"],
    ["docs.listBlocks", "docs.read", "ui.blocks"],
    ["tasks.listNotes", "tasks.journal", "tasks.read"],
    ["tasks.listRecords", "tasks.journal", "tasks.read"],
  ];
  for (const [method, first, second] of pairs) {
    const only = { ...told([first], { blocks: [{ id: "a" }] }), methods: RULES.methods, also: RULES.also };
    assert.ok(
      unmatched(only, calling(method)).some((wrong) => wrong.includes(`does not ask for ${second}`)),
      method,
    );
    const both = { ...told([first, second], { blocks: [{ id: "a" }], cards: [{ entry: "card.html" }] }), methods: RULES.methods, also: RULES.also };
    assert.deepEqual(unmatched(both, calling(method)).filter((wrong) => wrong.includes(method) || wrong.includes(second)), [], method);
    const answer = answering({ told: both, granted: new Set([first]) });
    const said = await answer(method.startsWith("card.") ? "card.html" : "index.html", method, {});
    assert.deepEqual([said.error, said.data?.lacks.permission], ["denied", second], method);
  }
});

test("a permission only part of a call needs may be asked for or not, and is spare without that call", () => {
  const judged = (ids, ...calls) => unmatched({ ...told(ids), methods: RULES.methods, also: RULES.also, may: RULES.may }, calling(...calls));
  assert.deepEqual(judged(["docs.write"], "docs.moveEntry"), []);
  assert.deepEqual(judged(["docs.write", "tasks.write"], "docs.moveEntry"), []);
  assert.match(judged(["docs.write", "tasks.write"], "docs.append").join(), /asks for tasks\.write and the package calls none/);
});

test("tasks.read and docs.read are not spare beside links.read", () => {
  const ids = ["links.read", "tasks.read", "docs.read"];
  assert.deepEqual(unmatched(told(ids), calling("links.getNetwork")), []);
  const [wrong, ...rest] = unmatched(told(["tasks.read", "links.read"], {}), calling("links.getNetwork"));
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

test("docs.locked is for docs.read, which it widens", () => {
  assert.match(unmatched(told(["docs.locked"]), calling())[0], /not for docs\.read/);
  assert.deepEqual(unmatched(told(["docs.locked", "docs.read"]), calling("docs.list")), []);
});

const judged = (ids, contributes, ...calls) => unmatched({ ...told(ids, contributes), methods: RULES.methods, also: RULES.also, may: RULES.may }, calling(...calls));

test("docs.private opens what reads documents, and docs.locked may widen it alone", () => {
  for (const method of ["docs.get", "docs.list", "docs.listFolders", "docs.search"]) assert.deepEqual(judged(["docs.private"], {}, method), [], method);
  assert.deepEqual(judged(["docs.private", "docs.locked"], {}, "docs.list"), []);
  assert.match(judged([], {}, "docs.list")[0], /ask for docs\.read or docs\.private/);
});

test("a sheet that only shows its document is all its permissions need, and one for another type needs its own", () => {
  const [own, other] = [{ sheets: [{ kind: "demo-plugin/recipe" }] }, { sheets: [{ kind: "diary" }] }];
  assert.deepEqual(judged(["ui.sheets", "docs.read"], own), []);
  assert.deepEqual(judged(["ui.sheets-others", "docs.private", "docs.write"], other), []);
  assert.match(judged(["ui.sheets"], other)[0], /contributes no sheet for a type of its own/);
  assert.match(judged(["ui.sheets-others"], own)[0], /contributes no sheet for a type of another/);
  assert.match(judged(["ui.sheets"], {}, "sheet.hold")[0], /contributes no sheet/);
});

test("what an option of a menu, a card or a link to copy needs to read is not spare", () => {
  const at = (where) => ({ commands: [{ id: "a" }], bars: [{ id: "a", where }] });
  const menu = ["ui.commands", "ui.bars"];
  for (const where of ["doc", "folder"]) assert.deepEqual(judged([...menu, "docs.read"], at(where)), [], where);
  for (const where of ["task", "list"]) assert.deepEqual(judged([...menu, "tasks.read"], at(where)), [], where);
  assert.match(judged([...menu, "docs.read"], at("task"))[0], /asks for docs\.read and the package calls none/);
  assert.match(judged([...menu, "tasks.read"], at("doc"))[0], /asks for tasks\.read and the package calls none/);
  assert.deepEqual(judged(["ui.cards", "docs.read"], { cards: [{ id: "a" }] }), []);
  assert.deepEqual(judged(["ui.copy", "docs.read", "tasks.read"], {}, "ui.copy"), []);
  assert.deepEqual(judged(["linked.write", "docs.read"], {}, "linked.propose"), []);
  assert.deepEqual(judged(["events.hear", "tasks.read"], {}), []);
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

const POLICY = RULES.headers["Content-Security-Policy"];

const ANSWERS = `window.addEventListener("message", (event) => {
  const port = event.ports[0];
  if (!port) return;
  port.onmessage = ({ data }) => {
    const said = JSON.parse(data);
    if (said.method) port.postMessage(JSON.stringify({ jsonrpc: "2.0", id: said.id, result: null }));
  };
});
`;

const page = (script = "") => `<!doctype html><title>x</title><script type="module" src="./view.js"></script>${script}`;
const view = (code = "") => ({ "view.html": page(), "view.js": ANSWERS + code });

const packed = (name, files, contributes = {}) => {
  const built = write(join(scratch, name), { "manifest.json": "{}", ...files });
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

const sends = (message) => view(`window.addEventListener("message", (event) => event.ports[0]?.postMessage(${message}));`);
CASES["a message that is no text"] = sends(`{ kind: "call" }`);
CASES["a message of another protocol"] = sends(`JSON.stringify({ id: 1, method: "tasks.list" })`);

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
    const said = JSON.parse(data);
    if (said.method === "ping") port.postMessage(JSON.stringify({ jsonrpc: "2.0", id: said.id, result: null }));
  };
});`;
results["a command nobody answers"] = asked(
  "page-command",
  { "index.html": page().replace("view.js", "index.js"), "index.js": PINGS },
  ["index.html"],
  [{ id: "add" }],
);

const drawing = (name, from) => {
  const files = { "block.html": page().replace("view.js", "block.js"), "block.js": ANSWERS.replace("if (!port)", `if (event.source !== window.${from} || !port)`) };
  const one = packed(name, files, { blocks: [{ entry: "block.html" }] });
  return opened(one.built, { ...one.told, entries: ["block.html"] });
};
results["a block that hears Tisty"] = drawing("page-block", "top");
results["a block that hears its document"] = drawing("page-block-parent", "parent");

test("a block opens inside a document, whose page is not Tisty", async () => {
  assert.deepEqual(await results["a block that hears Tisty"], []);
  assert.deepEqual(await results["a block that hears its document"], ["block.html: did not answer Tisty in 10 s"]);
});

const WRITES = `window.addEventListener("message", (event) => {
  const port = event.ports[0];
  if (!port) return;
  port.onmessage = ({ data }) => {
    const said = JSON.parse(data);
    if (said.method) port.postMessage(JSON.stringify({ jsonrpc: "2.0", id: said.id, result: null }));
    else if (said.error) console.error("refused " + said.error.message);
  };
  port.postMessage(JSON.stringify({ jsonrpc: "2.0", id: 1, method: "tasks.create", params: { title: "x" } }));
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
  ["a page that never answers", /did not answer Tisty in 10 s/],
  ["a page that goes elsewhere", /went to another page/],
]) {
  test(`${name} fails with a line naming the page`, async () => {
    const wrong = await results[name];
    assert.ok(wrong.length > 0, "nothing was told");
    assert.ok(wrong.every((one) => one.startsWith("view.html: ")), wrong.join("\n"));
    assert.ok(wrong.some((one) => text.test(one)), wrong.join("\n"));
  });
}

test("a page that speaks to Tisty in anything but JSON-RPC text fails with a line saying so", async () => {
  assert.deepEqual(await results["a message that is no text"], ["view.html: sent a message that is not JSON-RPC 2.0, which Tisty refuses"]);
  assert.deepEqual(await results["a message of another protocol"], ["view.html: sent a message that is not JSON-RPC 2.0, which Tisty refuses"]);
});

test("a command nobody answers fails with a line naming the page and the command", async () => {
  assert.deepEqual(await results["a command nobody answers"], ["index.html: did not answer the command add in 10 s"]);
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
const BLOCK = { language: "demo-plugin:chess", title: "Chess", entry: "block.html", window: "board.html", picture: "paper.html" };
const HEARS = { id: "events.hear", required: true, why, event: "tasks" };
const COMMAND = { id: "add", title: "Add" };
const CAPTURE = { id: "idea", title: "Idea", icon: "leaf", hint: "What came to mind", to: "Your ideas" };
const SHEET = { kind: "diary", entry: "sheet.html", layout: "days" };
const SHOWS = { ...asks("ui.sheets-others")[0], kind: "diary" };
const CARD = { id: "file", title: "Files", root: "agents", entry: "card.html" };
const IN_AGENTS = { ...asks("docs.read")[0], root: "agents" };
const START = { id: "blank", title: "Blank", source: "starts/x.mmd" };
const CREATE = { id: "chart", title: "New chart", language: BLOCK.language, starts: [START] };
const creating = (create, files = { "starts/x.mmd": "a\n" }) => ({ manifest: { permissions: asks("ui.blocks"), contributes: { blocks: [BLOCK], create } }, files });
const PACKAGES = {
  "a view": {},
  "an id that is a code language": { manifest: { id: "python" } },
  "a command and every kind of file": {
    manifest: { permissions: asks("ui.commands"), contributes: { commands: [COMMAND] } },
    files: { "a/b.JS": "1", "c.svg": "<svg/>", "d.unknown": "x", LICENSE: "MIT", "e.woff2": "f", ".hidden": "x", "with space.js": "x" },
  },
  "a mode of the quick capture": { manifest: { permissions: asks("ui.capture"), contributes: { captures: [CAPTURE] } } },
  "a sheet of another's type": { manifest: { permissions: [SHOWS], contributes: { sheets: [SHEET] } } },
  "a card over the agents folder": { manifest: { permissions: [...asks("ui.cards"), IN_AGENTS], contributes: { cards: [CARD] } } },
  "a block with its window and its picture": { manifest: { permissions: asks("ui.blocks"), contributes: { blocks: [BLOCK] } } },
  "what only hears": { manifest: { permissions: [HEARS], contributes: {} } },
  "a start of its block and its translation": creating([CREATE], { "starts/x.mmd": "a\n", "starts/x.es.mmd": "uno\n" }),
  "a reason said in Spanish and one left in the manifest's words": {
    manifest: { permissions: asks("ui.views", "tasks.read") },
    files: { "locales/es.json": '{"permissions":{"ui.views":"Lo necesita."}}' },
  },
  "one permission asked twice, each with its own reason": {
    manifest: {
      permissions: [...asks("ui.views"), { ...HEARS }, { ...HEARS, event: "docs" }, { id: "docs.write", kind: "diary", required: false, why: "It needs it." }, { id: "docs.write", root: "agents", required: false, why: "It needs it." }],
    },
    files: { "locales/fr.json": '{"permissions":{"events.hear":"Il en a besoin.","events.hear event:docs":"Il en a besoin.","docs.write kind:diary":"Il en a besoin."}}' },
  },
  "a view that hears too": { manifest: { permissions: [...asks("ui.views"), HEARS] } },
};
const PAGES = ["index.html", "view.html", "block.html", "board.html", "paper.html", "sheet.html", "card.html"];
const packageOf = (name, { manifest = {}, files = {}, without = [] } = {}) => {
  const all = { ...Object.fromEntries(PAGES.map((one) => [one, "<!doctype html>"])), ...files, "manifest.json": JSON.stringify({ ...MANIFEST, ...manifest }) };
  for (const one of without) delete all[one];
  return write(join(scratch, "packages", name), all);
};
const binary = judgedBy("cargo", ["run", "-q", "-p", "tisty-check-plugin", "--"], ROOT);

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
  ["a permission this Tisty does not offer", { manifest: { permissions: [...asks("ui.views"), { ...asks("share.folio")[0], required: false }] } }, /share\.folio/],
  ["a block under its bare id", { manifest: { permissions: asks("ui.blocks"), contributes: { blocks: [{ ...BLOCK, language: "demo-plugin" }] } } }, /blocks/],
  ["a library lent only for its blocks", { manifest: { uses: ["mermaid@13"] } }, /lends mermaid@13 only to a plugin that draws its mermaid blocks/],
  ["a library Tisty does not bring", { manifest: { uses: ["d3@7"] } }, /no library called "d3@7"/],
  ["a last Tisty it runs on", { manifest: { tisty: ">=1.60.0, <2.0.0" } }, /only the first Tisty the plugin runs on/],
  ["a last Tisty it runs on, implied", { manifest: { tisty: "^1.60.0" } }, /only the first Tisty the plugin runs on/],
  ["a view it does not ask to add", { manifest: { permissions: asks("tasks.read") } }, /contributes views and does not ask for ui\.views/],
  ["a mode of the capture it does not ask to add", { manifest: { contributes: { captures: [CAPTURE] } } }, /contributes captures and does not ask for ui\.capture/],
  ["a sheet whose page is not there", { manifest: { permissions: [SHOWS], contributes: { sheets: [SHEET] } }, without: ["sheet.html"] }, /has no sheet\.html, which Tisty opens/],
  ["a sheet it does not ask to show", { manifest: { contributes: { sheets: [SHEET] } } }, /ui\.sheets-others/],
  ["a card it does not ask to show", { manifest: { permissions: [IN_AGENTS], contributes: { cards: [CARD] } } }, /contributes cards and does not ask for ui\.cards/],
  ["a card in a folder it does not read", { manifest: { permissions: asks("ui.cards"), contributes: { cards: [CARD] } } }, /card file stands in a folder the plugin does not ask to read/],
  ["a card in a folder it reads only in part", { manifest: { permissions: [...asks("ui.cards"), { ...asks("docs.read")[0], folder: "Recipes" }], contributes: { cards: [CARD] } } }, /card file stands in a folder the plugin does not ask to read/],
  ["a library it does not ask to bring", { manifest: { bundles: [{ name: "sigma", version: "4.0.6", license: "MIT" }] } }, /bundles and libraries\.bundled go together/],
  ["a permission to bring libraries and none brought", { manifest: { permissions: asks("ui.views", "libraries.bundled") } }, /bundles and libraries\.bundled go together/],
  ["a create of a block it does not declare", creating([{ ...CREATE, language: "demo-plugin:other" }]), /a block manifest\.json does not declare/],
  ["a create with nothing to start from", creating([{ ...CREATE, starts: [] }]), /has nothing to start from/],
  ["more creates than it may", creating(Array.from({ length: RULES.limits.creates + 1 }, (_, at) => ({ ...CREATE, id: `c${at}` }))), /contributes 4 create, over the 3/],
  ["more starts than it may", creating([{ ...CREATE, starts: Array.from({ length: RULES.limits.starts + 1 }, (_, at) => ({ ...START, id: `s${at}` })) }]), /has 13 starts, over the 12/],
  ["a start outside starts/", creating([{ ...CREATE, starts: [{ ...START, source: "starts/a/b.mmd" }] }], { "starts/a/b.mmd": "a\n" }), /is not a file right under starts\//],
  ["a start that is not there", creating([CREATE], {}), /has no starts\/x\.mmd, which create chart starts from/],
  ["a start that is empty", creating([CREATE], { "starts/x.mmd": " \n" }), /starts\/x\.mmd is empty/],
  ["an icon Tisty does not draw", { manifest: { contributes: { views: [{ ...MANIFEST.contributes.views[0], icon: "rocket" }] } } }, /the icon of \S+ of views is "rocket"/],
  ["a folder in a colour that is none of Tisty's", creating([{ ...CREATE, folder: { title: "Charts", icon: "leaf", hue: "beige" } }]), /the hue of the folder of chart is "beige"/],
  ["a folder with an icon that is none of Tisty's", creating([{ ...CREATE, folder: { title: "Charts", icon: "rocket", hue: "teal" } }]), /the icon of the folder of chart is "rocket"/],
  ["a permission the person may always refuse, asked as required", { manifest: { permissions: asks("ui.views", "docs.read", "docs.locked") } }, /docs\.locked is one the person may always refuse/],
  ["a title that is too long", { manifest: { permissions: asks("ui.commands"), contributes: { commands: [{ ...COMMAND, title: "a".repeat(61) }] } } }, /the title of add of commands has 61 characters, over the 60/],
  ["a reason that is too long", { manifest: { permissions: [{ ...asks("ui.views")[0], why: "a".repeat(201) }] } }, /the why of ui\.views has 201 characters, over the 200/],
  ["more commands than it may", { manifest: { permissions: asks("ui.commands"), contributes: { commands: Array.from({ length: 31 }, (_, at) => ({ ...COMMAND, id: `c${at}` })) } } }, /has 31 in contributes\.commands, over the 30/],
  ["more categories than it may", { manifest: { categories: ["writing", "personal", "planning"] } }, /has 3 in categories, over the 2/],
  ["more keywords than it may", { manifest: { keywords: Array.from({ length: 9 }, (_, at) => `k${at}`) } }, /manifest\.json has 9 in keywords, over the 8/],
  ["a keyword said twice", { manifest: { keywords: ["Git", "git"] } }, /manifest\.json says one of its keywords twice/],
  ["a keyword that is too long", { manifest: { keywords: ["é".repeat(31)] } }, /the keyword "é+" of manifest\.json has 31 characters, over the 30/],
  ["an about that is too long", { manifest: { about: "é".repeat(1001) } }, /the about of manifest\.json has 1001 characters, over the 1000/],
  ["a translated keyword that is too long", { files: { "locales/es.json": JSON.stringify({ keywords: ["a".repeat(31)] }) } }, /of locales\/es\.json has 31 characters/],
  ["translated keywords that are no list", { files: { "locales/es.json": '{"keywords":"git"}' } }, /locales\/es\.json has keywords that are not a list/],
  ["a translated about that is too long", { files: { "locales/fr.json": JSON.stringify({ about: "a".repeat(1001) }) } }, /the about of locales\/fr\.json has 1001 characters/],
  ["a translation with a comma too many", { files: { "locales/es.json": '{"name":"Uno",}' } }, /locales\/es\.json is not the JSON Tisty reads/],
  ["a translation that holds nothing", { files: { "locales/fr.json": "null" } }, /locales\/fr\.json is not the JSON Tisty reads/],
  ["a translated start that is too long", creating([CREATE], { "starts/x.mmd": "a\n", "starts/x.es.mmd": "a".repeat(RULES.limits.start_bytes + 1) }), /starts\/x\.es\.mmd is over 16384 bytes/],
]) {
  test(`${name} is refused with and without Tisty's program`, async () => {
    const built = packageOf(`refused ${name}`, one);
    assert.match(read(built).refused.join("\n"), text);
    assert.ok((await binary(built)).refused);
  });
}

test("as much as it may say to be found is taken with and without Tisty's program", async () => {
  const keywords = Array.from({ length: 8 }, (_, at) => `${at}`.padEnd(30, "é"));
  const about = `One.\n\n${"é".repeat(994)}`;
  const files = { "locales/es.json": JSON.stringify({ keywords, about }) };
  const built = packageOf("found by all it may", { manifest: { categories: RULES.categories.slice(0, 2), keywords, about }, files });
  assert.equal(read(built).refused, undefined);
  assert.equal((await binary(built)).refused, undefined);
});

test("a plugin says what it is filed under, in one or two of the categories Tisty has", () => {
  assert.deepEqual(unfiled({ categories: ["writing", "personal"] }), []);
  assert.match(unfiled({}).join(), /has no categories: say one or two of developers, writing,/);
  assert.match(unfiled({ categories: [] }).join(), /has no categories/);
  assert.match(unfiled({ categories: ["writing", "writing"] }).join(), /the same category twice/);
  const [only, ...rest] = unfiled({ categories: ["writing", "git"] });
  assert.match(only, /says "git" among its categories, which is none of Tisty's/);
  assert.deepEqual(rest, []);
});

test("a folder with an icon and a colour of Tisty's is taken with and without its program", async () => {
  const built = packageOf("a folder of its own", creating([{ ...CREATE, folder: { title: "Charts", icon: RULES.manifest.folder_icons[0], hue: RULES.manifest.folder_hues[0] } }]));
  assert.equal(read(built).refused, undefined);
  assert.equal((await binary(built)).refused, undefined);
});

test("an id of Tisty's is for its own plugins alone, and they take no other", async () => {
  const [own] = RULES.reserved;
  assert.match(misnamed(own).join(), /belongs to a plugin of Tisty/);
  assert.match(misnamed("tisty-notes").join(), /belongs to a plugin of Tisty/);
  assert.deepEqual(misnamed("tisty-notes", true), []);
  assert.match(misnamed("open-tasks", true).join(), /is not one of Tisty's own/);
  assert.deepEqual([misnamed("open-tasks"), misnamed(own, true)], [[], []]);

  const built = packageOf("official", { manifest: { id: own } });
  const official = judgedBy("cargo", ["run", "-q", "-p", "tisty-check-plugin", "--", OFFICIAL], ROOT);
  assert.equal(read(built).told.id, own);
  assert.match((await binary(built)).refused.join(), /belongs to a plugin of Tisty/);
  assert.equal((await official(built)).told.id, own);
  const later = packageOf("later official", { manifest: { id: "tisty-notes" } });
  assert.match((await binary(later)).refused.join(), /belongs to a plugin of Tisty/);
  assert.equal((await official(later)).told.id, "tisty-notes");
});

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

test("the simulated Tisty answers every call a plugin may make", () => {
  const left = Object.keys(RULES.methods).filter((one) => !Object.hasOwn(ANSWERED, one) && !BY_NAME.includes(one));
  assert.deepEqual(left, [], "give each an answer in ANSWERS of sdk/simulated.mjs, or name it in BY_NAME when it reads one thing by its id");
  assert.deepEqual([...Object.keys(ANSWERED), ...BY_NAME].filter((one) => !Object.hasOwn(RULES.methods, one)), []);
});

const againstApi = (answers, hello = helloIn("en"), refusals = ["denied", "failed", "invalid", "missing", "unknown"]) =>
  mistyped(
    ROOT,
    "simulated",
    (types) => `import type { Hello, Refusal, TistyMethods } from ${types};
export const answers: { readonly [M in keyof TistyMethods]?: TistyMethods[M]["value"] } = ${JSON.stringify(answers)};
export const hello: Hello = ${JSON.stringify(hello)};
export const refusals: readonly Refusal[] = ${JSON.stringify(refusals)};
`,
  );
const given = Object.fromEntries(Object.entries(ANSWERED).map(([name, one]) => [name, typeof one === "function" ? one(null, { language: "x" }) : one]));

test("what the simulated Tisty answers and says is what the types of the API say", () => {
  assert.deepEqual(againstApi(given), []);
  assert.match(againstApi({ ...given, "tasks.burn": null }).join("\n"), /tasks\.burn/);
  assert.match(againstApi({ ...given, "tasks.list": [] }).join("\n"), /next/);
  assert.match(againstApi({ ...given, "sync.run": { carried: "off", more: 1 } }).join("\n"), /more/);
  assert.match(againstApi(given, { ...helloIn("en"), look: { ...helloIn("en").look, lift: 0 } }).join("\n"), /number/);
  assert.match(againstApi(given, helloIn("en"), ["forbidden"]).join("\n"), /forbidden/);
});

test("the simulated Tisty tells a view what the person had open only where the plugin may read it", () => {
  const [doc, task] = ["2026-01-01-trip.md", "01HQTASK"];
  const hello = (page, permissions, near) => helloIn("en", page, permissions, near);
  assert.equal(hello("view", ["docs.read"], doc).near, doc);
  assert.ok(!Object.hasOwn(hello("view", ["tasks.read"], doc), "near"));
  assert.equal(hello("view", ["tasks.read"], task).near, task);
  assert.ok(!Object.hasOwn(hello("view", ["docs.read"], task), "near"));
  for (const page of ["sheet", "card"]) assert.ok(!Object.hasOwn(hello(page, ["docs.read", "tasks.read"], doc), "near"), page);
  assert.ok(!Object.hasOwn(hello("view", ["docs.read", "tasks.read"]), "near"));
  assert.deepEqual(againstApi(given, hello("view", ["docs.read"], doc)), []);
});

test("the simulated Tisty gives each setting its default, as Tisty does when nobody chose one", async () => {
  const settings = [
    { id: "on", kind: "toggle", default: true },
    { id: "off", kind: "toggle" },
    { id: "way", kind: "choice", options: [{ id: "a", title: "A" }, { id: "b", title: "B" }] },
    { id: "words", kind: "text", default: "x" },
    { id: "days", kind: "number", min: 3, max: 9, step: 1 },
    { id: "where", kind: "folder" },
    { id: "into", kind: "list" },
    { id: "token", kind: "secret", host: "api.github.com" },
  ];
  const told = { contributes: { ...NONE, settings }, permissions: [], methods: { "settings.get": [] } };
  const said = await answering({ told, granted: new Set() })("index.html", "settings.get");
  assert.deepEqual(said, { ok: true, value: { on: true, off: false, way: "a", words: "x", days: 3, where: null, into: null, token: false } });
});

const ASKS = `window.addEventListener("message", (event) => {
  const port = event.ports[0];
  if (!port) return;
  port.onmessage = ({ data }) => {
    const { id, method, params, result, error } = JSON.parse(data);
    const said = method === "block.draw" ? { result: params } : { error: { code: 6, message: "full", data: { kind: "quota" } } };
    if (method) port.postMessage(JSON.stringify({ jsonrpc: "2.0", id, ...said }));
    else document.body.append(\`\${error ? \`\${error.code}:\${error.message}\` : JSON.stringify(result)} \`);
  };
  for (const [at, method] of ["tasks.list", "tasks.create", "docs.get", "tasks.burn"].entries()) {
    port.postMessage(JSON.stringify({ jsonrpc: "2.0", id: at + 1, method, params: {} }));
  }
});`;

test("a permission taken away denies its calls, and each other refusal says its own reason", async (t) => {
  const { built, told } = packed("page-asks", { "view.html": page(), "view.js": ASKS });
  const permissions = ["tasks.read", "tasks.write", "docs.read"].map((id) => ({ id }));
  const methods = { "tasks.list": ["tasks.read"], "tasks.create": ["tasks.write"], "docs.get": ["docs.read"] };
  const mine = await simulated({ built, told: { ...told, permissions, methods }, without: ["tasks.write"], answers: { "tasks.list": () => [1] } });
  t.after(() => mine.close());
  const { frame, ask } = await mine.open("view.html");
  await frame.getByText("[1] 1:denied 8:missing -32601:unknown").waitFor({ timeout: 5000 });
  assert.deepEqual(await ask("block.draw", { width: 9 }), { ok: true, value: { width: 9 }, error: null });
  const { ok, error } = await ask("share.create", {});
  assert.equal(ok, false);
  assert.deepEqual(error, { code: RULES.refusals.full, message: "full", data: { kind: "quota" } });
  assert.deepEqual(
    mine.calls.map(({ method, refused }) => [method, refused]),
    [["tasks.list", null], ["tasks.create", "denied"], ["docs.get", "missing"], ["tasks.burn", "unknown"]],
  );
});

const BESIDE = `window.addEventListener("message", (event) => {
  const port = event.ports[0];
  if (!port) return;
  port.onmessage = ({ data }) => {
    const { id, method, result, error } = JSON.parse(data);
    if (!method) document.body.append(\`\${id}:\${error ? error.message : JSON.stringify(result)} \`);
  };
  const call = (id, method, params) => port.postMessage(JSON.stringify({ jsonrpc: "2.0", id, method, params }));
  call(1, "tasks.list", {});
  call(2, "store.get", []);
  call(3, "store.get", {});
});`;

test("a refusal of the simulated Tisty brings what the API says comes with it", async () => {
  const told = { methods: { "tasks.list": [], "docs.get": [], "tasks.create": [] }, permissions: [], contributes: { blocks: [] } };
  const answers = { "tasks.list": refuses("denied"), "docs.get": refuses("unfit"), "tasks.create": refuses("unfit", { cause: "secret" }) };
  const ask = answering({ told, granted: new Set(), answers });
  const said = async (method) => await ask("view.html", method);
  assert.deepEqual(await said("tasks.list"), { ok: false, error: "denied", data: { lacks: { by: "person", permission: "gesture", ask: "now" } } });
  assert.deepEqual(await said("docs.get"), { ok: false, error: "unfit", data: { cause: "change" } });
  assert.deepEqual(await said("tasks.create"), { ok: false, error: "unfit", data: { cause: "secret" } });
});

test("the simulated Tisty sends no secret, since nobody saved one, and says so as Tisty does", async () => {
  const settings = [{ id: "token", kind: "secret", host: "api.github.com" }, { id: "who", kind: "text" }];
  const told = { contributes: { ...NONE, settings }, permissions: [], methods: { "network.fetch": [] } };
  const fetched = { status: 200, headers: {}, body: { text: "hi", cut: false } };
  const said = async (url, setting, answers) =>
    await answering({ told, granted: new Set(), answers })("index.html", "network.fetch", { url, ...(setting && { secret: { as: "bearer", setting } }) });
  const [here, elsewhere] = ["https://api.github.com/user", "https://api.example.com/user"];
  const wrong = { ok: false, error: "invalid", data: { field: "secret" } };
  assert.deepEqual(await said(here, "token"), { ok: false, error: "unfit", data: { cause: "unset" } });
  assert.deepEqual(await said(elsewhere, "token"), wrong);
  assert.deepEqual(await said(here, "who"), wrong);
  assert.deepEqual(await said(here, "other"), wrong);
  assert.equal((await said(here)).value.status, 200);
  assert.deepEqual(await said(here, "token", { "network.fetch": fetched }), { ok: true, value: fetched });
});

const FULL = {
  id: "demo-plugin",
  methods: RULES.methods,
  also: RULES.also,
  permissions: RULES.permissions,
  contributes: {
    ...NONE,
    views: [{ entry: "view.html" }],
    blocks: [{ entry: "block.html", window: "board.html", picture: "paper.html" }],
    sheets: [{ entry: "own.html", layout: "own" }, { entry: "days.html", layout: "days" }],
    cards: [{ entry: "card.html" }],
  },
};
const everything = new Set(RULES.permissions.map((one) => one.id));
const asking = (answers = {}) => answering({ told: FULL, granted: everything, answers });

test("a page of the simulated Tisty has only the calls Tisty gives that page", async () => {
  const ask = asking();
  const has = async (entry, method, args = {}) => (await ask(entry, method, args)).error !== "unknown";
  for (const [method, args, there, elsewhere] of [
    ["block.update", { source: "a" }, ["board.html"], ["block.html", "paper.html", "view.html", "index.html"]],
    ["block.setDrawing", { svg: null }, ["block.html"], ["board.html", "view.html"]],
    ["block.get", {}, ["block.html", "board.html"], ["paper.html", "view.html", "own.html"]],
    ["sheet.hold", { text: null }, ["own.html"], ["days.html", "view.html"]],
    ["sheet.resize", { height: 90 }, ["days.html"], ["own.html", "card.html"]],
    ["card.resize", { height: 90 }, ["card.html"], ["view.html", "own.html"]],
    ["ui.copy", { text: "a" }, ["view.html", "card.html"], ["index.html", "paper.html"]],
    ["ui.save", { text: "a", as: "txt" }, ["view.html", "board.html"], ["index.html", "card.html"]],
    ["agents.openImport", {}, ["index.html", "view.html"], ["card.html"]],
    ["tasks.list", {}, ["index.html", "view.html", "paper.html", "own.html", "card.html"], []],
  ]) {
    for (const entry of there) assert.ok(await has(entry, method, args), `${method} in ${entry}`);
    for (const entry of elsewhere) assert.ok(!(await has(entry, method, args)), `${method} in ${entry}`);
  }
});

test("a file that is two pages of a plugin has the calls of the one it is opened as", async () => {
  const blocks = [{ entry: "block.html", window: "block.html" }];
  const ask = answering({ told: { ...FULL, contributes: { ...FULL.contributes, blocks } }, granted: everything });
  const said = async (method, args, page) => (await ask("block.html", method, args, undefined, page)).error ?? "ok";
  assert.deepEqual([await said("block.update", { source: "a" }), await said("block.resize", { height: 90 })], ["unknown", "ok"]);
  assert.deepEqual([await said("block.update", { source: "a" }, "block-window"), await said("block.resize", { height: 90 }, "block-window")], ["ok", "unknown"]);
});

test("what says more or less than Tisty takes is refused with the reason Tisty gives", async () => {
  const ask = asking();
  const { limits } = RULES.calls["store.set"];
  for (const [entry, method, args, error, field] of [
    ["view.html", "tasks.search", { query: "a", limit: 51 }, "invalid", "limit"],
    ["view.html", "tasks.search", { query: "a".repeat(201) }, "invalid", "query"],
    ["view.html", "tasks.create", { title: "" }, "invalid", "title"],
    ["view.html", "tasks.create", { title: "a", steps: ["b", "c".repeat(501)] }, "invalid", "steps"],
    ["view.html", "store.set", { key: "a", value: "a".repeat(limits.valueBytes) }, "too-big"],
    ["view.html", "linked.propose", { changes: [] }, "invalid", "changes"],
    ["view.html", "docs.update", { id: "a", print: "b", text: "á".repeat(300_000) }, "too-big"],
    ["board.html", "block.update", { source: "a".repeat(200_001) }, "invalid", "source"],
    ["view.html", "ui.copy", { text: "a".repeat(900_001) }, "too-big"],
  ]) {
    const said = await ask(entry, method, args);
    assert.deepEqual([said.error, said.data?.field], [error, field], method);
  }
  assert.ok((await ask("view.html", "tasks.search", { query: "a", limit: 50 })).ok);
  assert.ok((await ask("view.html", "store.set", { key: "a", value: "a".repeat(100) })).ok);
  assert.ok((await ask("board.html", "block.update", { source: "a".repeat(200_000) })).ok);
});

test("the simulated Tisty remembers what a plugin keeps, each test its own", async () => {
  const [ask, other] = [asking(kept()), asking(kept())];
  const told = async (who, method, args = {}) => (await who("view.html", method, args)).value;
  const list = ["a", { b: 1 }];
  await told(ask, "store.set", { key: "doc", value: list });
  list.push("later");
  assert.deepEqual(await told(ask, "store.get", { key: "doc" }), { value: ["a", { b: 1 }] });
  assert.deepEqual(await told(other, "store.get", { key: "doc" }), { value: null });
  assert.deepEqual(await told(ask, "store.list"), { items: ["doc"], next: null });
  assert.deepEqual(await told(ask, "store.delete", { key: "doc" }), { deleted: true });
  assert.deepEqual(await told(ask, "store.delete", { key: "doc" }), { deleted: false });
  assert.deepEqual(await told(ask, "store.get", { key: "doc" }), { value: null });
});

test("a plugin that asks for a Tisty older than its API is told the first that has it", () => {
  const since = { "1.0": "1.61.0", "1.1": "1.63.0" };
  const early = (api, tisty) => tooEarly({ api, tisty }, since).length > 0;
  for (const one of [">=1.60.0", ">=1.60.9", ">=1.60.0-rc.1", ">= 1.60", ">=1", ">=0.99.0"]) assert.ok(early("1.0.0", one), one);
  for (const one of [">=1.61.0", ">=1.61.0-rc.1", ">=1.61", ">=1.61.1", ">=1.100.0", ">=2"]) assert.ok(!early("1.0.0", one), one);
  assert.deepEqual([early("1.1.0", ">=1.62.0"), early("1.0.7", ">=1.62.0"), early("1.1.2", ">=1.63.0")], [true, false, false]);
  assert.match(tooEarly({ api: "1.0.0", tisty: ">=1.60.0" }).join(), /the first that has the API 1\.0\.0 is 1\.61\.0/);
  const template = JSON.parse(readFileSync(join(ROOT, "npm/create-plugin/template/manifest.json"), "utf8"));
  assert.equal(template.tisty, `>=${RULES.since[RULES.api.split(".", 2).join(".")]}`);
});

test("the guide names each thing a plugin may add, with a permission Tisty has", () => {
  const guide = readFileSync(join(ROOT, "npm/create-plugin/template/sdk/README.md"), "utf8").replaceAll("\r\n", "\n");
  const rows = guide.split("## What it can add\n")[1].split("\n## ")[0].split("\n").filter((one) => one.startsWith("| `") && !one.startsWith("| `contributes`"));
  const words = (text) => [...text.matchAll(/`([^`]+)`/g)].map(([, one]) => one);
  const { contributes } = JSON.parse(readFileSync(join(ROOT, "packages/tisty-api/contract/openrpc.json"), "utf8"))["x-tisty-manifest"].fields.properties;
  assert.deepEqual(rows.flatMap((one) => words(one.split("|")[1])).sort(), Object.keys(contributes.properties).sort());
  const known = new Set(RULES.permissions.map((one) => one.id));
  for (const one of rows) for (const id of words(one.split("|")[4])) assert.ok(known.has(id), `${id} is no permission`);
});

test("a block that takes only proposals refuses to be written", async () => {
  const ask = asking({ "block.get": { language: "x", source: "", asks: true } });
  const said = await ask("board.html", "block.update", { source: "a" });
  assert.deepEqual([said.error, said.data], ["unfit", { cause: "change" }]);
  assert.ok((await ask("board.html", "block.propose", { source: "a" })).ok);
});

test("the build of the template carries what a new document starts from", () => {
  const folder = mkdtempSync(join(ROOT, "node_modules", ".tisty-build-"));
  try {
    cpSync(join(ROOT, "npm/create-plugin/template"), folder, { recursive: true, filter: (at) => !["node_modules", "package"].includes(basename(at)) });
    write(folder, { "starts/first.mmd": "a\n" });
    const ran = spawnSync(process.execPath, ["build.mjs"], { cwd: folder, encoding: "utf8" });
    assert.equal(ran.status, 0, ran.stderr);
    assert.equal(readFileSync(join(folder, "package/starts/first.mmd"), "utf8"), "a\n");
    assert.ok(existsSync(join(folder, "package/locales/en.json")));
  } finally {
    rmSync(folder, { recursive: true, force: true });
  }
});

test("a call that takes long holds back no other, a broken one is invalid, and a page a test closes is let go", async (t) => {
  const { built, told } = packed("page-beside", { "view.html": page(), "view.js": BESIDE });
  let answer;
  const slow = new Promise((done) => (answer = done));
  const methods = { "tasks.list": ["tasks.read"], "store.get": ["tasks.read"] };
  const world = { ...told, permissions: [{ id: "tasks.read" }], methods };
  const mine = await simulated({ built, told: world, answers: { "tasks.list": () => slow }, measured: true });
  t.after(() => mine.close());
  const { frame, page: opened } = await mine.open("view.html");
  await frame.getByText('2:invalid 3:{"value":null}').waitFor({ timeout: 5000 });
  answer([]);
  await frame.getByText('2:invalid 3:{"value":null} 1:[]').waitFor({ timeout: 5000 });
  await opened.close();
  await mine.close();
  assert.deepEqual(mine.scripts, []);
});

const ROWS = `window.addEventListener("message", (event) => {
  const port = event.ports[0];
  if (!port) return;
  port.onmessage = ({ data }) => {
    const { id, method, result, error } = JSON.parse(data);
    if (!method) document.body.append(\`\${id}:\${error ? error.message : JSON.stringify(result)} \`);
  };
  const show = (id, rows) => port.postMessage(JSON.stringify({ jsonrpc: "2.0", id, method: "tree.show", params: { tree: "agents", rows } }));
  const deep = (levels) => (levels === 1 ? [{ doc: "d" }] : [{ folder: "f" + levels, rows: deep(levels - 1) }]);
  const many = (most) => Array.from({ length: most }, (_, at) => ({ doc: "d" + at }));
  show(1, [{ section: "rules", rows: [{ name: "Claude", rows: [{ doc: "d1", state: "synced" }] }] }]);
  show(2, many(500));
  show(3, many(501));
  show(4, deep(5));
  show(5, deep(6));
  show(6, [{ doc: "d".repeat(70000) }]);
});`;

test("a plugin that puts rows in the sidebar is told when they are more than Tisty takes", async () => {
  const { built, told } = packed("page-rows", { "index.html": page(), "view.js": ROWS }, { trees: [{ id: "agents", root: "agents" }] });
  const world = { ...told, entries: ["index.html"], permissions: [{ id: "ui.trees" }], methods: { "tree.show": RULES.methods["tree.show"] } };
  const mine = await simulated({ built, told: world });
  const { frame } = await mine.open("index.html");
  await frame.getByText("1:null 2:null 3:too-big 4:null 5:too-big 6:too-big").waitFor({ timeout: 5000 });
  await mine.close();
});

test("a source map is read to the place each piece came from", () => {
  assert.deepEqual(tied("AAAA,IACE;;AADF,A"), [
    { builtLine: 0, builtColumn: 0, source: 0, line: 0, column: 0 },
    { builtLine: 0, builtColumn: 4, source: 0, line: 1, column: 2 },
    { builtLine: 2, builtColumn: 0, source: 0, line: 0, column: 0 },
  ]);
});

const range = (startOffset, endOffset, count) => ({ startOffset, endOffset, count });

test("the inner range says whether a piece ran, in whatever order they come", () => {
  const functions = [{ ranges: [range(2, 6, 0), range(4, 5, 3)] }, { ranges: [range(0, 8, 1)] }];
  assert.deepEqual([...ran(8, functions)], [1, 1, 0, 0, 1, 0, 1, 1]);
});

const measured = (name, { shipped = false } = {}) => {
  const code = `own();left();library();${shipped ? "\n//# sourceMappingURL=view.js.map" : ""}`;
  const folder = write(join(scratch, name), {
    "src/view.ts": "own();\nleft();\n",
    "package/view.js": code,
    "package/view.js.map": JSON.stringify({ sources: ["../src/view.ts", "../node_modules/x/library.js"], mappings: "AAAA,MACA,OCDA" }),
  });
  const built = join(folder, "package");
  return { folder, built, maps: mapsOf(built), scripts: [{ path: "view.js", functions: [{ ranges: [range(0, code.length, 1), range(6, 13, 0), range(13, 23, 0)] }] }] };
};

test("only the plugin's own lines count, and one that ran in Node is not left", () => {
  const { folder, built, maps, scripts } = measured("measured");
  assert.deepEqual(covered(folder, built, maps, scripts, new Map()), [{ name: "src/view.ts", lines: 2, left: [2] }]);
  const node = new Map([["src/view.ts", [[{ ranges: [range(0, 15, 0), range(7, 14, 1)] }]]]]);
  assert.deepEqual(covered(folder, built, maps, scripts, node), [{ name: "src/view.ts", lines: 2, left: [] }]);
});

test("a name the build made up is not the plugin's code, and one with a query is its file", () => {
  const { folder, built, scripts } = measured("made-up");
  const maps = new Map([["view.js", { sources: ["../src/view.ts?worker", "../src/none.vue?script"], mappings: "AAAA,MCAA" }]]);
  assert.deepEqual(covered(folder, built, maps, scripts, new Map()), [{ name: "src/view.ts", lines: 1, left: [] }]);
});

test("a map left to measure leaves the package, and one the package ships stays", () => {
  assert.ok(!existsSync(join(measured("hidden").built, "view.js.map")));
  assert.ok(existsSync(join(measured("ships", { shipped: true }).built, "view.js.map")));
});

test("the map of a worker that travels inside another file is taken out and measures nothing", () => {
  const { built } = measured("inline-worker");
  write(built, { "assets/layout.worker-a1.js.map": JSON.stringify({ sources: ["../../src/view.ts"], mappings: "AAAA" }) });
  assert.deepEqual([...mapsOf(built).keys()], []);
  assert.ok(!existsSync(join(built, "assets/layout.worker-a1.js.map")));
});

test("half the lines are too few, and what could not be measured is never told as enough", () => {
  const { folder, built, maps, scripts } = measured("thin");
  const node = new Map([["unit", new Map()]]);
  const said = thin(folder, built, maps, { node, seen: [{ scripts }] });
  assert.match(said.wrong[0], /under 80 %/);
  assert.deepEqual(said.told, ["50 % of the 2 lines of src/ that go in the package", "src/view.ts never runs 2"]);
  assert.match(thin(folder, built, new Map(), { node, seen: [{ scripts }] }).wrong[0], /leaves no source map/);
  assert.match(thin(folder, built, maps, { node, seen: [] }).wrong[0], /no page of the plugin could be measured/);
  const elsewhere = new Map([["view.js", { sources: ["../lib/a.ts"], mappings: "AAAA" }]]);
  assert.match(thin(folder, built, elsewhere, { node, seen: [{ scripts }] }).wrong[0], /name nothing of src/);
});

test("what Tisty copied from its own is named and left out of the count, and its neighbours are not", () => {
  const { folder, built, scripts } = measured("copies");
  write(folder, { "src/studio/draw.ts": "own();\nleft();\n", "src/studios.ts": "left();\n" });
  const maps = new Map([["view.js", { sources: ["../src/view.ts", "../src/studio/draw.ts", "../src/studios.ts"], mappings: "AAAA,MCAA,OCAA" }]]);
  const node = new Map([["unit", new Map()]]);
  const told = (copies) => thin(folder, built, maps, { node, seen: [{ scripts }] }, copies).told;
  assert.match(told([])[0], /^\d+ % of the 3 lines/);
  assert.match(told(["src/studio"])[0], /^src\/studio\/ is a copy of Tisty's own code/);
  assert.match(told(["src/studio"])[1], /^\d+ % of the 2 lines/);
  const wrong = (copies) => thin(folder, built, maps, { node, seen: [{ scripts }] }, copies).wrong[0];
  assert.match(wrong(["src/studio/"]), /names src\/studio\/ in tistyCopies, and nothing of it goes/);
});

const LEAVES = `
import { isPlacing, made, place } from "./draw.js";
const told = [];
const box = (name) => made("textarea", { ariaLabel: name, onblur: () => told.push([name, isPlacing()]) });
const [first, second] = [box("first"), box("second")];
place(document.body, [first, second]);
window.takeSecond = () => {
  place(document.body, [first]);
  return [...told, isPlacing()];
};`;

test("a page tells the focus that place took from the one the person took", async () => {
  const draw = stripTypeScriptTypes(readFileSync(new URL("../npm/create-plugin/template/sdk/draw.ts", import.meta.url), "utf8"));
  const { built, told } = packed("leaves", { ...view(), "view.html": page(`<script type="module" src="./leaves.js"></script>`), "draw.js": draw, "leaves.js": LEAVES });
  const mine = await simulated({ built, told });
  try {
    const { frame, said } = await mine.open("view.html");
    await frame.getByLabel("first").click();
    await frame.getByLabel("second").click();
    assert.deepEqual(await frame.evaluate(() => window.takeSecond()), [["first", false], ["second", true], false], [...said].join("; "));
  } finally {
    await mine.close();
  }
});

test("a field to look for something asks to be left as it is written, and takes what any field does", async () => {
  const draw = stripTypeScriptTypes(readFileSync(new URL("../npm/create-plugin/template/sdk/draw.ts", import.meta.url), "utf8"));
  const asks = 'import { searchField } from "./draw.js";\ndocument.body.append(searchField({ placeholder: "Find", value: "pan" }));';
  const { built, told } = packed("looks for", { ...view(), "view.html": page(`<script type="module" src="./asks.js"></script>`), "draw.js": draw, "asks.js": asks });
  const mine = await simulated({ built, told });
  try {
    const field = (await mine.open("view.html")).frame.getByRole("searchbox");
    const said = await field.evaluate((one) => [one.value, one.placeholder, ...["autocorrect", "autocapitalize", "spellcheck"].map((name) => one.getAttribute(name))]);
    assert.deepEqual(said, ["pan", "Find", "off", "off", "false"]);
  } finally {
    await mine.close();
  }
});

test("an address that is no address is one the plugin does not have, and the tests go on", async () => {
  const { built, told } = packed("strays", view());
  const mine = await simulated({ built, told });
  try {
    const { frame } = await mine.open("view.html");
    await frame.evaluate(() => fetch(new URL("100%.png", document.baseURI)).catch(() => {}));
    assert.ok((await mine.open("view.html")).loaded);
  } finally {
    await mine.close();
  }
});

test("a page opens as large as Tisty shows it, and a sheet on the document the test says, or on none, and a view beside the one it says", async () => {
  const views = [{ id: "open", entry: "view.html" }];
  const sheets = [
    { kind: "diary", entry: "days.html", layout: "days" },
    { kind: "shown/wall", entry: "wall.html", layout: "own" },
  ];
  const blocks = [{ language: "shown", entry: "block.html", window: "window.html" }];
  const says = 'window.addEventListener("message", ({ data }) => { if (data.kind === "hello") [document.title, document.body.dataset.near, document.body.dataset.size] = [JSON.stringify([data.sheet?.doc, data.sheet?.title]), String(data.near), JSON.stringify([innerWidth, innerHeight])]; });';
  const { built, told } = packed("shown", { ...view(says), "days.html": page(), "wall.html": page(), "block.html": page(), "window.html": page() }, { views, sheets, blocks });
  const mine = await simulated({ built, told: { ...told, permissions: [{ id: "docs.read" }] } });
  const shown = async (entry, how) => {
    const { frame } = await mine.open(entry, how);
    const size = await frame.evaluate(() => [innerWidth, innerHeight]);
    assert.deepEqual(JSON.parse(await frame.evaluate(() => document.body.dataset.size)), size, `${entry} had its size when Tisty spoke to it`);
    return { size, says: JSON.parse(await frame.title()) };
  };
  const LARGE = [1040, 676];
  try {
    for (const entry of ["view.html", "wall.html", "window.html"]) assert.deepEqual((await shown(entry)).size, LARGE, entry);
    for (const entry of ["days.html", "block.html"]) assert.notDeepEqual((await shown(entry)).size, LARGE, entry);
    assert.deepEqual((await shown("days.html", { sheet: { doc: null } })).says, [null, null]);
    assert.deepEqual((await shown("days.html")).says, ["2026-01-01-sheet.md", "Sheet"]);
    await assert.rejects(mine.open("view.html", { sheet: { doc: null } }), /view\.html is not the page of a sheet/);
    const { frame } = await mine.open("view.html", { near: "2026-01-01-trip.md" });
    assert.equal(await frame.evaluate(() => document.body.dataset.near), "2026-01-01-trip.md");
    await assert.rejects(mine.open("wall.html", { near: "2026-01-01-trip.md" }), /wall\.html is not the page of a view/);
  } finally {
    await mine.close();
  }
});

test("an author's test says which document its sheet shows, and asks what the page called", async (t) => {
  const says = 'window.addEventListener("message", ({ data, ports: [port] }) => { document.title = String(data.sheet?.doc); port?.postMessage(JSON.stringify({ jsonrpc: "2.0", id: 1, method: "ui.copy", params: { text: "a" } })); });';
  const files = { "sheet.html": page(), "view.js": ANSWERS + says };
  const built = packageOf("an author's sheet/package", { manifest: { permissions: [SHOWS], contributes: { sheets: [SHEET] } }, files });
  const from = process.cwd();
  process.chdir(dirname(built));
  try {
    const mine = await tisty(t);
    const frame = await mine.open("sheet.html", { sheet: { doc: null } });
    assert.equal(await frame.title(), "null");
    await eventually(() => mine.asked("ui.copy").length === 1, "the page asks to copy");
    assert.deepEqual([mine.asked("ui.copy")[0].args, mine.asked("ui.open")], [{ text: "a" }, []]);
  } finally {
    process.chdir(from);
  }
});

test("what comes a moment later is waited for, and what never comes is told by its name", async () => {
  let looks = 0;
  await eventually(() => ++looks === 3, "it is looked at three times");
  assert.equal(looks, 3);
  mock.timers.enable({ apis: ["setTimeout"] });
  try {
    // One never is so, and the other waits for good by itself.
    for (const isSo of [() => false, () => new Promise(() => {})]) {
      const never = assert.rejects(eventually(isSo, "the task is added"), /it never came to be that the task is added/);
      mock.timers.tick(5_000);
      await never;
    }
  } finally {
    mock.timers.reset();
  }
});

const BORROWS = `import(new URL("@uses/mermaid@13/library.js", document.baseURI)).then(({ default: lent }) => lent.render("a", "b")).then(({ svg }) => { document.body.innerHTML = svg; }, () => { document.body.textContent = "none"; });`;

test("a view in index.html is one page, and what runs its commands another", async (t) => {
  const says = `window.addEventListener("message", ({ data }) => { if (data.kind === "hello") document.title = data.page; });`;
  const manifest = { permissions: asks("ui.views", "ui.commands"), contributes: { views: [{ id: "open", title: "Open", icon: "list", entry: "index.html" }], commands: [{ id: "go", title: "Go" }] } };
  const built = packageOf("index-is-a-view/package", { manifest, files: { "index.html": page(), "view.js": ANSWERS + says } });
  const from = process.cwd();
  process.chdir(dirname(built));
  try {
    const mine = await tisty(t);
    assert.ok(await mine.command("go"));
    const [shown, behind, again] = [await mine.open("index.html"), await mine.open("index.html", { page: "main" }), await mine.open("index.html", { page: "main" })];
    assert.deepEqual([await shown.title(), await behind.title()], ["view", "main"]);
    assert.equal(behind, again, "the page that runs the commands is one");
  } finally {
    process.chdir(from);
  }
});

test("a library Tisty lends is there for the plugin that declares it: enough to open, or the one the test gives", async () => {
  const lent = write(join(scratch, "lent"), { "library.js": 'export { default } from "./chunk.js";', "chunk.js": 'export default { render: async () => ({ svg: "<svg id=real></svg>" }) };' });
  const drawn = async (name, uses, how) => {
    const { built, told } = packed(name, { ...view(BORROWS), "manifest.json": JSON.stringify({ uses }) });
    const mine = await simulated({ built, told, ...how });
    const { frame } = await mine.open("view.html");
    await frame.waitForFunction(() => document.body.innerHTML !== "");
    const said = await frame.evaluate(() => document.querySelector("svg")?.outerHTML ?? document.body.textContent);
    await mine.close();
    return said;
  };
  assert.match(await drawn("lends", ["mermaid@13"]), /<svg[^>]*viewBox/);
  assert.match(await drawn("lends-real", ["mermaid@13"], { uses: { "mermaid@13": join(lent, "library.js") } }), /id="real"/);
  await assert.rejects(drawn("undeclared", [], { uses: { "mermaid@13": join(lent, "library.js") } }), /does not declare mermaid@13/);
});

test("what Node ran is told only of src/", () => {
  const folder = write(join(scratch, "in-node"), { "src/a.ts": "", "tests/a.test.ts": "" });
  const functions = [{ ranges: [range(0, 1, 1)] }];
  const url = (name) => pathToFileURL(join(folder, name)).href;
  const result = [url("src/a.ts"), url("tests/a.test.ts"), url("src/gone.ts"), "node:fs"].map((one) => ({ url: one, functions }));
  write(folder, { "seen/one.json": JSON.stringify({ result }) });
  assert.deepEqual([...ranInNode(folder, join(folder, "seen"))], [["src/a.ts", [functions]]]);
  assert.deepEqual([...ranInNode(folder, join(folder, "nowhere"))], []);
});

test("lines one after another are told as one", () => {
  assert.equal(together([3, 4, 5, 9]), "3-5, 9");
  assert.equal(together([]), "");
});

const builtWith = async (name, files, more = {}) => {
  const folder = write(join(scratch, name), files);
  const built = join(folder, "package");
  await build({
    root: join(folder, "src"),
    configFile: false,
    logLevel: "error",
    build: { outDir: built, target: "es2022", modulePreload: false, sourcemap: "hidden", ...more, rolldownOptions: { input: join(folder, "src/view.html"), external: ["react/jsx-runtime"] } },
  });
  if (files["package/view.html"]) write(folder, { "package/view.html": files["package/view.html"] });
  const pages = readdirSync(built, { recursive: true }).filter((one) => one.endsWith(".html"));
  return formsIn(folder, built, pages, mapsOf(built));
};
const loads = (body = "") => `<!doctype html>\n<title>x</title>\n${body}<script type="module" src="./view.tsx"></script>`;

test("a form is told where the plugin's own code or page makes it, however it writes it", async () => {
  const code = `import { list } from "./list";
import { made } from "./made";
export const page = () => (
  <form>
    <input />
  </form>
);
document.body.innerHTML = list("a") + made().tagName + page();
document.body.append(\`
  <main>
    <form action="x"></form>
  </main>\`);
`;
  const said = await builtWith("forms-own", {
    "src/view.html": loads(`<!-- a <form> here is only told of -->\n<form>\n<p>one</p></form>\n<button class="go" type=submit>Go</button>\n`),
    "src/view.tsx": code,
    "src/list.ts": "export const list = (one: string) => `<form class=\"${one}\"><p></p></form>`;\n",
    "src/made.ts": 'export const made = () =>\n  document.createElement("form");\n',
  });
  assert.deepEqual(said, ["src/list.ts:1", "src/made.ts:2", "src/view.html:4", "src/view.html:6", "src/view.tsx:11", "src/view.tsx:4"]);
});

test("a form is not told when a library makes it, when it is only a word, or when a button does the work by hand", async () => {
  const said = await builtWith("forms-none", {
    "src/view.html": loads(`<!-- <form> -->\n<button type="button" id="submit">Go</button><formula-row></formula-row>\n`),
    "src/view.tsx": `import { clean } from "library";
// A <form> would do nothing here.
const tell = (kind: string, more: object | null) => document.title = kind + JSON.stringify(more);
tell("form", { type: "submit" });
tell("form", null);
tell("Use no <form> here, it does nothing", document.querySelector("form"));
document.body.append(clean("form"));
`,
    "node_modules/library/package.json": '{ "name": "library", "version": "1.0.0", "main": "index.js", "type": "module" }',
    "node_modules/library/index.js": 'export const clean = (one) => one + document.createElement("form").tagName + "<form></form>";\n',
  });
  assert.deepEqual(said, []);
});

test("a form the build puts in a page is told in the package, where it is", async () => {
  const said = await builtWith("forms-put", {
    "src/view.html": loads("<main></main>\n"),
    "src/view.tsx": 'document.title = "x";\n',
    "package/view.html": loads("<main>\n<form></form></main>\n"),
  });
  assert.deepEqual(said, ["package/view.html:4"]);
});

test("a remark the build leaves in the code is no form, and the form beside it is", async () => {
  const code = `/** Draws a <form> by hand,
 * with no <form> at all. */
export function one() { return document.title; }
/** Draws a real one. */
export function two() { return "/* " + "<form></form>" + " */"; }
Object.assign(globalThis, { one, two });
`;
  const said = await builtWith("forms-remarks", { "src/view.html": loads(), "src/view.tsx": code }, { minify: false });
  assert.ok(readFileSync(join(scratch, "forms-remarks/package/assets", readdirSync(join(scratch, "forms-remarks/package/assets")).find((one) => one.endsWith(".js"))), "utf8").includes("Draws a <form>"));
  assert.deepEqual(said, ["src/view.tsx:5"]);
});

test("a form is a warning with its way out, and never what makes the check fail", () => {
  assert.deepEqual(dead([]), []);
  const [warned] = dead(["src/view.tsx:4"]);
  assert.match(warned, /type="button".*src\/view\.tsx:4$/);
  const { said, code } = ended({ failed: [], unchecked: [], warned: [warned] });
  assert.equal(code, 0);
  assert.equal(said, `!  ${warned}\nok the plugin is ready`);
  assert.ok(ended({ failed: ["x"], unchecked: [], warned: [warned] }).said.startsWith(`!  ${warned}`));
});

const SENDS = `const say = (one) => document.body.append(\`[\${one}]\`);
document.addEventListener("submit", () => say("sent"));
document.querySelector("button").addEventListener("click", () => say("clicked"));`;

test("a form in Tisty's isolation never sends, and the browser says why in its console", async () => {
  const { built, told } = packed("page-form", { "view.html": page("<form><input><button>Go</button></form>"), "view.js": ANSWERS + SENDS });
  const mine = await simulated({ built, told });
  const { frame, said } = await mine.open("view.html");
  await frame.getByRole("button").click();
  await frame.getByRole("textbox").press("Enter");
  await frame.getByText("[clicked][clicked]").waitFor({ timeout: 5000 });
  assert.equal(await frame.getByText("[sent]").count(), 0);
  assert.ok([...said].some((one) => /Blocked form submission/.test(one)), [...said].join());
  await mine.close();
});

test("a kind of test that touches nothing of the plugin is told", () => {
  const seen = [{ test: "tests/integration/a.test.ts", opened: ["view.html"], calls: [] }];
  assert.deepEqual(idle({ node: new Map([["unit", new Map([["src/a.ts", []]])]]), seen }), [
    "tests/e2e/ opens no page of the plugin in the simulated Tisty",
  ]);
  assert.match(idle({ node: new Map([["unit", new Map()]]), seen })[0], /tests\/unit\/ runs nothing of src\//);
});

test("each call has to be seen answered and denied, and by the integration tests", () => {
  const by = (kind, ...calls) => ({ test: `tests/${kind}/a.test.ts`, calls: calls.map(([method, refused]) => ({ method, refused })) });
  const both = by("integration", ["tasks.list", null], ["tasks.list", "denied"]);
  assert.deepEqual(oneWay(calling("tasks.list"), told(["tasks.read"]), [both]), []);
  assert.deepEqual(oneWay(calling("tasks.list"), told(["tasks.read"]), [by("e2e", ["tasks.list", null], ["tasks.list", "denied"])]).length, 2);
  assert.deepEqual(oneWay(calling("linked.ask"), told(["linked.status", "linked.read"]), [by("integration", ["linked.ask", null], ["linked.ask", "full"])]), [
    "tests/integration/ never has linked.ask denied: open the plugin without linked.status and linked.read",
  ]);
  assert.deepEqual(oneWay(calling("permissions.check"), told([]), [by("integration", ["permissions.check", null])]), []);
});

const ORDERED = {
  "src/index.html": "",
  "src/index.ts": 'import { onCommands } from "../sdk/bridge.ts";\nimport { add } from "./handlers/add.ts";\n',
  "src/view.html": "",
  "src/view.ts": 'import { draw } from "./ui/list.ts";\nimport "../sdk/look.css";\n',
  "src/handlers/add.ts": 'import { create } from "../api/tasks.ts";\nimport { words } from "../words/index.ts";\n',
  "src/api/tasks.ts": 'import type { TaskCard } from "tisty-api";\nimport { call } from "../../sdk/bridge.ts";\n',
  "src/ui/list.ts": 'import { sorted } from "../core/sorted.ts";\nimport "./list.css";\n',
  "src/core/sorted.ts": 'import type { TaskCard } from "tisty-api";\nimport Sigma from "sigma";\n',
  "src/words/index.ts": "",
};
const OPENS_VIEW = { contributes: { views: [{ id: "open", entry: "view.html" }] } };

test("a plugin with each part in its place has nothing out of order", () => {
  assert.deepEqual(disordered(write(join(scratch, "ordered"), ORDERED), OPENS_VIEW), []);
});

test("a part that takes from where it may not is told, with where it may", () => {
  const folder = write(join(scratch, "crossed"), {
    ...ORDERED,
    "src/ui/list.ts": 'import { create } from "../api/tasks.ts";\nimport { call } from "../../sdk/bridge.ts";\n',
    "src/core/sorted.ts": 'import { words } from "../words/index.ts";\n',
    "src/handlers/add.ts": 'import { draw } from "../view.ts";\n',
  });
  assert.deepEqual(disordered(folder, OPENS_VIEW), [
    "src/core/sorted.ts takes ../words/index.ts, and src/core/ takes only from core/",
    "src/handlers/add.ts takes ../view.ts, and src/handlers/ takes only from handlers/, api/, core/, words/, sdk/",
    "src/ui/list.ts takes ../api/tasks.ts, and src/ui/ takes only from ui/, core/, words/, sdk/draw.ts, sdk/keys.ts",
    "src/ui/list.ts takes ../../sdk/bridge.ts, and src/ui/ takes only from ui/, core/, words/, sdk/draw.ts, sdk/keys.ts",
  ]);
});

test("a page takes its own stylesheet, a layer may be named by its folder, and a handler may decline", () => {
  const folder = write(join(scratch, "allowed"), {
    ...ORDERED,
    "src/view.css": "",
    "src/view.ts": 'import "./view.css";\nimport { sorted } from "./core";\n',
    "src/ui/list.ts": 'import { sorted } from "../core";\nimport { place } from "../../sdk/draw.ts";\nimport { modKey } from "../../sdk/keys";\n',
    "src/handlers/add.ts": 'import { decline, Refused } from "../../sdk/bridge.ts";\n',
  });
  assert.deepEqual(disordered(folder, OPENS_VIEW), []);
});

test("only api/ asks Tisty by the name of a call", () => {
  const folder = write(join(scratch, "calls"), {
    ...ORDERED,
    "src/handlers/add.ts": 'import {\n  Refused,\n  call,\n} from "../../sdk/bridge.ts";\n',
    "src/index.ts": 'import { call as ask } from "../sdk/bridge";\n',
  });
  const wrong = disordered(folder, OPENS_VIEW);
  assert.equal(wrong.length, 2);
  for (const one of wrong) assert.match(one, /takes call from sdk\/, which only src\/api\/ may/);
});

test("call is taken by no other way, and api/ hands it on to nobody", () => {
  const folder = write(join(scratch, "calls beside"), {
    ...ORDERED,
    "src/view.ts": 'import { call } from "../sdk/bridge.js";\n',
    "src/handlers/say.ts": 'import * as tisty from "../../sdk/bridge.ts";\n',
    "src/index.ts": 'const { call } = await import("../sdk/bridge.ts");\n',
    "src/handlers/add.ts": 'export { call } from "../../sdk/bridge.ts";\n',
    "src/api/tasks.ts": 'import * as tisty from "../../sdk/bridge.ts";\nexport * from "../../sdk/bridge.ts";\n',
    "src/api/docs.ts": 'export const a = 1\nimport { call } from "../../sdk/bridge.ts";\nexport { Refused, saidOf } from "../../sdk/bridge.ts";\n',
  });
  assert.deepEqual(
    disordered(folder, OPENS_VIEW).map((one) => one.split(" from sdk/")[0]),
    ["src/api/tasks.ts hands on call", "src/handlers/add.ts hands on call", "src/handlers/say.ts takes call", "src/index.ts takes call", "src/view.ts takes call"],
  );
});

test("core/ knows nothing of the screen, and may read a document, take a library or say either word", () => {
  const folder = write(join(scratch, "on screen"), {
    ...ORDERED,
    "src/core/drawn.ts": 'export const wide = () => window.innerWidth;\nwatch(document);\nexport const lang = () => document.documentElement.lang;\n',
    "src/core/part.ts": 'import { useMemo } from "react";\n',
    "src/core/title.ts": '// As document.title does.\nexport const titleOf = (document: Doc) => document.title;\nexport const said = "This document. Try window. again";\nexport const page = (doc: Doc) => doc.document.title;\n',
    "src/core/spans.ts": "const window = { start: 1 };\nexport const from = window.start;\nexport const all = (docs: Doc[]) => docs.map((document) => document.id);\n",
    "src/core/pairs.ts": "let document;\nexport const starts = (all: Pair[]) => all.map(([name, window]) => window.start);\nexport const first = (docs: Doc[]) => { [document] = docs; return document.title; };\n",
  });
  assert.deepEqual(
    disordered(folder, OPENS_VIEW).map((one) => one.split(", and ")[0]),
    ["src/core/drawn.ts takes document", "src/core/drawn.ts takes window", "src/core/part.ts takes react"],
  );
});

test("the notices carry each library and what was copied by hand, the same on any system", () => {
  const one = (name, files) => Object.fromEntries(Object.entries(files).map(([file, text]) => [`node_modules/${name}/${file}`, text]));
  const packages = { "": {}, "node_modules/zod": { version: "4.0.0" }, "node_modules/@a/b": { version: "1.0.0" }, "node_modules/vite": { version: "8.0.0", dev: true } };
  const files = {
    "package-lock.json": JSON.stringify({ packages }),
    ...one("zod", { LICENSE: "MIT of zod\r\n" }),
    ...one("@a/b", { "package.json": "{}" }),
  };
  const lacking = write(join(scratch, "no licence"), files);
  assert.throws(() => noticesOf(lacking), /@a\/b ships no licence file to carry: write its licence in @a-b-notice\.txt/);
  const folder = write(join(scratch, "notices"), { ...files, "@a-b-notice.txt": "MIT of b\r\n", "icons-notice.txt": "ISC of the icons\n" });
  assert.equal(noticesOf(folder), "zod 4.0.0\n\nMIT of zod\n\n---\n\nMIT of b\n\n---\n\nISC of the icons\n");
  assert.equal(noticesOf(write(join(scratch, "no notices"), { "package-lock.json": JSON.stringify({ packages: { "": {} } }) })), "");
});

test("a test that hangs is stopped and fails its kind, and the other kinds still run", () => {
  const quick = `import { test } from "node:test";\ntest("quick", () => {});`;
  const hung = `import { test } from "node:test";
test("hung", (t) => {
  const beats = setInterval(() => {}, 50);
  t.after(() => clearInterval(beats));
  return new Promise(() => {});
});`;
  const folder = write(join(scratch, "hung"), {
    "tests/unit/quick.test.mjs": quick,
    "tests/integration/hung.test.mjs": hung,
    "tests/e2e/quick.test.mjs": quick,
  });
  assert.deepEqual(tested(folder, 3000).failed, ["tests/integration/ failed"]);
});

test("files of tests whose processes took the same number keep each what it saw", () => {
  const built = packageOf("numbered/package", { manifest: { permissions: [SHOWS], contributes: { sheets: [SHEET] } }, files: { "sheet.html": page(), "view.js": ANSWERS } });
  const kit = JSON.stringify(new URL("../npm/create-plugin/template/sdk/simulated.mjs", import.meta.url).href);
  const opens = `import { test } from "node:test";\nimport { tisty } from ${kit};\ntest("it opens", async (t) => { await (await tisty(t)).open("sheet.html"); });`;
  const names = ["tests/e2e/four.test.mjs", "tests/integration/one.test.mjs", "tests/integration/two.test.mjs", "tests/unit/three.test.mjs"];
  const folder = write(dirname(built), { "same.mjs": 'Object.defineProperty(process, "pid", { value: 4242 });', ...Object.fromEntries(names.map((name) => [name, opens])) });
  const before = process.env.NODE_OPTIONS;
  process.env.NODE_OPTIONS = `--import=${pathToFileURL(join(folder, "same.mjs")).href}`;
  try {
    const { failed, seen } = tested(folder);
    assert.deepEqual(failed, []);
    assert.deepEqual(seen.map((one) => one.test).sort(), names);
  } finally {
    if (before === undefined) delete process.env.NODE_OPTIONS;
    else process.env.NODE_OPTIONS = before;
  }
});

test("the notices carry every text a library's licence comes in, and nothing that is code or a folder", () => {
  const lock = JSON.stringify({ packages: { "": {}, "node_modules/two": { version: "1.0.0" } } });
  const its = (files) => Object.fromEntries(Object.entries(files).map(([name, text]) => [`node_modules/two/${name}`, text]));
  const folder = write(join(scratch, "every text"), {
    "package-lock.json": lock,
    ...its({ "ART.md": "terms", "LICENSE-APACHE": "Apache", "LICENSE-MIT": "MIT\r\n", NOTICE: "by them", "license.js": "code", "license.d.ts": "code", "LICENSES/x.txt": "x", "noticeable.md": "no", "README.md": "no" }),
  });
  assert.equal(noticesOf(folder), "two 1.0.0\n\nApache\n\nMIT\n\nterms\n\nby them\n");
  const bare = write(join(scratch, "only the terms"), { "package-lock.json": lock, ...its({ "ART.md": "terms" }) });
  assert.throws(() => noticesOf(bare), /two ships no licence file/);
});

test("the notices take only a package installed in node_modules, and name the key that is not one", () => {
  const root = join(scratch, "named keys");
  const folder = join(root, "plugin");
  const places = ["../away", "away", "packages/own", "node_modules", "node_modules/@a"];
  write(folder, Object.fromEntries(places.map((place) => [`${place}/LICENSE`, "MIT"])));
  const keys = ["node_modules/../../away", "../away", "packages/own", "/away", "C:/away", "node_modules/a\\..\\..\\..\\away", "node_modules/a/../../away", "node_modules/.", "node_modules/@a"];
  for (const key of keys) {
    write(folder, { "package-lock.json": JSON.stringify({ packages: { "": {}, [key]: { version: "1.0.0" } } }) });
    assert.throws(() => noticesOf(folder), { message: `package-lock.json names ${key}, which is not a package in node_modules/` }, key);
  }
});

test("the notices read a package nested under another, scoped or not", () => {
  const packages = { "": {}, "node_modules/a/node_modules/@b/c": { version: "2.0.0" } };
  const folder = write(join(scratch, "nested"), { "package-lock.json": JSON.stringify({ packages }), "node_modules/a/node_modules/@b/c/LICENSE": "MIT of c" });
  assert.equal(noticesOf(folder), "@b/c 2.0.0\n\nMIT of c\n");
});

const lockOf = (key) => JSON.stringify({ packages: { "": {}, [key]: { version: "1.0.0" } } });
const outOf = (name) => ({ message: `${name} leads out of the folder of the plugin` });

test("the notices follow a linked folder only while it stays in the folder of the plugin", () => {
  const linked = (name, key, link, held) => {
    const folder = write(join(scratch, name, "plugin"), { "package-lock.json": lockOf(key) });
    const away = write(join(scratch, name, "away"), { [held]: "MIT from away" });
    mkdirSync(dirname(join(folder, link)), { recursive: true });
    symlinkSync(away, join(folder, link), "junction");
    return folder;
  };
  const cases = [
    ["linked package", "node_modules/x", "node_modules/x", "LICENSE"],
    ["linked scope", "node_modules/@s/y", "node_modules/@s", "y/LICENSE"],
    ["linked modules", "node_modules/x", "node_modules", "x/LICENSE"],
  ];
  for (const [name, key, link, held] of cases) assert.throws(() => noticesOf(linked(name, key, link, held)), outOf(key), name);
  const folder = write(join(scratch, "linked within"), { "package-lock.json": lockOf("node_modules/x"), "vendor/x/LICENSE": "MIT of x" });
  mkdirSync(join(folder, "node_modules"));
  symlinkSync(join(folder, "vendor/x"), join(folder, "node_modules/x"), "junction");
  symlinkSync(join(folder, "vendor"), join(folder, "vendor/x/LICENSES"), "junction");
  assert.equal(noticesOf(folder), "x 1.0.0\n\nMIT of x\n");
});

test("the notices read no linked file that leads out of the folder of the plugin", (t) => {
  const away = join(write(join(scratch, "linked files/away"), { "text.txt": "MIT from away" }), "text.txt");
  const licence = write(join(scratch, "linked files/licence"), { "package-lock.json": lockOf("node_modules/x"), "node_modules/x/package.json": "{}" });
  const byHand = write(join(scratch, "linked files/by hand"), { "package-lock.json": JSON.stringify({ packages: { "": {} } }) });
  try {
    symlinkSync(away, join(licence, "node_modules/x/LICENSE"), "file");
    symlinkSync(away, join(byHand, "z-notice.txt"), "file");
  } catch (error) {
    if (error.code !== "EPERM") throw error;
    t.skip("this system lets no file be linked without more rights (EPERM)");
    return;
  }
  assert.throws(() => noticesOf(licence), outOf("node_modules/x/LICENSE"));
  assert.throws(() => noticesOf(byHand), outOf("z-notice.txt"));
});

const copied = (name, vite = "export const build = async () => {};") => {
  const template = join(ROOT, "npm/create-plugin/template");
  const folder = join(scratch, "built", name, "plugin");
  for (const one of ["build.mjs", "sdk", "src", "locales", "manifest.json", "LICENSE", "README.md", "package-lock.json", "package.json"]) cpSync(join(template, one), join(folder, one), { recursive: true });
  return write(folder, { "node_modules/vite/package.json": `{ "type": "module", "exports": "./index.js" }`, "node_modules/vite/index.js": vite });
};

test("the build of the template stops at a link that leads out of the folder of the plugin", () => {
  const built = (folder) => spawnSync(process.execPath, ["build.mjs"], { cwd: folder, encoding: "utf8" });
  const movedAway = (folder, name) => {
    const away = join(folder, "../away");
    cpSync(join(folder, name), away, { recursive: true });
    rmSync(join(folder, name), { recursive: true });
    symlinkSync(away, join(folder, name), "junction");
    return folder;
  };
  const plain = copied("untouched");
  const ran = built(plain);
  assert.equal(ran.status, 0, ran.stderr);
  assert.ok(existsSync(join(plain, "package/manifest.json")));
  assert.ok(!existsSync(join(plain, "package/NOTICES.txt")));
  for (const name of ["locales", "src/ui"]) {
    const said = built(movedAway(copied(name.replace("/", " ")), name));
    assert.notEqual(said.status, 0, name);
    assert.match(said.stderr, /leads out of the folder of the plugin/, name);
  }
  const kit = copied("sdk");
  symlinkSync(write(join(kit, "../away"), { "look.css": "" }), join(kit, "sdk/more"), "junction");
  assert.match(built(kit).stderr, /sdk\/more leads out of the folder of the plugin/);
  const folder = copied("package");
  const away = write(join(folder, "../away"), { "sentinel.txt": "kept" });
  symlinkSync(away, join(folder, "package"), "junction");
  const said = built(folder);
  assert.notEqual(said.status, 0);
  assert.match(said.stderr, /leads out of the folder of the plugin/);
  assert.deepEqual(readdirSync(away), ["sentinel.txt"]);
});

test("the build of the template stops at a file outside the folder of the plugin that a url of CSS, an element, a new URL, an import or a worker names", async () => {
  const locked = JSON.parse(readFileSync(join(ROOT, "npm/create-plugin/template/package-lock.json"), "utf8"));
  assert.equal(version, locked.packages["node_modules/vite"].version);
  const prepared = (name, files, edits) => {
    const folder = copied(`named by ${name}`, `export * from "${import.meta.resolve("vite")}";`);
    write(folder, files);
    for (const [file, from, to] of edits) write(folder, { [file]: readFileSync(join(folder, file), "utf8").replace(from, () => to) });
    return folder;
  };
  const ran = (folder) => promisify(execFile)(process.execPath, ["build.mjs"], { cwd: folder }).then(() => ({ status: 0, stderr: "" }), ({ code, stderr }) => ({ status: code, stderr }));
  const styled = (css) => [{ "src/more.css": css }, [["src/index.ts", /^/, 'import "./more.css";\n']]];
  const scripted = (code) => [{}, [["src/index.ts", /^/, code]]];
  const drawing = '<svg xmlns="http://www.w3.org/2000/svg"/>';
  const cases = {
    "a url of CSS": ["dot.svg", drawing, ...styled('body { background: url("../../beside/dot.svg"); }')],
    "an image of HTML": ["dot.svg", drawing, {}, [["src/view.html", "<body>", '<body><img src="../../beside/dot.svg" alt="" />']]],
    "a new URL": ["dot.svg", drawing, ...scripted('console.log(new URL("../../beside/dot.svg", import.meta.url).href);\n')],
    "an inline import": ["dot.svg", drawing, ...scripted('import dot from "../../beside/dot.svg?inline";\nconsole.log(dot);\n')],
    "a glob": ["words.txt", "words", ...scripted('console.log(import.meta.glob("../../beside/*.txt", { eager: true, query: "?raw" }));\n')],
    "a raw import": ["words.txt", "words", ...scripted('import words from "../../beside/words.txt?raw";\nconsole.log(words);\n')],
    "an import of a worker": [
      "more.ts",
      "export const more = 1;",
      { "src/worker.ts": 'import { more } from "../../beside/more.ts";\npostMessage(more);\n' },
      [["src/index.ts", /^/, 'new Worker(new URL("./worker.ts", import.meta.url), { type: "module" });\n']],
    ],
  };
  const inner = prepared("a file of its own", ...styled('body { background: url("./dot.svg"); }'));
  write(inner, { "src/dot.svg": drawing });
  const [clean, ...said] = await Promise.all([
    ran(inner),
    ...Object.entries(cases).map(([name, [file, text, files, edits]]) => {
      const folder = prepared(name, files, edits);
      write(join(folder, "../beside"), { [file]: text });
      return ran(folder);
    }),
  ]);
  assert.equal(clean.status, 0, clean.stderr);
  assert.ok(existsSync(join(inner, "package/dot.svg")));
  for (const [at, name] of Object.keys(cases).entries()) {
    assert.notEqual(said[at].status, 0, name);
    assert.match(said[at].stderr, /leads out of the folder of the plugin/, name);
  }
});

test("a shortcut finds its letter on a keyboard of another alphabet, and the Enter that chooses a word is told apart", async () => {
  const code = stripTypeScriptTypes(readFileSync(new URL("../npm/create-plugin/template/sdk/keys.ts", import.meta.url), "utf8"));
  const { isComposed, letterOf } = await import(`data:text/javascript,${encodeURIComponent(code)}`);
  const pressed = (key, code, altKey = false) => letterOf({ key, code, altKey });
  assert.deepEqual([pressed("S", "KeyS"), pressed("q", "KeyA"), pressed("ы", "KeyS")], ["s", "q", "s"]);
  assert.deepEqual([pressed("ß", "KeyS", true), pressed("ñ", "Semicolon"), pressed("Enter", "Enter"), pressed("1", "Digit1")], ["", "", "", ""]);
  assert.deepEqual([[true, 13], [false, 229], [false, 13]].map(([isComposing, keyCode]) => isComposed({ isComposing, keyCode })), [true, true, false]);
});

test("a folder of another name, code that is no page and a page nobody opens are told", () => {
  const folder = write(join(scratch, "loose"), { ...ORDERED, "src/utils/one.ts": "", "src/helper.ts": "", "src/old.html": "", "src/old.ts": "" });
  const wrong = disordered(folder, OPENS_VIEW);
  assert.equal(wrong.length, 3);
  assert.match(wrong[0], /^src\/utils\/ is not one of the folders/);
  assert.match(wrong[1], /^src\/helper\.ts is no page/);
  assert.match(wrong[2], /^src\/old\.html is a page that manifest\.json never opens/);
});

test("the changelog is read by version, with a date after it or not, and with what is commented left out", () => {
  const said = changesIn("# Changelog\r\n\r\nWords.\r\n- No version's.\r\n\r\n## 1.1.0 - 2026-12-24\r\n\r\n- One.\r\n  * Two.\r\n### More\r\n+ Three.\r\n\r\n<!--\r\n## 1.0.5\r\n- Hidden.\r\n-->\r\n## 1.0.0\r\nNo line.\r\n# Another\r\n- Out.\r\n");
  assert.deepEqual([...said], [["1.1.0", ["One.", "Two.", "Three."]], ["1.0.0", []]]);
  assert.deepEqual([...changesIn("##1.0.0\n- One.\n<!-- ## 1.0.0\n- Two.")], []);
});

test("from the second version on, what the changelog does not say of it is warned, and nothing is asked of the first", () => {
  const folder = (name, changelog) => write(join(scratch, `changes ${name}`), { "manifest.json": "{}", ...(changelog !== undefined && { "CHANGELOG.md": changelog }) });
  assert.deepEqual(untold(folder("none"), "1.0.0"), []);
  assert.deepEqual(untold(folder("first", "# Changelog\n\n## Unreleased\n- One.\n"), "1.0.0"), []);
  assert.deepEqual(untold(folder("told", "## 1.1.0\n- One.\n## 1.0.0\n- First.\n"), "1.1.0"), []);
  for (const [name, text] of [["older", "## 1.0.0\n- First.\n"], ["empty", "## 1.1.0\n## 1.0.0\n- First.\n"], ["longer", "## 1.1.0-beta\n- One.\n"]]) {
    const [said, ...more] = untold(folder(name, text), "1.1.0");
    assert.match(said, /does not say what changes in 1\.1\.0: add "## 1\.1\.0"/, name);
    assert.deepEqual(more, []);
  }
});

test("with no changelog, the tags of its own repository tell a second version", () => {
  const folder = write(join(scratch, "changes tagged"), { "manifest.json": "{}" });
  const git = (...args) => assert.equal(spawnSync("git", ["-c", "user.name=a", "-c", "user.email=a@a", "-c", "commit.gpgsign=false", "-c", "tag.gpgsign=false", "-c", "core.hooksPath=/dev/null", ...args], { cwd: folder }).status, 0, args[0]);
  git("init", "-q");
  git("commit", "-q", "--allow-empty", "-m", "one");
  git("tag", "v1.1.0");
  assert.deepEqual(untold(folder, "1.1.0"), []);
  git("tag", "v1.0.0");
  assert.equal(untold(folder, "1.1.0").length, 1);
  const inside = write(join(folder, "inside"), { "manifest.json": "{}" });
  assert.deepEqual(untold(inside, "1.1.0"), []);
});

test("a manifest git keeps with the line endings of Windows is warned, and what it says to do mends it", () => {
  const folder = write(join(scratch, "endings"), { "manifest.json": '{\r\n  "id": "one"\r\n}\r\n' });
  const git = (...args) => {
    const said = spawnSync("git", ["-c", "core.autocrlf=false", "-c", "user.name=a", "-c", "user.email=a@a", "-c", "commit.gpgsign=false", "-c", "core.hooksPath=/dev/null", ...args], { cwd: folder, encoding: "utf8" });
    assert.equal(said.status, 0, said.stderr);
    return said.stdout;
  };
  assert.deepEqual(endedApart(folder), []);
  git("init", "-q");
  assert.deepEqual(endedApart(folder), []);
  git("add", ".");
  git("commit", "-q", "-m", "one");
  const [said, ...more] = endedApart(folder);
  assert.match(said, /line endings of Windows.*"\* text=auto eol=lf" in \.gitattributes, run git add --renormalize \./);
  assert.deepEqual(more, []);
  write(folder, { ".gitattributes": readFileSync(join(ROOT, "npm/create-plugin/template/.gitattributes"), "utf8") });
  git("add", "--renormalize", ".");
  assert.deepEqual(endedApart(folder), []);
  assert.equal(git("show", ":manifest.json"), '{\n  "id": "one"\n}\n');

  write(folder, { "manifest.json": '{\n  "id": "two"\r\n}\n' });
  rmSync(join(folder, ".gitattributes"));
  git("add", "manifest.json");
  assert.equal(endedApart(folder).length, 1);
});

const kitIn = (name, files) => {
  const kit = write(join(scratch, name), files);
  writeFileSync(join(kit, "kit.json"), JSON.stringify({ files: printsOf(kit) }));
  return kit;
};

test("a kit as Tisty left it is untouched, with its lines ended in either way", () => {
  const kit = kitIn("kit whole", { "bridge.ts": "one\ntwo\n" });
  assert.deepEqual(touched(kit), []);
  writeFileSync(join(kit, "bridge.ts"), "one\r\ntwo\r\n");
  writeFileSync(join(kit, ".DS_Store"), "Finder's");
  assert.deepEqual(touched(kit), []);
});

test("each file of the kit that was changed, taken away or added is told", () => {
  const kit = kitIn("kit touched", { "bridge.ts": "one", "line.ts": "two", "look.css": "three" });
  writeFileSync(join(kit, "bridge.ts"), "mine");
  rmSync(join(kit, "line.ts"));
  writeFileSync(join(kit, "own.ts"), "mine");
  const wrong = touched(kit);
  assert.equal(wrong.length, 3);
  assert.match(wrong[0], /^sdk\/bridge\.ts was changed/);
  assert.match(wrong[1], /^sdk\/line\.ts is missing/);
  assert.match(wrong[2], /^sdk\/own\.ts is not Tisty's/);
  rmSync(join(kit, "kit.json"));
  assert.match(touched(kit)[0], /^sdk\/kit\.json is not there/);
  writeFileSync(join(kit, "kit.json"), "<<<<<<< mine");
  assert.match(touched(kit)[0], /^sdk\/kit\.json is not there, or cannot be read/);
});

test("a plugin whose sdk/ was written in is refused, with the way back, and one as Tisty left it is not", () => {
  const folder = join(scratch, "written in");
  const kit = kitIn("written in/sdk", { "bridge.ts": "one", "line.ts": "two" });
  assert.deepEqual(rewritten(folder), []);
  writeFileSync(join(kit, "bridge.ts"), "mine");
  for (const name of ["own.ts", ".own.ts", ".DS_Store"]) writeFileSync(join(kit, name), "mine");
  const wrong = rewritten(folder);
  assert.deepEqual(wrong.map((one) => one.split(". ")[0]), ["sdk/.own.ts is not Tisty's", "sdk/bridge.ts was changed", "sdk/own.ts is not Tisty's"]);
  for (const one of wrong) assert.match(one, /goes in src\/.*npm run update -- --anyway/);
});

test("in sdk/ only a file may be named .DS_Store, and a link is never Tisty's", () => {
  const kit = kitIn("hidden in/sdk", { "bridge.ts": "one" });
  const away = join(kit, "../away");
  mkdirSync(away, { recursive: true });
  mkdirSync(join(kit, "inner"), { recursive: true });
  writeFileSync(join(kit, "inner/.DS_Store"), "Finder's");
  assert.deepEqual(touched(kit), []);
  mkdirSync(join(kit, ".DS_Store"));
  writeFileSync(join(kit, ".DS_Store/own.ts"), "mine");
  assert.deepEqual(touched(kit), ["sdk/.DS_Store/own.ts is not Tisty's"]);
  rmSync(join(kit, ".DS_Store"), { recursive: true });
  symlinkSync(away, join(kit, ".DS_Store"), "junction");
  symlinkSync(away, join(kit, "more"), "junction");
  assert.deepEqual(touched(kit), ["sdk/.DS_Store is not Tisty's", "sdk/more is not Tisty's"]);
});

test("the kit follows the newest version published with its major, and none while there is none", () => {
  const refs = ["1.2.0", "1.10.1", "1.10.0", "2.0.0"].map((one) => `abc\trefs/tags/plugin-api-v${one}`).join("\n");
  assert.equal(newest(refs, 1), "plugin-api-v1.10.1");
  assert.equal(newest(refs, 2), "plugin-api-v2.0.0");
  assert.equal(newest("abc\trefs/tags/v1.60.0\n", 1), undefined);
});

const inGit = (at, ...args) => {
  const said = spawnSync("git", ["-c", "user.name=t", "-c", "user.email=t@example.com", "-c", "commit.gpgsign=false", "-c", "tag.gpgsign=false", "-c", "core.hooksPath=", "-C", at, ...args], { encoding: "utf8" });
  assert.equal(said.status, 0, said.stderr);
};

const publishedKit = (name, files) => {
  const tisty = join(scratch, name);
  const kit = join(tisty, "npm/create-plugin/template/sdk");
  kitIn(`${name}/npm/create-plugin/template/sdk`, files);
  inGit(tisty, "init", "--quiet", "--initial-branch", "main");
  inGit(tisty, "config", "uploadpack.allowFilter", "true");
  const publish = (tag) => {
    inGit(tisty, "add", ".");
    inGit(tisty, "commit", "--quiet", "--allow-empty", "-m", tag ?? "main");
    if (tag) inGit(tisty, "tag", tag);
  };
  return { kit, publish, from: pathToFileURL(tisty).href };
};
const apiIs = (api) => JSON.stringify({ api });
const textOf = (kit, name = "bridge.ts") => readFileSync(join(kit, name), "utf8");

test("update brings the kit Tisty published, whatever its files, and says what it changed", () => {
  const { kit, publish, from } = publishedKit("tisty itself", { "rules.json": apiIs("1.1.0"), "bridge.ts": "new", "more.ts": "" });
  publish("plugin-api-v1.1.0");
  const mine = kitIn("mine/sdk", { "rules.json": apiIs("1.0.0"), "bridge.ts": "old", "gone.ts": "" });
  const [ref, changed] = ["plugin-api-v1.1.0", ["bridge.ts", "gone.ts", "kit.json", "more.ts", "rules.json"]];
  assert.deepEqual(updated(mine, { from, only: "look" }), { is: "behind", ref, changed });
  assert.equal(textOf(mine), "old");
  assert.deepEqual(updated(mine, { from }), { is: "brought", ref, changed });
  assert.deepEqual(printsOf(mine), printsOf(kit));
  assert.deepEqual(touched(mine), []);
  assert.deepEqual(updated(mine, { from }), { is: "current", ref });
});

test("update stops at a file of Tisty's the author wrote in, and never takes one of their own", () => {
  const { publish, from } = publishedKit("edited", { "rules.json": apiIs("1.1.0"), "bridge.ts": "new", "taken.ts": "new" });
  publish("plugin-api-v1.1.0");
  const mine = kitIn("by hand/sdk", { "rules.json": apiIs("1.0.0"), "bridge.ts": "old", "gone.ts": "" });
  const own = { "bridge.ts": "by hand", "taken.ts": "mine", "own.ts": "mine", ".notes.md": "mine" };
  write(mine, own);
  assert.deepEqual(updated(mine, { from }), { is: "edited", ref: "plugin-api-v1.1.0", edited: ["bridge.ts", "taken.ts"] });
  for (const [name, text] of Object.entries(own)) assert.equal(textOf(mine, name), text);

  assert.equal(updated(mine, { from, anyway: true }).is, "brought");
  assert.deepEqual(["bridge.ts", "taken.ts", "own.ts", ".notes.md"].map((name) => textOf(mine, name)), ["new", "new", "mine", "mine"]);
  assert.ok(!existsSync(join(mine, "gone.ts")));

  writeFileSync(join(mine, "bridge.ts"), "again");
  assert.deepEqual(updated(mine, { from }).edited, ["bridge.ts"]);
  rmSync(join(mine, "kit.json"));
  assert.deepEqual(updated(mine, { from }).edited, ["bridge.ts"]);
  assert.equal(updated(mine, { from, anyway: true }).is, "brought");
  assert.deepEqual(touched(mine), ["sdk/.notes.md is not Tisty's", "sdk/own.ts is not Tisty's"]);
});

test("a kit copied before its version was published is brought to the one that was", () => {
  const { publish, from } = publishedKit("early", { "rules.json": apiIs("1.0.0"), "bridge.ts": "published" });
  publish("plugin-api-v1.0.0");
  const mine = kitIn("copied/sdk", { "rules.json": apiIs("1.0.0"), "bridge.ts": "before" });
  assert.deepEqual(updated(mine, { from }), { is: "brought", ref: "plugin-api-v1.0.0", changed: ["bridge.ts", "kit.json"] });
  writeFileSync(join(mine, "kit.json"), "<<<<<<< mine");
  assert.deepEqual(updated(mine, { from }), { is: "brought", ref: "plugin-api-v1.0.0", changed: ["kit.json"] });
  assert.deepEqual(touched(mine), []);
});

test("update takes nothing from main: until a version is published it says so and touches nothing", () => {
  const { publish, from } = publishedKit("unpublished", { "rules.json": apiIs("1.5.0"), "bridge.ts": "of main" });
  publish();
  publish("plugin-api-v2.0.0");
  const mine = kitIn("alone/sdk", { "rules.json": apiIs("1.0.0"), "bridge.ts": "mine" });
  assert.deepEqual(updated(mine, { from, anyway: true }), { is: "unpublished", api: "1.0.0" });
  assert.equal(textOf(mine), "mine");
});

test("update never goes back to an older kit", () => {
  const { publish, from } = publishedKit("older", { "rules.json": apiIs("1.9.0"), "bridge.ts": "older" });
  publish("plugin-api-v1.9.0");
  const mine = kitIn("ahead/sdk", { "rules.json": apiIs("1.10.0"), "bridge.ts": "newer" });
  assert.deepEqual(updated(mine, { from, anyway: true }), { is: "ahead", ref: "plugin-api-v1.9.0" });
  assert.equal(textOf(mine), "newer");
});

test("update refuses a kit that did not come whole, and changes nothing", () => {
  const { kit, publish, from } = publishedKit("broken", { "rules.json": apiIs("1.1.0"), "bridge.ts": "new" });
  writeFileSync(join(kit, "bridge.ts"), "cut sho");
  publish("plugin-api-v1.1.0");
  const mine = kitIn("whole/sdk", { "rules.json": apiIs("1.0.0"), "bridge.ts": "old" });
  assert.throws(() => updated(mine, { from }), /did not come whole, and nothing was changed/);
  assert.equal(textOf(mine), "old");
});

test("an update that stops half way, at a file it cannot write, leaves everything as it was", () => {
  const mine = kitIn("half/sdk", { "bridge.ts": "old", "gone.ts": "old" });
  writeFileSync(join(mine, ".notes.md"), "mine");
  const theirs = kitIn("half-new", { "added.ts": "", "bridge.ts": "new", "z/stuck.ts": "new" });
  // A file where a folder has to go, which fails on the way in and on the way back.
  writeFileSync(join(mine, "z"), "mine");
  const before = printsOf(mine);
  assert.throws(() => replaced(mine, theirs, ["added.ts", "bridge.ts", "gone.ts", "z/stuck.ts"]), /\. sdk\/ is as it was$/);
  assert.deepEqual(printsOf(mine), before);
  assert.equal(textOf(mine, ".notes.md"), "mine");
});

test("run from a hook of git, update asks nothing of the author's repository", () => {
  const { publish, from } = publishedKit("hooked", { "rules.json": apiIs("1.1.0"), "bridge.ts": "new" });
  publish("plugin-api-v1.1.0");
  const author = join(scratch, "author");
  write(author, { "src/index.ts": "" });
  cpSync(fileURLToPath(new URL("../npm/create-plugin/template/sdk", import.meta.url)), join(author, "sdk"), { recursive: true });
  inGit(author, "init", "--quiet");
  const env = { ...process.env, GIT_DIR: join(author, ".git"), GIT_INDEX_FILE: join(author, ".git", "index") };
  const said = spawnSync(process.execPath, [join(author, "sdk", "update.mjs"), "--check", "--from", from], { cwd: author, encoding: "utf8", env });
  assert.equal(said.status, 0, said.stderr);
  assert.match(said.stdout, /sdk\/ is not the one of plugin-api-v1\.1\.0/);
  const sparse = spawnSync("git", ["-C", author, "config", "core.sparseCheckout"], { encoding: "utf8" });
  assert.equal(sparse.stdout.trim(), "");
});
