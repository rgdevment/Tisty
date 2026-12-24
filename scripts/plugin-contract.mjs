const HEAD = "// Written by scripts/plugin-kit.mjs from what crates/tisty-plugin/src/calls declares: do not edit.";
const LONGEST_LINE = 100;
const LONGEST_PROSE = 80;

const refName = (ref) => ref.split("/").at(-1);

const wrapped = (text, most) => {
  const lines = [];
  for (const word of text.split(" ")) {
    const last = lines.at(-1);
    if (last !== undefined && `${last} ${word}`.length <= most) lines[lines.length - 1] = `${last} ${word}`;
    else lines.push(word);
  }
  return lines;
};

const goingIn = (schema) => {
  const going = schema?.["x-tisty-deprecated"];
  return going ? `Since ${going.since}: use ${going.instead}.` : "";
};

const comment = (text, pad = "", schema = undefined) => {
  const going = goingIn(schema);
  if (!text && !going) return "";
  const one = `${pad}/** ${text || `@deprecated ${going}`} */`;
  if ((!text || !going) && one.length <= LONGEST_LINE) return `${one}\n`;
  const lines = [text, going && `@deprecated ${going}`].filter(Boolean).flatMap((said) => wrapped(said, LONGEST_LINE - pad.length - 3));
  return `${pad}/**\n${lines.map((line) => `${pad} * ${line}\n`).join("")}${pad} */\n`;
};

const PLAIN = { string: "string", integer: "number", number: "number", boolean: "boolean", null: "null" };

const ANYTHING = new Set(["description", "title", "default"]);

export function typeOf(schema, at) {
  if (schema === true || Object.keys(schema).every((one) => ANYTHING.has(one))) return "unknown";
  if (schema.$ref) return refName(schema.$ref);
  if (schema.allOf) return schema.allOf.map((one) => typeOf(one, at)).join(" & ");
  if (schema.enum) return schema.enum.map((one) => JSON.stringify(one)).join(" | ");
  if (schema.const !== undefined) return JSON.stringify(schema.const);
  const union = schema.anyOf ?? schema.oneOf;
  if (union) return union.map((one) => (one.allOf?.length > 1 ? `(${typeOf(one, at)})` : typeOf(one, at))).join(" | ");
  const kinds = [schema.type].flat();
  return kinds
    .map((kind) => {
      if (kind === "array" && Array.isArray(schema.items))
        return `readonly [${schema.items.map((one) => typeOf(one, at)).join(", ")}]`;
      if (kind === "array" && schema.items) {
        const inner = typeOf(schema.items, at);
        const { minItems, maxItems } = schema;
        if (minItems > 0 && minItems === maxItems) return `readonly [${Array(minItems).fill(inner).join(", ")}]`;
        // As many as it says at least, and room for the ones a later version adds.
        if (minItems > 1 && maxItems === undefined) return `readonly [${Array(minItems).fill(inner).join(", ")}, ...${inner}[]]`;
        return `readonly ${/ /.test(inner) ? `(${inner})` : inner}[]`;
      }
      if (kind === "object" && !schema.properties && schema.additionalProperties)
        return `Readonly<Record<string, ${typeOf(schema.additionalProperties, at)}>>`;
      if (!PLAIN[kind]) throw new Error(`${at} has a type this does not write: ${JSON.stringify(schema)}`);
      return PLAIN[kind];
    })
    .join(" | ");
}

const shapesOf = (schema) => schema.anyOf ?? schema.oneOf;

function named(schema) {
  const required = new Set(schema.required ?? []);
  return Object.entries(schema.properties ?? {})
    .map(([name, one]) => ({ name, one, needed: required.has(name) }))
    .sort((a, b) => Number(b.needed) - Number(a.needed));
}

const key = (name) => (/^[A-Za-z_$][\w$]*$/.test(name) ? name : JSON.stringify(name));

function fields(schema, at, pad, absent = []) {
  const said = named(schema).map(
    ({ name, one, needed }) =>
      `${comment(one.description, pad, one)}${pad}readonly ${key(name)}${needed ? "" : "?"}: ${typeOf(one, `${at}.${name}`)};\n`,
  );
  return [...said, ...absent.map((name) => `${pad}readonly ${key(name)}?: never;\n`)].join("");
}

function declared(name, schema) {
  const text = comment(schema.description, "", schema);
  const shapes = shapesOf(schema);
  if (shapes?.every((one) => one.const !== undefined)) {
    const or = shapes.length > 1 ? "| " : "";
    const words = shapes.map((one) => `${comment(one.description, "  ", one)}  ${or}${JSON.stringify(one.const)}`);
    return `${text}export type ${name} =\n${words.join("\n")};\n`;
  }
  if (!shapes) {
    if (schema.type === "object" && !schema.properties) return `${text}export type ${name} = Record<string, never>;\n`;
    if (schema.type !== "object") {
      const line = `export type ${name} = ${typeOf(schema, name)};`;
      if (!schema.enum || line.length <= LONGEST_LINE) return `${text}${line}\n`;
      return `${text}export type ${name} =\n${schema.enum.map((one) => `  | ${JSON.stringify(one)}`).join("\n")};\n`;
    }
    return `${text}export interface ${name} {\n${fields(schema, name, "  ")}}\n`;
  }
  if (!shapes.every((one) => one.properties)) throw new Error(`${name} has a word that says nothing of itself`);
  const every = [...new Set(shapes.flatMap((one) => Object.keys(one.properties ?? {})))];
  const each = shapes.map((one) => {
    const absent = every.filter((field) => !(field in (one.properties ?? {})));
    return `${comment(one.description, "  ", one)}  | {\n${fields(one, name, "      ", absent)}    }`;
  });
  return `${text}export type ${name} =\n${each.join("\n")};\n`;
}

const permissionsOf = (method) => {
  const { needs, of, also = [], may = [] } = method["x-tisty-permissions"];
  if (of.length === 0) return "No permission.";
  const each = (some, by) => some.map(({ id, risk }) => `\`${id}\` (${risk})`).join(by);
  const besides = also.length > 0 ? `, and also ${each(also, " and ")}` : "";
  const partly = may.length > 0 ? `. Part of it needs ${each(may, " and ")} too` : "";
  return `Permission ${each(of, needs === "any" ? " or " : " and ")}${besides}${partly}.`;
};

const byPlugin = (method) => method["x-implemented-by"].includes("plugin");

const wordsIn = (code) => new Set(code.replace(/\/\*[\s\S]*?\*\/|"[^"\n]*"/g, "").match(/\w+/g));

function taken(code, from) {
  const used = wordsIn(code);
  return Object.entries(from)
    .map(([file, names]) => {
      const all = names.filter((name) => used.has(name));
      if (all.length === 0) return "";
      const flat = `import type { ${all.join(", ")} } from "./${file}";\n`;
      return flat.length <= LONGEST_LINE + 1 ? flat : `import type {\n${all.map((name) => `  ${name},\n`).join("")}} from "./${file}";\n`;
    })
    .join("");
}

const APART = { "cards.ts": ["docs", "links", "tasks"], "agentCards.ts": ["agents"] };

const namesIn = (value) => {
  if (value === null || typeof value !== "object") return [];
  return Object.entries(value).flatMap(([at, one]) =>
    at === "$ref" && one.startsWith("#/components/schemas/") ? [refName(one)] : namesIn(one),
  );
};

/** The shapes only the calls of those areas use. */
function onlyOf(areas, { methods, components: { schemas } }) {
  const reached = { inside: new Set(), outside: new Set() };
  const walk = (value, seen) => {
    for (const name of namesIn(value).filter((one) => !seen.has(one))) walk(schemas[name], seen.add(name));
  };
  for (const { name, result, "x-tisty-args": args } of methods)
    walk([result, args], areas.includes(name.split(".")[0]) ? reached.inside : reached.outside);
  return new Set([...reached.inside].filter((name) => !reached.outside.has(name)));
}

/** The types of the contract, in the files the package keeps them in: what is sent, what is told of the workspace and of
 * Agents, what the rest share, and the calls. */
export function typesOf(contract) {
  const all = Object.entries(contract.components.schemas).sort(([a], [b]) => (a < b ? -1 : 1));
  const greeting = contract["x-tisty-hello"];
  const isArgs = ([name]) => name.endsWith("Args") || (greeting && name === refName(greeting.$ref));
  const sent = all.filter(isArgs);
  const apart = Object.entries(APART).map(([file, areas]) => {
    const own = onlyOf(areas, contract);
    return [file, all.filter((one) => !isArgs(one) && own.has(one[0]))];
  });
  const shared = all.filter((one) => !isArgs(one) && !apart.some(([, some]) => some.includes(one)));
  const code = (some) => some.map(([name, schema]) => declared(name, schema)).join("\n");
  const named = (some) => some.map(([name]) => name);
  const file = (body, from) => {
    const imports = taken(body, from);
    return `${HEAD}\n${imports}${imports && "\n"}${body}`;
  };
  const kept = { "args.ts": sent, ...Object.fromEntries(apart), "shapes.ts": shared };
  const from = (own) =>
    Object.fromEntries(
      Object.entries(kept)
        .filter(([name]) => name !== own)
        .sort(([a], [b]) => (a < b ? -1 : 1))
        .map(([name, some]) => [name.replace(".ts", ""), named(some)]),
    );
  const files = Object.entries(kept).map(([name, some]) => [name, file(code(some), from(name))]);
  return { ...Object.fromEntries(files), "contract.ts": file(callsOf(contract), from("contract.ts")) };
}

function callsOf(contract) {
  const types = [];
  const mapOf = (name, all) => {
    if (all.length > 0) types.push(`export interface ${name} {\n${all.map(entryOf).join("")}}\n`);
  };
  const entryOf = (one) => {
    const said = `${one.summary} ${one.description} ${permissionsOf(one)} Since ${one["x-tisty-since"]}.`;
    const value = typeOf(one.result.schema, one.name);
    const args = refName(one["x-tisty-args"].$ref);
    const flat = `  ${key(one.name)}: { args: ${args}; value: ${value} };`;
    const whole = `  ${key(one.name)}: {\n    args: ${args};\n    value: ${value};\n  };`;
    return `${comment(said, "  ", one)}${flat.length <= LONGEST_LINE ? flat : whole}\n`;
  };
  const data = Object.entries(contract["x-tisty-error-data"]).map(([word, schema]) => `  readonly ${/^\w+$/.test(word) ? word : JSON.stringify(word)}: ${typeOf(schema, word)};\n`);
  if (data.length > 0) types.push(`export interface RefusalData {\n${data.join("")}}\n`);
  mapOf(
    "TistyMethods",
    contract.methods.filter((one) => !byPlugin(one)),
  );
  mapOf("PluginMethods", contract.methods.filter(byPlugin));
  types.push(callOf(contract.methods.filter((one) => one["x-tisty-deprecated"] && !byPlugin(one))));
  return types.join("\n");
}

// An editor strikes out a call by its own signature, never by the entry of `TistyMethods` its name picks.
function callOf(going) {
  const each = going.map((one) => {
    const [args, value] = [refName(one["x-tisty-args"].$ref), typeOf(one.result.schema, one.name)];
    return `${comment("", "  ", one)}  (method: ${JSON.stringify(one.name)}, args: ${args}): Promise<${value}>;\n`;
  });
  return `/** How a plugin calls Tisty: what goes away in the next major version is marked, with what to use. */
export interface TistyCall {
${each.join("")}  <M extends keyof TistyMethods>(
    method: M,
    args: TistyMethods[M]["args"],
  ): Promise<TistyMethods[M]["value"]>;
}
`;
}

const cell = (text) => String(text).replaceAll("|", "\\|");

const table = (head, rows) =>
  [`| ${head.join(" | ")} |`, `| ${head.map(() => ":--").join(" | ")} |`, ...rows.map((row) => `| ${row.map(cell).join(" | ")} |`)].join("\n");

const limitOf = (schema) => {
  if (schema.maxLength !== undefined) return `${schema.minLength ?? 0} to ${schema.maxLength.toLocaleString("en")} characters`;
  if (schema.maxItems !== undefined) {
    const each = schema.items?.maxLength ? `, each ${limitOf(schema.items)}` : "";
    return `up to ${schema.maxItems.toLocaleString("en")}${each}`;
  }
  return "";
};

function answered(schema, contract, before = "") {
  const ref = schema.$ref ?? schema.allOf?.[0]?.$ref;
  const whole = ref ? contract.components.schemas[refName(ref)] : schema;
  return named(whole).flatMap(({ name, one }) => {
    const at = `${before}${name}`;
    const inner = answered(one, contract, `${at}.`);
    const type = inner.length > 0 ? "object" : typeOf(one, at);
    return [[`\`${at}\``, `\`${type}\``, [goingIn(one) && `**It goes away.** ${goingIn(one)}`, one.description].filter(Boolean).join(" ")], ...inner];
  });
}

const LANGUAGES = { en: "English", es: "Español", fr: "Français" };

export function numbersOf(contract) {
  const numbers = Object.entries(contract.components.errors)
    .sort(([a], [b]) => (a < b ? -1 : 1))
    .map(([word, { code }]) => `  ${/^\w+$/.test(word) ? word : JSON.stringify(word)}: ${code},\n`);
  const [major, minor] = contract.info.version.split(".");
  return `// Written by scripts/plugin-kit.mjs from the contract of the plugin API: do not edit.
import type { Refusal } from "tisty-api";

export const API_VERSION = "${major}.${minor}";

export const NUMBERS: Readonly<Record<Refusal, number>> = {
${numbers.join("")}};

export const LIMITS = {
${Object.entries(contract["x-tisty-limits"])
  .map(([name, most]) => `  ${name}: ${most.toLocaleString("en").replaceAll(",", "_")},\n`)
  .join("")}} as const;
`;
}

/** How long a plugin of Tisty's own waits for each call, so none keeps a list of its own by hand. */
export function waitsOf(contract) {
  const byArea = {};
  for (const { name, ...one } of contract.methods) {
    if (one["x-implemented-by"].includes("plugin") || "timeoutMs" in one["x-tisty-limits"]) continue;
    const [area, call] = name.split(".");
    byArea[area] = [...(byArea[area] ?? []), call];
  }
  const areas = Object.keys(byArea)
    .sort()
    .map((area) => `  ${area}: [\n${byArea[area].sort().map((call) => `    ${JSON.stringify(call)},\n`).join("")}  ],\n`);
  return `// Written by scripts/plugin-kit.mjs from the contract of the plugin API: do not edit.

// Past the turn a call may wait for and the time Tisty then takes to do it.
const LATEST_ANSWER_MS = 35_000;

// Tisty answers these once the person has, or once they are written: given up on, a yes is lost or a write is sent twice.
// By area, since a whole name in quotes counts as a call the plugin makes.
const NEVER_LATE: Readonly<Record<string, readonly string[]>> = {
${areas.join("")}};

/** How long to wait for what \`method\` answers, or null for as long as it takes. */
export const patienceFor = (method: string): number | null => {
  const [area = "", call = ""] = method.split(".");
  return NEVER_LATE[area]?.includes(call) ? null : LATEST_ANSWER_MS;
};
`;
}

export function indexOf(contract) {
  const methods = contract.methods.map((one) => [`[\`${one.name}\`](${one.name}.md)`, one.summary]);
  const parts = [`# ${contract.info.title}`, wrapped(contract.info.description, LONGEST_PROSE).join("\n"), table(["Method", "What it does"], methods)];
  return `${parts.join("\n\n")}\n`;
}

const ON_THE_PERSON =
  "It never runs out of time: Tisty answers once the person has, however long they take. Wait for the answer, since nobody would hear their yes.";
const TIMED = "It can run out of time: past `timeoutMs`, Tisty refuses it with `timeout`.";
const UNTIMED =
  "It never runs out of time: Tisty answers once it is written, or refused, however long that takes. Wait for the answer, since sent again it may be written twice.";

export function pageOf(method, contract, words) {
  const capital = (said) => said[0].toUpperCase() + said.slice(1);
  const { of, also = [], may = [] } = method["x-tisty-permissions"];
  const permissions = [...of, ...also, ...may].flatMap(({ id, risk }) =>
    Object.entries(LANGUAGES).map(([tongue, name]) => {
      const can = words[tongue]?.[`pluginCan${id.split(/[.-]/).map(capital).join("")}`];
      const risky = words[tongue]?.[`pluginClass${capital(risk)}`];
      if (!can || !risky) throw new Error(`${id} has no words in ${tongue}`);
      return [`\`${id}\``, name, can, risky];
    }),
  );
  const limits = Object.entries(method["x-tisty-limits"]).map(([name, most]) => [`\`${name}\``, most.toLocaleString("en")]);
  const args = contract.components.schemas[refName(method["x-tisty-args"].$ref)];
  const shapes = shapesOf(args) ?? [args];
  const asked = shapes.flatMap((shape) =>
    named(shape).map(({ name, one, needed }) => [
      `\`${name}\``,
      `\`${typeOf(one, name)}\``,
      needed ? "yes" : "no",
      limitOf(one),
      [goingIn(one) && `**It goes away.** ${goingIn(one)}`, one.description].filter(Boolean).join(" "),
    ]),
  );
  const asks = method["x-tisty-asks-the-person"] === true;
  const lasts = method["x-tisty-limits"].timeoutMs === undefined;
  const answer = answered(method.result.schema, contract);
  const nothing = method.result.schema.type === "null";
  const one = method.examples[0];
  const call = Object.fromEntries(one.params.map(({ name, value }) => [name, value]));
  const parts = [
    `# ${method.name}`,
    wrapped(`${method.summary} ${method.description}`, LONGEST_PROSE).join("\n"),
    `${permissionsOf(method)} Since API ${method["x-tisty-since"]}.`,
    ...(goingIn(method) ? [`**It goes away in the next major version.** ${goingIn(method)}`] : []),
    table(["Permission", "Language", "What the person reads", "Risk"], permissions),
    "## Arguments",
    ...(shapes.length > 1 ? ["One of these shapes, never two at once."] : []),
    table(["Name", "Type", "Required", "Limit", "What it is"], asked),
    "## Answer",
    ...(answer.length > 0 ? [table(["Name", "Type", "What it is"], answer)] : [nothing ? "Nothing: it answers `null`." : `One \`${typeOf(method.result.schema, method.name)}\`.`]),
    "## Errors",
    table(
      ["Error", "Code", "When"],
      Object.entries({ ...contract["x-tisty-errors"], ...method["x-tisty-errors"] })
        .filter(([word]) => !lasts || word !== "timeout")
        .map(([word, when]) => [`\`${word}\``, contract.components.errors[word].code, when]),
    ),
    "## Limits",
    ...(byPlugin(method) ? [] : [asks ? wrapped(ON_THE_PERSON, LONGEST_PROSE).join("\n") : lasts ? UNTIMED : TIMED]),
    table(["Limit", "Most"], limits),
    "## Example",
    byPlugin(method) ? `Tisty calls the plugin with:\n\n${"```"}json\n${JSON.stringify(call, null, 2)}\n${"```"}` : `${"```"}ts\n${nothing ? "" : `const ${method.result.name} = `}await call("${method.name}", ${JSON.stringify(call, null, 2)});\n${"```"}`,
    ...(!nothing ? ["It answers:", `${"```"}json\n${JSON.stringify(one.result.value, null, 2)}\n${"```"}`] : []),
  ];
  return `${parts.join("\n\n")}\n`;
}
