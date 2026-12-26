import assert from "node:assert/strict";
import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { test } from "node:test";
import ts from "typescript-api";
import { LABELS, LIMITS, TOPICS } from "./plugin-reference-words.mjs";
import { amissIn, coded, declaredIn, handlersIn, markedWith, referenceOf, sourcesOf } from "./plugin-reference.mjs";

const root = resolve(import.meta.dirname, "..", "..");
const sources = sourcesOf(root);
const { api, rules, contract, handlers } = sources;

// Words for all the API declares, so these tests hold whatever the written ones say.
const every = (names, said) => Object.fromEntries(names.map((name) => [name, said(name)]));
const wordsFor = () => ({
  calls: every([...api.calls.keys()], (call) => ({
    does: `${call} does it.`,
    notes: ["One note."],
    params: every((api.types.get(api.calls.get(call).args).fields ?? []).map((one) => one.name), (name) => `The ${name}.`),
    errors: every(rules.calls[call].refusals, (why) => `Because ${why}.`),
  })),
  types: every([...api.types.keys()], (type) => {
    const { fields, values } = api.types.get(type);
    return { is: `A ${type}.`, ...(fields && { fields: every(fields.map((one) => one.name), (name) => `Its ${name}.`) }), ...(values && { values: every(values, (value) => `When ${value}.`) }) };
  }),
  errors: every(Object.keys(rules.refusals), (why) => ({ is: `It is ${why}.`, do: "Try again." })),
  permissions: every(rules.permissions.map(({ id }) => id), (id) => `Allows ${id}.`),
});
const drawn = referenceOf({ ...sources, words: wordsFor(), code: "en" });

test("the types, the rules and the contract speak of the same API", () => {
  const calls = [...api.calls.keys()].sort();
  assert.deepEqual(Object.keys(rules.calls).sort(), calls);
  assert.deepEqual(contract.methods.map(({ name }) => name).sort(), calls);
  assert.equal(contract.info.version, rules.api);
  assert.deepEqual(api.types.get("Refusal").values.toSorted(), Object.keys(rules.refusals).sort());
  for (const { name, "x-implemented-by": by } of contract.methods) assert.equal(api.calls.get(name).by === "tisty", by.includes("plugin"), name);
});

test("a type is read as the reference tells it", () => {
  const { types, calls } = declaredIn(`
    export interface TistyMethods { "a.get": { args: AArgs; value: Row | null } }
    export interface PluginMethods { ping: { args: PingArgs; value: null } }
    export interface RefusalData { readonly failed: Kind }
    export interface Hello { readonly kind: "hello" }
    export type Refusal = "failed";
    export type AArgs = { readonly id: string; readonly page?: never } | { readonly page: number; readonly id?: never };
    export type PingArgs = Record<string, never>;
    export type Kind = /** One. */ "one" | "two";
    export interface Row { readonly rows: readonly Row[]; readonly kind?: Kind | null; readonly of: Readonly<Record<string, string>> }
  `);
  assert.deepEqual(calls.get("a.get"), { by: "plugin", args: "AArgs", value: ["Row", "null"], refs: ["AArgs", "Row"] });
  assert.equal(calls.get("ping").by, "tisty");
  assert.deepEqual(types.get("AArgs").fields, [
    { name: "id", types: ["string"], optional: true },
    { name: "page", types: ["number"], optional: true },
  ]);
  assert.deepEqual(types.get("Kind").values, ["one", "two"]);
  assert.deepEqual(types.get("Row").fields, [
    { name: "rows", types: ["Row[]"], optional: false },
    { name: "kind", types: ["Kind", "null"], optional: true },
    { name: "of", types: ["Record<string, string>"], optional: false },
  ]);
});

test("words that say it all have nothing amiss, and every lack or leftover is told", () => {
  assert.deepEqual(amissIn(api, rules, wordsFor()), []);
  const words = wordsFor();
  delete words.calls["tasks.get"];
  delete words.calls["tasks.create"].params.title;
  delete words.calls["tasks.create"].errors.busy;
  delete words.types.TaskCard.fields.title;
  delete words.types.Owner.values.agent;
  words.errors.denied = { is: "It is denied." };
  words.types.Gone = { is: "Gone." };
  delete words.permissions["ui.copy"];
  words.permissions["ui.gone"] = "Gone.";
  words.calls["tasks.addNote"].params.text = "The note. Maximum 500 characters.";
  assert.deepEqual(amissIn(api, rules, words).sort(), [
    "calls says nothing of tasks.get",
    "types says Gone, which is not there",
    "permissions says nothing of ui.copy",
    "permissions says ui.gone, which is not there",
    'tasks.addNote, params: text says "Maximum 500", which rules.json does not',
    "tasks.create, params says nothing of title",
    "tasks.create, errors says nothing of busy",
    "Owner says nothing of agent",
    "TaskCard says nothing of title",
    "the error denied does not say what it is and what to do",
  ].sort());
});

test("a limit is told with the number and the unit of the rules", () => {
  const words = wordsFor();
  words.calls["tasks.create"].params.title = "Título. Máximo 500 caracteres.";
  words.calls["docs.update"].params.text = "Texto. Máximo 500 KB.";
  assert.deepEqual(amissIn(api, rules, words), []);
});

test("a limit goes out unless the text already tells that very number", () => {
  const titled = (title) => {
    const words = wordsFor();
    words.calls["tasks.create"].params.title = title;
    const [, card] = referenceOf({ ...sources, words, code: "en" }).pages.get("api-tasks").split("\n## tasks.create\n");
    return /\| `title` \|.*\|/.exec(card)[0];
  };
  assert.match(titled("Not 5000 nor 1500."), /Maximum: 500 characters\./);
  assert.doesNotMatch(titled("At most 500."), /Maximum/);
});

test("every call has its card, with its permission, its example and its limits", () => {
  const pages = [...drawn.pages.values()].join("\n");
  for (const call of api.calls.keys()) assert.equal(pages.split(`\n## ${call}\n`).length, 2, call);
  const [, card] = drawn.pages.get("api-tasks").split("\n## tasks.create\n");
  const [create] = card.split("\n## ");
  assert.match(create, /\*\*Permission:\*\* `tasks\.write` \(medium\) · \*\*Since:\*\* API 1\.0 \(Tisty 1\.61\.0\)/);
  assert.match(create, /\| `title` \| `string` \| Yes \| The title\. Maximum: 500 characters\. \|/);
  assert.match(create, /\| Frequency \| 20 calls every 10 seconds \|/);
  assert.match(drawn.pages.get("api-documents"), /`docs\.read` \(minimal\) or `docs\.private` \(risky\)/);
  assert.match(drawn.pages.get("api-events"), /Tisty makes this call\. The plugin receives it with `onCommands`/);
});

test("the topics hold every area once, every limit is told, and every call Tisty makes has its handler", () => {
  const areas = TOPICS.flatMap((one) => one.areas);
  assert.deepEqual(areas.toSorted(), [...new Set([...api.calls.keys()].map((call) => call.split(".")[0]))].sort());
  assert.deepEqual([...handlers.keys()].sort(), [...api.calls].filter(([, { by }]) => by === "tisty").map(([call]) => call).sort());
  const limits = new Set(Object.values(rules.calls).flatMap(({ limits }) => Object.keys(limits)));
  for (const paired of ["whileMs", "callsInAWhile"]) limits.delete(paired);
  assert.deepEqual(Object.keys(LIMITS).toSorted(), [...limits].sort());
  for (const { en, es } of [LABELS, LIMITS].flatMap(Object.values)) assert.ok(en && es);
});

test("each example holds against the types of the SDK", () => {
  const sdk = join(root, "npm", "create-plugin", "template", "sdk").replaceAll("\\", "/");
  const folder = mkdtempSync(join(root, "app", "scripts", ".examples-"));
  try {
    const examples = [...drawn.pages].flatMap(([page, text]) => [...text.matchAll(/```ts\n([\s\S]*?)```/g)].map(([, code], at) => [`${page}-${at}.ts`, code]));
    assert.equal(examples.length, api.calls.size);
    const names = "draw drawCard drawCanvas drawBoard drawSheet refresh showFiles countWords pictureOf";
    const helpers = names.split(" ").map((name) => `declare function ${name}(...args: readonly unknown[]): ${name === "pictureOf" ? "string" : "void"};`).join("\n");
    const files = examples.map(([name, code]) => {
      const path = join(folder, name);
      writeFileSync(path, `import { call, decline, onAsked, onCommands } from "${sdk}/bridge.ts";\n${helpers}\n${code}\nexport {};\n`);
      return path;
    });
    const program = ts.createProgram(files, {
      strict: true,
      noEmit: true,
      skipLibCheck: true,
      allowImportingTsExtensions: true,
      target: ts.ScriptTarget.ESNext,
      module: ts.ModuleKind.ESNext,
      moduleResolution: ts.ModuleResolutionKind.Bundler,
      lib: ["lib.esnext.d.ts", "lib.dom.d.ts", "lib.dom.iterable.d.ts"],
      types: [],
      paths: { "tisty-api": [`${sdk}/api.d.ts`] },
    });
    const wrong = ts.getPreEmitDiagnostics(program).map(({ file, messageText }) => `${file?.fileName.split("/").at(-1)}: ${ts.flattenDiagnosticMessageText(messageText, " ")}`);
    assert.deepEqual(wrong, []);
  } finally {
    rmSync(folder, { recursive: true });
  }
});

test("a value is written as TypeScript writes it", () => {
  assert.equal(coded({ id: "a", "content-type": [1, null] }), '{ id: "a", "content-type": [1, null] }');
  assert.equal(coded({}), "{}");
  assert.equal(coded({ text: "x".repeat(80) }), `{\n  text: "${"x".repeat(80)}",\n}`);
});

test("a mark of a page is filled, and one of nothing stops the guide", () => {
  assert.equal(markedWith("a\n<!-- reference:errors -->\nb", { errors: "| x |" }), "a\n| x |\nb");
  const stand = "See [`rules.json`](https://github.com/rgment-dev/Tisty/blob/main/rules.json).";
  assert.equal(markedWith(`<!-- reference:errors -->\n\n${stand}\n\n## Next`, { errors: "| x |" }), "| x |\n\n## Next");
  assert.equal(markedWith("<!-- reference:errors -->\n\nAnother paragraph.\n", { errors: "| x |" }), "| x |\n\nAnother paragraph.\n");
  assert.throws(() => markedWith("<!-- reference:other -->", {}), /nothing to put/);
  assert.deepEqual([...handlersIn("// ping\nonAsked();\n\n// share.check\nrun();\n")], [["ping", "onAsked();"], ["share.check", "run();"]]);
});
