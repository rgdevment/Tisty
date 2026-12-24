import assert from "node:assert/strict";
import { existsSync, mkdirSync, mkdtempSync, readdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { after, test } from "node:test";
import { fileURLToPath, pathToFileURL } from "node:url";
import { build } from "vite";
import { atOdds, ended, judgedBy, misplaced, mistyped, named, rebuilt, unmatched, untyped } from "../templates/plugin/tisty/check.mjs";
import { covered, mapsOf, ran, ranInNode, tied, together } from "../templates/plugin/tisty/coverage.mjs";
import { dead, formsIn } from "../templates/plugin/tisty/forms.mjs";
import { opened } from "../templates/plugin/tisty/pages.mjs";
import { read } from "../templates/plugin/tisty/reading.mjs";
import { RULES } from "../templates/plugin/tisty/rules.mjs";
import { ANSWERS as ANSWERED, answering, BY_NAME, helloIn, refuses, simulated } from "../templates/plugin/tisty/simulated.mjs";
import { idle, oneWay, thin } from "../templates/plugin/tisty/testing.mjs";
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

test("each file and folder that is missing is named", () => {
  const wrong = misplaced(repository("bare", ["LICENSE", "src/index.ts", "locales/en.json", "tests/unit/open.test.ts"]));
  assert.ok(wrong.includes("LICENSE is missing"));
  assert.ok(wrong.includes("src/index.ts is missing"));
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

const told = (ids, contributes = {}, notYet = []) => ({
  permissions: ids.map((id) => ({ id, required: true, class: "minimal", not_yet: notYet.includes(id) })),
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
    const both = { ...told([first, second], { blocks: [{ id: "a" }] }), methods: RULES.methods, also: RULES.also };
    assert.deepEqual(unmatched(both, calling(method)).filter((wrong) => wrong.includes(method) || wrong.includes(second)), [], method);
    const answer = answering({ told: both, granted: new Set([first]) });
    const said = await answer("index.html", method, {});
    assert.deepEqual([said.error, said.data?.lacks.permission], ["denied", second], method);
  }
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
  assert.deepEqual(await results["a block that hears its document"], ["block.html: did not answer Tisty in 5 s"]);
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

test("a page that speaks to Tisty in anything but JSON-RPC text fails with a line saying so", async () => {
  assert.deepEqual(await results["a message that is no text"], ["view.html: sent a message that is not JSON-RPC 2.0, which Tisty refuses"]);
  assert.deepEqual(await results["a message of another protocol"], ["view.html: sent a message that is not JSON-RPC 2.0, which Tisty refuses"]);
});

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
const HEARS = { id: "events.hear", required: true, why, event: "tasks" };
const COMMAND = { id: "add", title: "Add" };
const CAPTURE = { id: "idea", title: "Idea", icon: "leaf", hint: "What came to mind", to: "Your ideas" };
const SHEET = { kind: "diary", entry: "sheet.html", layout: "days" };
const SHOWS = { ...asks("ui.sheets.others")[0], type: "diary" };
const CARD = { id: "file", title: "Files", root: "agents", entry: "card.html" };
const IN_AGENTS = { ...asks("docs.read")[0], root: "agents" };
const START = { id: "blank", title: "Blank", source: "starts/x.mmd" };
const CREATE = { id: "chart", title: "New chart", language: BLOCK.language, starts: [START] };
const creating = (create, files = { "starts/x.mmd": "a\n" }) => ({ manifest: { permissions: asks("ui.blocks"), contributes: { blocks: [BLOCK], create } }, files });
const PACKAGES = {
  "a view": {},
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
      permissions: [...asks("ui.views"), { ...HEARS }, { ...HEARS, event: "docs" }, { id: "docs.write", type: "diary", required: false, why: "It needs it." }, { id: "docs.write", root: "agents", required: false, why: "It needs it." }],
    },
    files: { "locales/fr.json": '{"permissions":{"events.hear":"Il en a besoin.","events.hear event:docs":"Il en a besoin.","docs.write type:diary":"Il en a besoin."}}' },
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
  ["an id of Tisty's", { manifest: { id: RULES.reserved[0] } }, /belongs to a plugin of Tisty/],
  ["a code language for an id", { manifest: { id: "python" } }, /is a code language Tisty colours/],
  ["a view it does not ask to add", { manifest: { permissions: asks("tasks.read") } }, /contributes views and does not ask for ui\.views/],
  ["a mode of the capture it does not ask to add", { manifest: { contributes: { captures: [CAPTURE] } } }, /contributes captures and does not ask for ui\.capture/],
  ["a sheet whose page is not there", { manifest: { permissions: [SHOWS], contributes: { sheets: [SHEET] } }, without: ["sheet.html"] }, /has no sheet\.html, which Tisty opens/],
  ["a sheet it does not ask to show", { manifest: { contributes: { sheets: [SHEET] } } }, /ui\.sheets\.others/],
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
  assert.deepEqual(left, [], "give each an answer in ANSWERS of tisty/simulated.mjs, or name it in BY_NAME when it reads one thing by its id");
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
  assert.deepEqual(oneWay(calling("tasks.list"), METHODS, [both]), []);
  assert.deepEqual(oneWay(calling("tasks.list"), METHODS, [by("e2e", ["tasks.list", null], ["tasks.list", "denied"])]).length, 2);
  assert.deepEqual(oneWay(calling("linked.ask"), METHODS, [by("integration", ["linked.ask", null], ["linked.ask", "full"])]), [
    "tests/integration/ never has linked.ask denied: open the plugin without linked.status and linked.read and linked.write and linked.resolve",
  ]);
  assert.deepEqual(oneWay(calling("permissions.check"), METHODS, [by("integration", ["permissions.check", null])]), []);
});
