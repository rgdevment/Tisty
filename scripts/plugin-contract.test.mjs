import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { fileURLToPath } from "node:url";
import Ajv from "ajv";
import { indexOf, numbersOf, pageOf, typeOf, typesOf, waitsOf } from "./plugin-contract.mjs";
import { packageOf } from "./plugin-kit.mjs";

const at = (path) => fileURLToPath(new URL(path, import.meta.url));
const json = (path) => JSON.parse(readFileSync(at(path), "utf8"));
const contract = json("../packages/tisty-api/contract/openrpc.json");
const rules = json("../create-tisty-plugin/template/sdk/rules.json");
const words = Object.fromEntries(["en", "es", "fr"].map((tongue) => [tongue, json(`../locales/${tongue}/app/plugins.json`)]));

const JSON_SCHEMA = "https://meta.open-rpc.org/json-schema";

function official() {
  const ajv = new Ajv({ strict: false, allErrors: true, validateSchema: false, validateFormats: false });
  const local = (path) => JSON.parse(readFileSync(at(path), "utf8").replaceAll(/"https:\/\/meta\.json-schema\.tools\/?(#[^"]*)?"/g, `"${JSON_SCHEMA}$1"`));
  const { $schema: _, ...meta } = local("fixtures/openrpc/json-schema.json");
  const { $schema: __, ...openrpc } = local("fixtures/openrpc/openrpc-1.3.json");
  ajv.addSchema({ ...meta, $id: JSON_SCHEMA });
  const check = ajv.compile(openrpc);
  return (said) => (check(said) ? [] : check.errors);
}

const wholeOf = (said) => Object.values(typesOf(said)).join("\n");

const broken = (change) => {
  const copy = structuredClone(contract);
  change(copy);
  return copy;
};

test("the contract holds to the official OpenRPC schema", () => {
  assert.deepEqual(official()(contract), []);
});

test("the official schema refuses a contract that is not one", () => {
  const judged = official();
  assert.notDeepEqual(judged(broken((it) => (it.components.errors.denied.code = "denied"))), []);
  assert.notDeepEqual(judged(broken((it) => delete it.methods.find((one) => one.params.length > 0).params[0].schema)), []);
  assert.notDeepEqual(judged(broken((it) => (it.methods[0].permission = "docs.read"))), []);
});

test("a method that needs one of two permissions and a third besides says so in its type and on its page", () => {
  const blocks = contract.methods.find((one) => one.name === "docs.listBlocks");
  const types = wholeOf(contract).replaceAll(/\n\s+\* /g, " ");
  const said = "Permission `docs.read` (minimal) or `docs.private` (risky), and also `ui.blocks`";
  assert.ok(types.includes(said));
  const page = pageOf(blocks, contract, words);
  assert.ok(page.includes(said));
  for (const id of ["docs.read", "docs.private", "ui.blocks"]) assert.ok(page.includes(`| \`${id}\` | English |`), id);
});

test("a permission only part of a method needs is said apart, in its type and on its page", () => {
  const move = contract.methods.find((one) => one.name === "docs.moveEntry");
  const said = "Permission `docs.write` (medium). Part of it needs `tasks.write` (medium) too.";
  assert.ok(wholeOf(contract).replaceAll(/\n\s+\* /g, " ").includes(said));
  const page = pageOf(move, contract, words);
  assert.ok(page.includes(said));
  assert.ok(page.includes("| `tasks.write` | English |"));
});

test("a call whose words name another permission declares it, so the check of a plugin counts it as used", () => {
  const ids = rules.permissions.map(({ id }) => id);
  const said = (one, seen) => {
    if (typeof one === "string") return [one];
    if (one === null || typeof one !== "object") return [];
    return Object.entries(one).flatMap(([key, value]) => {
      if (key !== "$ref") return said(value, seen);
      if (seen.has(value)) return [];
      seen.add(value);
      return said(contract.components.schemas[value.split("/").at(-1)], seen);
    });
  };
  for (const { name, summary, description, result, ...rest } of contract.methods) {
    const { of, also = [], may = [] } = rest["x-tisty-permissions"];
    const declared = new Set([...of, ...also, ...may].map(({ id }) => id));
    const text = said([summary, description, rest["x-tisty-errors"], rest["x-tisty-args"], result.schema], new Set()).join("\n");
    const named = ids.filter((id) => new RegExp(`\\b${id.replace(".", "\\.")}\\b`).test(text));
    assert.deepEqual(named.filter((id) => !declared.has(id)), [], name);
  }
});

test("every example is what its own schemas say", () => {
  const ajv = new Ajv({ strict: false, allErrors: true });
  ajv.addSchema({ $id: "contract", components: contract.components });
  const holds = (schema, value) => {
    const text = JSON.stringify(schema).replaceAll('"#/components/', '"contract#/components/');
    const check = ajv.compile(JSON.parse(text));
    return check(value) ? [] : check.errors;
  };
  for (const method of contract.methods) {
    for (const one of method.examples) {
      const args = Object.fromEntries(one.params.map(({ name, value }) => [name, value]));
      assert.deepEqual(holds(method["x-tisty-args"], args), [], `${method.name}, ${one.name}`);
      assert.deepEqual(holds(method.result.schema, one.result.value), [], `${method.name}, ${one.name}`);
    }
  }
  const create = contract.methods.find((one) => one.name === "tasks.create");
  assert.notDeepEqual(holds(create["x-tisty-args"], { title: "x".repeat(501) }), []);
  const open = contract.methods.find((one) => one.name === "ui.open");
  assert.notDeepEqual(holds(open["x-tisty-args"], { task: "a", doc: "b" }), []);
});

test("every error a method names has its number, and no two share one", () => {
  const errors = Object.entries(contract.components.errors);
  assert.equal(new Set(errors.map(([, one]) => one.code)).size, errors.length);
  for (const method of [{ name: "any call", "x-tisty-errors": contract["x-tisty-errors"] }, ...contract.methods]) {
    for (const word of Object.keys(method["x-tisty-errors"])) assert.ok(contract.components.errors[word], `${method.name}: ${word}`);
  }
});

test("a type this does not know how to write stops it", () => {
  assert.throws(() => typeOf({ type: "object" }, "somewhere"), /somewhere has a type/);
  assert.throws(() => typeOf({ type: "array" }, "somewhere"), /somewhere has a type/);
});

test("the types name every method with its arguments and its answer", () => {
  const types = wholeOf(contract);
  for (const one of contract.methods) assert.ok(types.replace(/\{\n +/g, "{ ").includes(`  ${/^\w+$/.test(one.name) ? one.name : JSON.stringify(one.name)}: { args: `), one.name);
  assert.match(types, /"settings\.get": \{ args: SettingsGetArgs; value: Readonly<Record<string, unknown>> \};/);
  assert.match(types, /readonly value: unknown;/);
  assert.match(types, /"ui\.open": \{ args: UiOpenArgs; value: null \};/);
  assert.match(types, /readonly list\?: string;/);
  assert.match(types, /readonly title: string \| null;/);
});

test("a page says the permission in the three languages, the errors and an example", () => {
  const page = pageOf(contract.methods.find((one) => one.name === "tasks.create"), contract, words);
  for (const said of ["Create tasks, know whether a web page has one already, and leave notes on yours", "Crear tareas, saber si una página web ya tiene una y dejar notas en las tuyas", "Créer des tâches, savoir si une page web en a déjà une et laisser des notes sur les tiennes", "| `agents-off` | 5 |", 'await call("tasks.create"'])
    assert.ok(page.includes(said), said);
});

test("every method has a page", () => {
  for (const one of contract.methods) assert.ok(pageOf(one, contract, words).startsWith(`# ${one.name}\n`), one.name);
});

test("the reference opens with where the API lives and lists every method", () => {
  const index = indexOf(contract);
  const flat = index.replaceAll("\n", " ");
  assert.ok(flat.startsWith(`# ${contract.info.title}  This API lives in Tisty`), index);
  for (const one of contract.methods) assert.ok(index.includes(`(${one.name}.md)`), one.name);
});

test("a permission with no words in a language stops the page", () => {
  const method = contract.methods.find((one) => one.name === "tasks.create");
  assert.throws(() => pageOf(method, contract, { ...words, fr: {} }), /tasks\.write has no words in fr/);
});

test("a schema of constants alone becomes a union with one comment per word", () => {
  const types = wholeOf(
    broken((it) => {
      it.components.schemas.Colour = {
        description: "A colour.",
        oneOf: [
          { const: "red", description: "Warm." },
          { const: "blue", description: "Cold." },
        ],
      };
    }),
  );
  assert.ok(types.includes('/** A colour. */\nexport type Colour =\n  /** Warm. */\n  | "red"\n  /** Cold. */\n  | "blue";\n'), types);
});

test("a word alone becomes a type with no bar before it", () => {
  const types = wholeOf(
    broken((it) => {
      it.components.schemas.Colour = { oneOf: [{ const: "red", description: "Warm." }] };
    }),
  );
  assert.ok(types.includes('export type Colour =\n  /** Warm. */\n  "red";\n'), types);
});

test("a method that takes nothing takes no argument at all", () => {
  assert.match(wholeOf(contract), /^export type BlockGetArgs = Record<string, never>;$/m);
  assert.doesNotMatch(wholeOf(contract), /interface \w+ \{\s*\}/);
});

test("data a refusal carries is typed under its word", () => {
  const types = wholeOf(broken((it) => (it["x-tisty-error-data"] = { denied: { $ref: "#/components/schemas/Extra" } })));
  assert.ok(types.includes("export interface RefusalData {\n  readonly denied: Extra;\n}\n"), types);
});

test("data that adds to other data is typed as both, and data that may come without it as either", () => {
  const [own, said] = ["Extra", "Said"].map((name) => ({ $ref: `#/components/schemas/${name}` }));
  const types = wholeOf(broken((it) => (it["x-tisty-error-data"] = { denied: { anyOf: [{ allOf: [own, said] }, said] } })));
  assert.ok(types.includes("export interface RefusalData {\n  readonly denied: (Extra & Said) | Said;\n}\n"), types);
});

test("data carried by a word with a dash is typed under it in quotes", () => {
  const types = wholeOf(broken((it) => (it["x-tisty-error-data"] = { "too-big": { $ref: "#/components/schemas/Extra" } })));
  assert.ok(types.includes('export interface RefusalData {\n  readonly "too-big": Extra;\n}\n'), types);
});

test("what the plugin answers is typed apart from what it calls", () => {
  const [asked, heard] = wholeOf(contract).split("export interface PluginMethods {");
  assert.match(heard, /"events\.changed": \{ args: EventsChangedArgs; value: null \};/);
  assert.ok(!asked.includes('"events.changed"'));
  assert.ok(!heard.includes('"ui.open"'));
});

test("the numbers are every word of the contract with its code, and the version without its patch", () => {
  const numbers = numbersOf(broken((it) => (it.info.version = "3.4.5")));
  assert.ok(numbers.includes('export const API_VERSION = "3.4";\n'), numbers);
  assert.ok(numbers.includes('import type { Refusal } from "tisty-api";\n'), numbers);
  const said = [...numbers.matchAll(/^ {2}"?([a-z-]+)"?: (-?\d+),$/gm)].map(([, word, code]) => [word, Number(code)]);
  const published = Object.entries(contract.components.errors).map(([word, { code }]) => [word, code]);
  assert.deepEqual(said, published.sort(([a], [b]) => (a < b ? -1 : 1)));
  assert.match(numbers, /^ {2}"too-big": 9,$/m);
});

test("the page of a method the plugin answers shows what Tisty sends, not a call", () => {
  const method = contract.methods.find((one) => one.name === "events.changed");
  const page = pageOf(method, contract, words);
  const sent = Object.fromEntries(method.examples[0].params.map(({ name, value }) => [name, value]));
  assert.ok(page.includes(`Tisty calls the plugin with:\n\n\`\`\`json\n${JSON.stringify(sent, null, 2)}\n\`\`\``), page);
  assert.ok(!page.includes('call("events.changed"'), page);
});

test("with no data carried by any refusal there is no type for it", () => {
  assert.doesNotMatch(wholeOf(broken((it) => (it["x-tisty-error-data"] = {}))), /RefusalData/);
});

test("arguments with nothing to name are typed as an empty object", () => {
  assert.match(wholeOf(contract), /export type TasksListListsArgs = Record<string, never>;/);
});

test("the package of the types carries them with the contract, at its version, and nothing to run", () => {
  const types = readFileSync(at("../create-tisty-plugin/template/sdk/api.d.ts"), "utf8");
  const files = packageOf(types, JSON.stringify(contract), "MIT");
  const manifest = JSON.parse(files["package.json"]);

  assert.deepEqual(Object.keys(files).sort(), ["README.md", "index.d.ts", "openrpc.json", "package.json"]);
  assert.equal(manifest.version, contract.info.version);
  assert.equal(manifest.license, "MIT");
  assert.deepEqual(manifest.files, ["index.d.ts", "openrpc.json"]);
  for (const one of ["main", "bin", "scripts", "dependencies", "private"]) assert.equal(manifest[one], undefined, one);
  assert.equal(files["index.d.ts"], types);
  assert.doesNotMatch(types, /^(?:export )?(?:const|let|function|class|enum) /m);
});

test("a plugin waits as long as it takes for what asks the person or writes, and for the rest a set time", async () => {
  const code = waitsOf(contract).replaceAll(/: (?:Readonly<Record<string, readonly string\[\]>>|string|number \| null)(?= =|\))/g, "").replace(/\): number \| null =>/, ") =>");
  const { patienceFor } = await import(`data:text/javascript,${encodeURIComponent(code)}`);
  const called = contract.methods.filter((one) => !one["x-implemented-by"].includes("plugin"));
  const endless = called.filter((one) => patienceFor(one.name) === null).map((one) => one.name);
  assert.deepEqual(endless, called.filter((one) => !("timeoutMs" in one["x-tisty-limits"])).map((one) => one.name));
  for (const one of ["agents.keep", "docs.addEntry", "store.set", "ui.save"]) assert.ok(endless.includes(one), one);
  assert.equal(patienceFor("docs.get"), 35_000);
  assert.equal(patienceFor("nobody.knows"), 35_000);
  assert.doesNotMatch(code, /["'`]\w+\.\w+["'`]/);
});

test("each file of the types takes from the others only what it names", () => {
  const files = typesOf(contract);
  assert.deepEqual(Object.keys(files), ["args.ts", "cards.ts", "agentCards.ts", "shapes.ts", "contract.ts"]);
  assert.match(files["args.ts"], /^import type \{[^}]*\bTheme\b[^}]*\} from "\.\/shapes";$/m);
  assert.doesNotMatch(files["shapes.ts"], /^import /m);
  assert.doesNotMatch(files["shapes.ts"], /^export (?:type|interface) \w+Args\b/m);
  assert.match(files["contract.ts"], /^\} from "\.\/args";$/m);
  for (const [name, code] of Object.entries(files)) assert.ok(code.split("\n").length < 1_500, name);
});

test("what only tasks, documents and links use goes apart from what the rest share", () => {
  const files = typesOf(contract);
  const declares = (name, type) => new RegExp(`^export (?:type|interface) ${type}\\b`, "m").test(files[name]);
  for (const one of ["TaskCard", "DocCard", "LinkCard"]) {
    assert.ok(declares("cards.ts", one), one);
    assert.ok(!declares("shapes.ts", one), one);
  }
  for (const one of ["Body", "Lacks", "LinkedStatus", "Refusal"]) {
    assert.ok(declares("shapes.ts", one), one);
    assert.ok(!declares("cards.ts", one), one);
  }
});

test("each shape a value may take says what it means", () => {
  const { oneOf } = contract.components.schemas.LinkedState;
  const code = typesOf(contract)["shapes.ts"].replaceAll(/\s*\n\s*\* /g, " ");
  assert.equal(oneOf.length, 7);
  for (const { description } of oneOf) assert.ok(code.includes(description), description);
});

test("the page of a call that answers a map or may answer null shows it, and only null is nothing", () => {
  const page = (name) => pageOf(contract.methods.find((one) => one.name === name), contract, words);
  assert.match(page("settings.get"), /One `Readonly<Record<string, [^`]+>>`\./);
  assert.match(page("settings.get"), /const settings = await call\("settings\.get"/);
  assert.match(page("settings.get"), /It answers:\n\n```json\n\{\n {2}"columns": 3/);
  assert.match(page("links.getCard"), /One `LinkCard \| null`\./);
  assert.match(page("store.set"), /Nothing: it answers `null`\./);
  assert.doesNotMatch(page("store.set"), /It answers:\n/);
});

test("the page of a call that asks the person gives no time limit, and any other keeps it", () => {
  const method = (name) => contract.methods.find((one) => one.name === name);
  const page = (name) => pageOf(method(name), contract, words).replaceAll("\n", " ");

  assert.ok(page("ui.save").includes("Tisty answers once the person has"), page("ui.save"));
  assert.ok(!page("ui.save").includes("| `timeout` |"), page("ui.save"));
  assert.ok(!page("ui.save").includes("`timeoutMs`"), page("ui.save"));

  const most = method("tasks.list")["x-tisty-limits"].timeoutMs.toLocaleString("en");
  assert.ok(page("tasks.list").includes(`| \`timeoutMs\` | ${most} |`), page("tasks.list"));
  assert.ok(page("tasks.list").includes("| `timeout` |"), page("tasks.list"));
  assert.ok(!page("tasks.list").includes("Tisty answers once the person has"), page("tasks.list"));
});

const going = (said) => {
  const copy = structuredClone(said);
  const old = { deprecated: true, "x-tisty-deprecated": { since: "1.1", instead: "docs.search" } };
  Object.assign(copy.methods.find((one) => one.name === "docs.list"), old);
  Object.assign(copy.components.schemas.DocsListArgs.properties.folder, { ...old, "x-tisty-deprecated": { since: "1.2", instead: "folders" } });
  return copy;
};

test("what goes away is struck out where it is written: its call and its argument, with what to use", () => {
  const types = Object.values(typesOf(going(contract))).join("\n");
  const call = /export interface TistyCall \{\n([\s\S]*?)\n\}/;
  assert.match(types, /\* @deprecated Since 1\.1: use docs\.search\.\n\s+\*\/\n\s+"docs\.list"/);
  assert.match(types, /\* @deprecated Since 1\.2: use folders\.\n\s+\*\/\n\s+readonly folder/);
  assert.ok(call.exec(types)[1].startsWith('  /** @deprecated Since 1.1: use docs.search. */\n  (method: "docs.list", args: DocsListArgs): Promise<'));
  assert.doesNotMatch(wholeOf(contract), /@deprecated/);
  assert.equal(call.exec(wholeOf(contract))[1].match(/method: /g).length, 1);
});

test("an editor marks a call that goes away and no other", async () => {
  const { default: ts } = await import("typescript-api");
  const files = {
    "api.ts": `${Object.values(typesOf(going(contract))).join("\n").replaceAll(/^import type [^;]*;$/gm, "")}
interface Look {}
interface LinkGroup {}`,
    "plugin.ts": 'import type { TistyCall } from "./api";\ndeclare const call: TistyCall;\ncall("docs.list", {});\ncall("docs.get", { id: "" });\ncall("docs.list", { folder: "x" });\n',
  };
  const host = {
    getScriptFileNames: () => Object.keys(files),
    getScriptVersion: () => "1",
    getScriptSnapshot: (name) => {
      const text = files[name] ?? ts.sys.readFile(name);
      return text === undefined ? undefined : ts.ScriptSnapshot.fromString(text);
    },
    getCurrentDirectory: () => "",
    getCompilationSettings: () => ({ strict: true, target: ts.ScriptTarget.ES2022, types: [] }),
    getDefaultLibFileName: ts.getDefaultLibFilePath,
    fileExists: (name) => name in files || ts.sys.fileExists(name),
    readFile: (name) => files[name] ?? ts.sys.readFile(name),
  };
  const editor = ts.createLanguageService(host);
  const lines = editor
    .getSuggestionDiagnostics("plugin.ts")
    .filter((one) => one.reportsDeprecated)
    .map((one) => files["plugin.ts"].slice(0, one.start).split("\n").length);
  assert.deepEqual(lines, [3, 5]);
});

test("the page of what goes away says it, with what to use", () => {
  const said = going(contract);
  const page = pageOf(said.methods.find((one) => one.name === "docs.list"), said, words);
  assert.ok(page.includes("**It goes away in the next major version.** Since 1.1: use docs.search."));
  assert.ok(page.includes("**It goes away.** Since 1.2: use folders."));
});
