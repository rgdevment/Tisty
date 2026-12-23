import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { fileURLToPath } from "node:url";
import Ajv from "ajv";
import { indexOf, methodsOf, numbersOf, pageOf, typeOf, typesOf } from "./plugin-contract.mjs";
import { packageOf } from "./plugin-kit.mjs";

const at = (path) => fileURLToPath(new URL(path, import.meta.url));
const json = (path) => JSON.parse(readFileSync(at(path), "utf8"));
const contract = json("../packages/tisty-api/contract/openrpc.json");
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
  assert.notDeepEqual(judged(broken((it) => delete it.methods[0].params[0].schema)), []);
  assert.notDeepEqual(judged(broken((it) => (it.methods[0].permission = "docs.read"))), []);
});

test("a method that needs one of two permissions and a third besides says so in its type and on its page", () => {
  const blocks = contract.methods.find((one) => one.name === "docs.listBlocks");
  const types = methodsOf(contract).replaceAll(/\n\s+\* /g, " ");
  const said = "Permission `docs.read` (minimal) or `docs.private` (risky), and also `ui.blocks`";
  assert.ok(types.includes(said));
  const page = pageOf(blocks, contract, words);
  assert.ok(page.includes(said));
  for (const id of ["docs.read", "docs.private", "ui.blocks"]) assert.ok(page.includes(`| \`${id}\` | English |`), id);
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
  const methods = methodsOf(contract);
  for (const one of contract.methods) assert.ok(methods.includes(`  "${one.name}": { args: `), one.name);
  assert.match(methods, /"ui\.open": \{ args: UiOpenArgs; value: null \};/);
  const types = typesOf(contract);
  assert.match(types, /readonly list\?: string;/);
  assert.match(types, /readonly title: string \| null;/);
});

test("the methods bring every type they name, and no other", () => {
  const methods = methodsOf(contract);
  const [brought, maps] = methods.split('} from "./contract";');
  const names = [...brought.matchAll(/^ {2}(\w+),$/gm)].map(([, name]) => name);
  const named = [...maps.matchAll(/\{ args: (.*) \};$/gm)].flatMap(([, said]) => said.match(/\b[A-Z]\w+/g));
  assert.deepEqual([...names].sort(), [...new Set(named)].sort());
});

test("a page says the permission in the three languages, the errors and an example", () => {
  const page = pageOf(contract.methods.find((one) => one.name === "tasks.create"), contract, words);
  for (const said of ["Create and change your tasks", "Crear y cambiar tus tareas", "Créer et modifier vos tâches", "| `closed` | 5 |", 'await call("tasks.create"'])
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
  const types = typesOf(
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

test("a method that takes nothing takes no argument at all", () => {
  assert.match(typesOf(contract), /^export type BlockGetArgs = Record<string, never>;$/m);
  assert.doesNotMatch(typesOf(contract), /interface \w+ \{\s*\}/);
});

test("data a refusal carries is typed under its word", () => {
  const types = typesOf(broken((it) => (it["x-tisty-error-data"] = { denied: { $ref: "#/components/schemas/Extra" } })));
  assert.ok(types.includes("export interface RefusalData {\n  readonly denied: Extra;\n}\n"), types);
});

test("data carried by a word with a dash is typed under it in quotes", () => {
  const types = typesOf(broken((it) => (it["x-tisty-error-data"] = { "too-big": { $ref: "#/components/schemas/Extra" } })));
  assert.ok(types.includes('export interface RefusalData {\n  readonly "too-big": Extra;\n}\n'), types);
});

test("what the plugin answers is typed apart from what it calls", () => {
  const [asked, heard] = methodsOf(contract).split("export interface PluginMethods {");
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
  assert.doesNotMatch(typesOf(broken((it) => (it["x-tisty-error-data"] = {}))), /RefusalData/);
});

test("arguments with nothing to name are typed as an empty object", () => {
  assert.match(typesOf(contract), /export type TasksListListsArgs = Record<string, never>;/);
});

test("the package of the types carries them with the contract, at its version, and nothing to run", () => {
  const types = readFileSync(at("../templates/plugin/tisty/api.d.ts"), "utf8");
  const files = packageOf(types, JSON.stringify(contract), "AGPL-3.0-only");
  const manifest = JSON.parse(files["package.json"]);

  assert.deepEqual(Object.keys(files).sort(), ["README.md", "index.d.ts", "openrpc.json", "package.json"]);
  assert.equal(manifest.version, contract.info.version);
  assert.equal(manifest.license, "AGPL-3.0-only");
  assert.deepEqual(manifest.files, ["index.d.ts", "openrpc.json"]);
  for (const one of ["main", "bin", "scripts", "dependencies", "private"]) assert.equal(manifest[one], undefined, one);
  assert.equal(files["index.d.ts"], types);
  assert.doesNotMatch(types, /^(?:export )?(?:const|let|function|class|enum) /m);
});
