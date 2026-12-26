import { existsSync, readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import ts from "typescript-api";
import { LABELS, LIMITS, TOPICS } from "./plugin-reference-words.mjs";

const LEVELS = ["minimal", "medium", "risky", "critical"];
const LISTS = ["TistyMethods", "PluginMethods", "RefusalData"];
const ROOTS = [...LISTS, "Hello", "Refusal"];
const LONGEST_LINE = 80;

const nameOf = (node) => node.name.text ?? node.name.getText();
const isNever = (type) => type.kind === ts.SyntaxKind.NeverKeyword;
const isText = (type) => ts.isLiteralTypeNode(type) && ts.isStringLiteral(type.literal);

const piecesOf = (type) => (ts.isUnionTypeNode(type) ? type.types.flatMap(piecesOf) : [type]);
const bare = (type) => (ts.isParenthesizedTypeNode(type) ? bare(type.type) : type);
const said = (type) => type.getText().replace(/\s+/g, " ").replace(/\breadonly /g, "").replace(/\bReadonly<(Record<[^<>]*>)>/g, "$1");

const refsIn = (node) => {
  const found = [];
  const walk = (one) => {
    if (ts.isTypeReferenceNode(one)) found.push(one.typeName.getText());
    ts.forEachChild(one, walk);
  };
  walk(node);
  return found;
};

// A field that several shapes have is told once, with every type it takes in them.
const fieldsOf = (shapes) => {
  const fields = new Map();
  for (const shape of shapes) {
    for (const member of shape.members) {
      if (!member.type || isNever(bare(member.type))) continue;
      const name = nameOf(member);
      const one = fields.get(name) ?? { name, types: [], count: 0, optional: false };
      one.types.push(...piecesOf(member.type).map(said).filter((type) => !one.types.includes(type)));
      one.optional ||= Boolean(member.questionToken);
      one.count += 1;
      fields.set(name, one);
    }
  }
  return [...fields.values()].map(({ count, ...one }) => ({ ...one, optional: one.optional || count < shapes.length }));
};

const shapeOf = (node) => {
  if (ts.isInterfaceDeclaration(node)) return { fields: fieldsOf([node]) };
  const pieces = piecesOf(node.type).map(bare);
  if (pieces.every(isText)) return { values: pieces.map((one) => one.literal.text) };
  if (pieces.every(ts.isTypeLiteralNode)) return { fields: fieldsOf(pieces) };
  return { alias: pieces.map(said) };
};

/** The types and the calls that api.d.ts declares, with who reaches each type. */
export const declaredIn = (text) => {
  const source = ts.createSourceFile("api.d.ts", text, ts.ScriptTarget.Latest, true);
  const nodes = new Map(source.statements.filter((one) => ts.isInterfaceDeclaration(one) || ts.isTypeAliasDeclaration(one)).map((one) => [nameOf(one), one]));
  const calls = new Map();
  for (const [root, by] of [["TistyMethods", "plugin"], ["PluginMethods", "tisty"]]) {
    for (const member of nodes.get(root).members) {
      const [args, value] = member.type.members.map((one) => one.type);
      calls.set(nameOf(member), { by, args: said(args), value: piecesOf(value).map(said), refs: [...refsIn(args), ...refsIn(value)] });
    }
  }
  const reached = (names, seen = new Set()) => {
    for (const name of names) {
      if (seen.has(name) || !nodes.has(name)) continue;
      seen.add(name);
      reached(refsIn(nodes.get(name)), seen);
    }
    return seen;
  };
  const users = new Map();
  for (const [call, { refs }] of calls) for (const name of reached(refs)) users.set(name, [...(users.get(name) ?? []), call]);
  const types = new Map();
  for (const name of reached(ROOTS)) if (!LISTS.includes(name)) types.set(name, { ...shapeOf(nodes.get(name)), users: users.get(name) ?? [] });
  return { calls, types };
};

const difference = (some, others) => some.filter((one) => !others.includes(one));

const MOST = /(?:Máximo|Maximum|Up to|Hasta):? (\d[\d\s.,]*\d|\d)(?: (KB|MB))?/g;
const UNITS = { KB: [1000, 1024], MB: [1_000_000, 1024 * 1024] };

/** The limits a text tells that are not the ones of the rules. */
const passedIn = (call, name, text, rules) => {
  const { limits, arguments: held = {} } = rules.calls[call];
  const real = [...Object.values(limits), ...Object.entries(held).flatMap(([path, one]) => (path.split(/[.[]/)[0] === name ? Object.values(one) : []))];
  return [...text.matchAll(MOST)].filter(([, said, unit]) => {
    const value = Number(said.replace(/\D/g, ""));
    return !(UNITS[unit] ?? [1]).some((by) => real.includes(value * by));
  });
};

/** What the words of one language lack, or say of something that is no longer there. */
export const amissIn = ({ calls, types }, rules, words) => {
  const amiss = [];
  const matched = (where, wanted, told) => {
    const names = Object.keys(told ?? {});
    for (const one of difference(wanted, names)) amiss.push(`${where} says nothing of ${one}`);
    for (const one of difference(names, wanted)) amiss.push(`${where} says ${one}, which is not there`);
    for (const one of names) if (told[one] === "") amiss.push(`${where} leaves ${one} empty`);
  };
  matched("calls", [...calls.keys()], words.calls);
  matched("types", [...types.keys()], words.types);
  matched("errors", Object.keys(rules.refusals), words.errors);
  matched("permissions", rules.permissions.map(({ id }) => id), words.permissions);
  for (const [name, { args }] of calls) {
    const told = words.calls[name];
    if (!told) continue;
    if (!told.does) amiss.push(`${name} does not say what it does`);
    matched(`${name}, params`, (types.get(args).fields ?? []).map((one) => one.name), told.params);
    for (const [param, text] of Object.entries(told.params ?? {})) for (const [said] of passedIn(name, param, text, rules)) amiss.push(`${name}, params: ${param} says "${said}", which rules.json does not`);
    matched(`${name}, errors`, rules.calls[name].refusals, told.errors);
  }
  for (const [name, { fields, values }] of types) {
    const told = words.types[name];
    if (!told) continue;
    if (!told.is) amiss.push(`${name} does not say what it is`);
    if (fields) matched(name, fields.map((one) => one.name), told.fields);
    if (values) matched(name, values, told.values);
  }
  for (const [name, told] of Object.entries(words.errors)) if (!told.is || !told.do) amiss.push(`the error ${name} does not say what it is and what to do`);
  return amiss;
};

/** The words of one language, from every file of its folder, or null while there are none. */
export const wordsIn = (folder) => {
  if (!existsSync(folder)) return null;
  const words = { calls: {}, types: {}, errors: {}, permissions: {} };
  for (const file of readdirSync(folder).filter((one) => one.endsWith(".json"))) {
    const told = JSON.parse(readFileSync(join(folder, file), "utf8"));
    if (file === "errors.json") words.errors = told;
    else if (file === "permissions.json") words.permissions = told;
    else {
      for (const kind of ["calls", "types"]) {
        const twice = Object.keys(told[kind] ?? {}).find((one) => one in words[kind]);
        if (twice) throw new Error(`${folder} says ${twice} twice`);
        Object.assign(words[kind], told[kind]);
      }
    }
  }
  return words;
};

const cell = (text) => text.replaceAll("\\|", "|").replaceAll("|", "\\|").replaceAll("\n", " ");
const table = (head, rows) => [`| ${head.join(" | ")} |`, `| ${head.map(() => ":--").join(" | ")} |`, ...rows.map((row) => `| ${row.map(cell).join(" | ")} |`)].join("\n");

const key = (name) => (/^[A-Za-z_$][\w$]*$/.test(name) ? name : JSON.stringify(name));

/** A value as TypeScript writes it, on one line while it fits. */
export const coded = (value, pad = "", taken = 0) => {
  if (value === null || typeof value !== "object") return JSON.stringify(value);
  const inside = `${pad}  `;
  const [open, close] = Array.isArray(value) ? ["[", "]"] : ["{", "}"];
  const entries = Array.isArray(value) ? value.map((one) => ["", one]) : Object.entries(value).map(([name, one]) => [`${key(name)}: `, one]);
  if (!entries.length) return `${open}${close}`;
  const flat = entries.map(([name, one]) => `${name}${coded(one)}`).join(", ");
  const line = open === "{" ? `{ ${flat} }` : `[${flat}]`;
  if (!line.includes("\n") && pad.length + taken + line.length <= LONGEST_LINE) return line;
  return `${open}\n${entries.map(([name, one]) => `${inside}${name}${coded(one, inside, name.length + 1)},\n`).join("")}${pad}${close}`;
};

const headed = (name) => name.toLowerCase().replace(/[^\p{L}\p{N}_-]/gu, "");
const filled = (text, ...values) => values.reduce((whole, value, at) => whole.replaceAll(`{${at}}`, value), text);

/** The handlers written by hand for the calls Tisty makes, by the call each one answers. */
export const handlersIn = (text) => new Map(text.split(/^\/\/ (?=[\w.]+$)/m).slice(1).map((one) => [one.slice(0, one.indexOf("\n")), one.slice(one.indexOf("\n") + 1).trim()]));

/** The pages of the reference in one language, and what fills the marks the written ones leave. */
export const referenceOf = ({ api, rules, contract, handlers, words, code }) => {
  const label = (name, ...values) => filled(LABELS[name][code], ...values);
  const methods = new Map(contract.methods.map((one) => [one.name, one]));
  const digits = new Intl.NumberFormat("en", { useGrouping: true });
  const number = (value) => (value < 10_000 ? String(value) : digits.format(value).replaceAll(",", code === "es" ? " " : ","));

  const topicOf = (call) => TOPICS.find(({ areas }) => areas.includes(call.split(".")[0]));
  const homeOf = (type) => {
    const topics = new Set(api.types.get(type).users.map(topicOf));
    return topics.size === 1 ? [...topics][0] : null;
  };
  const SHARED = { en: "types", es: "tipos" }[code];
  const pageOf = (type) => homeOf(type)?.page[code] ?? SHARED;
  const linkedType = (type, from) => {
    const names = [...new Set(type.match(/\b[A-Z]\w+/g) ?? [])].filter((one) => api.types.has(one));
    if (names.length !== 1 || !listed.includes(names[0])) return `\`${type}\``;
    const page = pageOf(names[0]);
    return `[\`${type}\`](${page === from ? "" : `${page}.md`}#${headed(names[0])})`;
  };
  const typed = (types, from) => types.map((type) => linkedType(type, from)).join(` ${label("or")} `);
  const linkedCall = (call, from) => {
    const page = topicOf(call).page[code];
    return `[\`${call}\`](${page === from ? "" : `${page}.md`}#${headed(call)})`;
  };

  const lasting = (ms) => {
    const [many, one, value] = ms % 60_000 === 0 ? ["minutes", "minute", ms / 60_000] : ["seconds", "second", ms / 1000];
    return value === 1 ? label(one) : label(many, String(value).replace(".", code === "es" ? "," : "."));
  };
  const weighing = (bytes) => {
    const [unit, by] = bytes >= 1024 * 1024 ? ["MB", 1024 * 1024] : ["KB", bytes % 1024 === 0 ? 1024 : 1000];
    return `${number(bytes / by)} ${unit}`;
  };
  const valued = (name, value) => {
    if (name.endsWith("Ms")) return lasting(value);
    if (/bytes$/i.test(name)) return weighing(value);
    if (name === "timeoutSecondsMost") return lasting(value * 1000);
    if (/^(?:height|width|above)/.test(name)) return label("pixels", number(value));
    return number(value);
  };
  const limitsOf = (call) => {
    const { whileMs, callsInAWhile, timeoutMs, ...rest } = rules.calls[call].limits;
    const rows = [];
    if (callsInAWhile) rows.push([label("oftenLabel"), label("often", number(callsInAWhile), lasting(whileMs))]);
    for (const [name, value] of Object.entries(rest)) rows.push([LIMITS[name][code], valued(name, value)]);
    const waits = methods.get(call)["x-tisty-asks-the-person"] ? "waitsPerson" : "waitsWrite";
    rows.push(timeoutMs ? [LIMITS.timeoutMs[code], lasting(timeoutMs)] : [label("waits"), label(waits)]);
    return table([label("limit"), label("value")], rows);
  };

  const level = new Map(rules.permissions.map((one) => [one.id, one.class]));
  const each = (some, by) => some.map(({ id }) => `\`${id}\` (${label(level.get(id)).toLowerCase()})`).join(` ${label(by)} `);
  const permitted = (call) => {
    const { needs, of, also = [] } = methods.get(call)["x-tisty-permissions"];
    if (!of.length) return label("noPermission");
    return [each(of, needs === "any" ? "or" : "and"), also.length && each(also, "and")].filter(Boolean).join(` ${label("and")} `);
  };

  const exampleOf = (call) => {
    if (api.calls.get(call).by === "tisty") return handlers.get(call);
    const { examples, result } = methods.get(call);
    const { args: taken, value } = api.calls.get(call);
    const given = new Map(examples[0].params.map((one) => [one.name, one.value]));
    const args = Object.fromEntries((api.types.get(taken).fields ?? []).flatMap(({ name }) => (given.has(name) ? [[name, given.get(name)]] : [])));
    const fields = value.length === 1 ? (api.types.get(value[0])?.fields ?? []) : [];
    const kept = fields.length && fields.length <= 3 ? `{ ${fields.map(({ name }) => name).join(", ")} }` : result.name;
    const start = value.join() === "null" ? "" : `const ${kept} = `;
    return `${start}await call("${call}", ${coded(args, "", start.length + call.length + 16)});`;
  };

  // The words of a limit are written by hand; the number is always the one of the rules.
  const bounded = (call, name, text) => {
    const { maxLength, maxItems, maximum } = rules.calls[call].arguments?.[name] ?? {};
    const most = maxItems ?? maxLength ?? maximum;
    const numbers = text.replace(/(\d)[ ,.\u00a0](?=\d{3}(?!\d))/g, "$1").match(/\d+/g) ?? [];
    if (most === undefined || numbers.includes(String(most))) return text;
    const of = maxItems !== undefined ? "mostItems" : maxLength !== undefined ? "mostCharacters" : "most";
    return `${text} ${label(of, number(most))}`;
  };

  const card = (call, from) => {
    const { by, args, value } = api.calls.get(call);
    const told = words.calls[call];
    const { "x-tisty-since": since, "x-tisty-permissions": { may = [] } } = methods.get(call);
    const params = api.types.get(args).fields ?? [];
    const isTold = by === "tisty";
    const nothing = value.join() === "null";
    const shape = value.length === 1 ? api.types.get(value[0]) : undefined;
    const errors = Object.entries(told.errors ?? {});
    return [
      `## ${call}`,
      told.does,
      `**${label("permission")}:** ${permitted(call)} · **${label("since")}:** ${label("sinceSaid", since, rules.since[since])}`,
      may.length && label("partly", each(may, "and")),
      isTold && label("fromTisty", call === "command.run" ? "onCommands" : "onAsked"),
      `\`\`\`ts\n${exampleOf(call)}\n\`\`\``,
      told.notes?.map((note) => `- ${note}`).join("\n"),
      `### ${label("parameters")}`,
      params.length
        ? table(
            [label("name"), label("type"), label("required"), label("description")],
            params.map(({ name, types, optional }) => [`\`${name}\``, typed(types, from), label(optional ? "no" : "yes"), bounded(call, name, told.params[name])]),
          )
        : label("noParameters"),
      `### ${label("response")}`,
      nothing ? label(isTold ? "pluggedNothing" : "nothing") : label(isTold ? "plugged" : "returns", typed(value, from)),
      shape?.fields && fieldsTable(value[0], from),
      `### ${label("limits")}`,
      limitsOf(call),
      errors.length && `### ${label("errors")}`,
      errors.length && isTold && label("may"),
      errors.length && table([label("reason"), label("cause")], errors.map(([word, when]) => [`\`${word}\``, when])),
    ]
      .filter(Boolean)
      .join("\n\n");
  };

  const fieldsTable = (type, from) =>
    table(
      [label("name"), label("type"), label("description")],
      api.types.get(type).fields.map(({ name, types }) => [`\`${name}\``, typed(types, from), words.types[type].fields[name]]),
    );

  const typeCard = (type, from, head = "###") => {
    const { fields, values, alias } = api.types.get(type);
    const told = words.types[type];
    return [
      `${head} ${type}`,
      told.is,
      fields?.length && fieldsTable(type, from),
      values && table([label("value"), label("description")], values.map((one) => [`\`${one}\``, told.values[one]])),
      alias && !/^Record<string, never>$/.test(alias.join()) && typed(alias, from),
    ]
      .filter(Boolean)
      .join("\n\n");
  };

  const args = new Set([...api.calls.values()].map((one) => one.args));
  const answers = new Set([...api.calls.values()].map((one) => one.value.join()));
  // The arguments and the answer of a call are told whole in its own card, so only what another type names has one of its own.
  const listed = [...api.types.keys()].filter((one) => (!args.has(one) && !answers.has(one)) || !api.types.get(one).fields || referred(api, one)).sort();

  const pages = new Map();
  for (const topic of TOPICS) {
    const from = topic.page[code];
    const calls = [...api.calls.keys()].filter((one) => topicOf(one) === topic);
    const types = listed.filter((one) => homeOf(one) === topic);
    pages.set(
      from,
      [
        `# ${label("title", topic.title[code])}`,
        topic.is[code],
        table([label("calls"), label("description")], calls.map((call) => [linkedCall(call, from), words.calls[call].does])),
        ...calls.map((call) => card(call, from)),
        types.length && `## ${label("types")}`,
        ...types.map((type) => typeCard(type, from)),
      ]
        .filter(Boolean)
        .join("\n\n")
        .concat("\n"),
    );
  }
  pages.set(SHARED, `${[`# ${label("types")}`, label("typesIntro"), ...listed.filter((one) => !homeOf(one)).map((type) => typeCard(type, SHARED, "##"))].join("\n\n")}\n`);

  const users = (id) => contract.methods.filter(({ "x-tisty-permissions": { of, also = [], may = [] } }) => [...of, ...also, ...may].some((one) => one.id === id)).map(({ name }) => linkedCall(name));
  const marks = {
    groups: `${table([label("topic"), label("calls")], TOPICS.map((topic) => [`[${topic.title[code]}](${topic.page[code]}.md)`, [...api.calls.keys()].filter((one) => topicOf(one) === topic).map((one) => linkedCall(one)).join(", ")]))}\n\n${label("sharedTypes", `${SHARED}.md`)}`,
    errors: table([label("reason"), label("meaning"), label("todo")], Object.keys(rules.refusals).map((word) => [`\`${word}\``, words.errors[word].is, words.errors[word].do])),
    permissions: LEVELS.map((level) => {
      const some = rules.permissions.filter((one) => one.class === level);
      const rows = some.map((one) => [`\`${one.id}\`${one.optional_only ? ` (${label("optionalOnly")})` : ""}`, words.permissions[one.id], users(one.id).join(", ") || "—"]);
      return `## ${label(level)}\n\n${table([label("permission"), label("allows"), label("usedBy")], rows)}`;
    }).join("\n\n"),
  };
  return { pages, marks };
};

const referred = ({ types }, name) => [...types.values()].some(({ fields = [] }) => fields.some((field) => field.types.some((type) => type.split(/\W+/).includes(name))));

// The paragraph after a mark sends whoever reads the file to the data in the repository, and the site shows the data itself.
const MARK = /<!--\s*reference:([\w-]+)\s*-->(?:\n\n[^\n#|<][^\n]*\]\(https:\/\/github\.com\/rgment-dev\/Tisty\/[^\n]*(?=\n|$))?/g;

/** A written page with each mark, and the paragraph that stands in for it, replaced by its data. */
export const markedWith = (text, marks) =>
  text.replace(MARK, (whole, name) => {
    if (!(name in marks)) throw new Error(`the reference has nothing to put in ${whole}`);
    return marks[name];
  });

export const sourcesOf = (root) => {
  const sdk = join(root, "npm", "create-plugin", "template", "sdk");
  const json = (path) => JSON.parse(readFileSync(path, "utf8"));
  return {
    api: declaredIn(readFileSync(join(sdk, "api.d.ts"), "utf8")),
    rules: json(join(sdk, "rules.json")),
    contract: json(join(root, "packages", "tisty-api", "contract", "openrpc.json")),
    handlers: handlersIn(readFileSync(join(root, "docs", "plugins", "reference", "handlers.ts"), "utf8").replaceAll("\r\n", "\n")),
  };
};
