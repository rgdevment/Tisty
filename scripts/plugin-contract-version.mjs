// A plugin written against a published contract keeps working until the major version changes.
import { execFileSync, spawnSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const CONTRACT = "packages/tisty-api/contract/openrpc.json";
const KIT = "create-tisty-plugin/template/sdk/kit.json";
const TAG = /refs\/tags\/(plugin-api-v(\d+)\.(\d+)\.(\d+))$/;
const TEXT = new Set(["description", "title", "examples", "$comment", "x-tisty-since", "x-tisty-deprecated"]);
const RISKS = ["minimal", "medium", "risky", "critical"];
const UNIONS = ["anyOf", "oneOf"];
const MOST = ["maxLength", "maxItems", "maximum", "exclusiveMaximum", "maxProperties"];
const LEAST = ["minLength", "minItems", "minimum", "exclusiveMinimum", "minProperties"];
const OPEN = ["properties", "required", "additionalProperties", "items", "type", "const", "deprecated"];
const TOLD_APART = new Set([...TEXT, ...MOST, ...LEAST, ...OPEN]);
// Of these the larger number is the one that asks more of a plugin.
const TIGHTER_WHEN_LARGER = new Set(["heightLeast", "apartMs", "whileMs"]);
// Only a limit on size can belong to something new alone: any other holds back who already called.
const ON_SIZE = /(Bytes|Characters|Most|Least)$|^(bytes|blocks|decisions|edges|files|headers|itemsAtOnce|keys|levels|nodes|rows)$/;
const METHOD = new Set([
  "name",
  "summary",
  "description",
  "tags",
  "examples",
  "params",
  "errors",
  "result",
  "deprecated",
  "x-implemented-by",
  "x-tisty-args",
  "x-tisty-asks-the-person",
  "x-tisty-deprecated",
  "x-tisty-errors",
  "x-tisty-limits",
  "x-tisty-permissions",
  "x-tisty-since",
]);

const same = (one, other) => JSON.stringify(sorted(one)) === JSON.stringify(sorted(other));

const sorted = (value) => {
  if (Array.isArray(value)) return value.map(sorted);
  if (value === null || typeof value !== "object") return value;
  return Object.fromEntries(
    Object.keys(value)
      .sort()
      .map((key) => [key, sorted(value[key])]),
  );
};

const said = (value) => JSON.stringify(value);

const numbersIn = (version) => /^(\d+)\.(\d+)(?:\.(\d+))?$/.exec(version ?? "")?.slice(1).map((one) => Number(one ?? 0));

const isAfter = (now, was) => {
  const at = now.findIndex((one, index) => one !== was[index]);
  return at >= 0 && now[at] > was[at];
};

const joined = (base, one) => {
  const both = { ...base, ...one };
  if (base.properties || one.properties) both.properties = { ...base.properties, ...one.properties };
  if (base.required || one.required) both.required = [...new Set([...(base.required ?? []), ...(one.required ?? [])])];
  return both;
};

const shapesIn = (schema, schemas) => {
  if (schema === true) return [{}];
  if (schema === false) return [];
  const { $ref, allOf, ...rest } = schema;
  if ($ref) {
    const name = $ref.split("/").at(-1);
    if (!schemas[name]) throw new Error(`the contract names ${$ref}, which is not in it`);
    return shapesIn(joined(schemas[name], allOf ? { ...rest, allOf } : rest), schemas);
  }
  if (allOf) {
    const whole = allOf.map((one) => shapesIn(one, schemas));
    if (whole.some((one) => one.length !== 1)) {
      if (whole.length !== 1) throw new Error("the contract joins shapes this does not compare");
      return whole[0].flatMap((one) => shapesIn(joined(one, rest), schemas));
    }
    return shapesIn(
      whole.reduce((all, [one]) => joined(all, one), rest),
      schemas,
    );
  }
  const union = UNIONS.find((one) => rest[one]);
  if (union) {
    const { [union]: each, ...base } = rest;
    return each.flatMap((one) => shapesIn(one, schemas)).flatMap((one) => shapesIn(joined(base, one), schemas));
  }
  if (rest.enum) {
    const { enum: each, ...base } = rest;
    return each.map((one) => ({ ...base, const: one }));
  }
  if (Array.isArray(rest.type)) return rest.type.map((type) => ({ ...rest, type }));
  return [rest];
};

const typeOf = (shape) => {
  if ("const" in shape) return shape.const === null ? "null" : typeof shape.const;
  return shape.type === "integer" ? "number" : (shape.type ?? "anything");
};

const constsOf = (shape, schemas) =>
  Object.entries(shape.properties ?? {}).flatMap(([name, one]) => {
    const each = shapesIn(one, schemas);
    return each.length === 1 && "const" in each[0] ? [[name, each[0].const]] : [];
  });

const named = (shape, schemas) => {
  if ("const" in shape) return said(shape.const);
  const tag = constsOf(shape, schemas).map(([name, value]) => `${name} ${said(value)}`);
  const fields = Object.keys(shape.properties ?? {});
  if (tag.length > 0) return `the one with ${tag.join(" and ")}`;
  return fields.length > 0 ? `an object with ${fields.join(", ")}` : typeOf(shape);
};

const fits = (value, shape) => {
  if (typeOf({ const: value }) !== typeOf(shape)) return typeOf(shape) === "anything";
  if ("const" in shape) return same(value, shape.const);
  const size = typeof value === "string" ? value.length : value;
  const most = shape.maxLength ?? shape.maximum ?? Infinity;
  const least = shape.minLength ?? shape.minimum ?? -Infinity;
  const plain = !Object.keys(shape).some((key) => !TOLD_APART.has(key));
  return plain && !(shape.type === "integer" && !Number.isInteger(value)) && size <= most && size >= least;
};

const namesIn = (value) => {
  if (value === null || typeof value !== "object") return [];
  return Object.entries(value).flatMap(([key, one]) => (key === "$ref" ? [one.split("/").at(-1)] : namesIn(one)));
};

const movedIn = (was, now) => {
  const names = Object.keys(now).filter((name) => !same(was[name], now[name]));
  const all = new Set(names);
  for (let before = -1; before !== all.size; ) {
    before = all.size;
    for (const [name, one] of Object.entries(now)) if (namesIn(one).some((held) => all.has(held))) all.add(name);
  }
  return all;
};

const HERE = "\u0000";

const nothing = () => ({ breaks: [], adds: [], fresh: [], unannounced: [] });

class Changes {
  constructor(was, now, moved) {
    this.was = was;
    this.now = now;
    this.found = nothing();
    this.moved = moved;
    this.open = [];
    this.known = [];
    this.cut = Infinity;
  }

  breaks(said) {
    this.found.breaks.push(said);
  }

  adds(said) {
    this.found.adds.push(said);
  }

  // Tried apart, so that a shape that does not match leaves nothing behind.
  tried(work) {
    const { found } = this;
    this.found = nothing();
    work();
    const tried = this.found;
    this.found = found;
    return tried;
  }

  keep(tried, at = HERE) {
    const placed = (one) => (typeof one === "string" ? one.replace(HERE, at) : { ...one, what: one.what.replace(HERE, at) });
    for (const [list, all] of Object.entries(tried)) this.found[list].push(...all.map(placed));
  }

  value(was, now, at, fromPlugin) {
    if (same(was, now) && !namesIn(now).some((name) => this.moved.has(name))) return;
    const isThis = (one) => one.was === was && one.now === now && one.fromPlugin === fromPlugin;
    const depth = this.open.findIndex(isThis);
    if (depth >= 0) {
      this.cut = Math.min(this.cut, depth);
      return;
    }
    let pair = this.known.find(isThis);
    if (!pair) {
      const outer = this.cut;
      this.cut = Infinity;
      pair = { was, now, fromPlugin };
      this.open.push(pair);
      pair.found = this.tried(() => this.shapes(was, now, HERE, fromPlugin));
      this.open.pop();
      // What leaned on a pair still being compared is not whole, so it is not kept for later.
      if (this.cut >= this.open.length) this.known.push(pair);
      this.cut = Math.min(outer, this.cut < this.open.length ? this.cut : Infinity);
    }
    this.keep(pair.found, at);
  }

  shapes(was, now, at, fromPlugin) {
    const before = shapesIn(was, this.was);
    const after = shapesIn(now, this.now);
    const [from, into] = fromPlugin ? [before, after] : [after, before];
    const met = new Set();
    for (const one of from) {
      const best = this.closest(one, into, at, fromPlugin);
      if (best) {
        met.add(best.shape);
        this.keep(best.found);
      } else if (fromPlugin) this.breaks(`${at} no longer takes ${named(one, this.was)}`);
      else if (grows(one, into, this.now, this.was)) this.adds(`${at} may also bring ${named(one, this.now)}`);
      else this.breaks(`${at} may bring ${named(one, this.now)}, which it never did`);
    }
    for (const one of into.filter((shape) => !met.has(shape))) {
      if (fromPlugin) this.adds(`${at} also takes ${named(one, this.now)}`);
      else this.breaks(`${at} no longer brings ${named(one, this.was)}`);
    }
  }

  closest(one, into, at, fromPlugin) {
    const [mine, theirs] = fromPlugin ? [this.was, this.now] : [this.now, this.was];
    const tag = new Map(constsOf(one, mine));
    const alike = into.filter((shape) => {
      if ("const" in one) return fits(one.const, shape);
      if ("const" in shape) return false;
      if (typeOf(shape) !== typeOf(one)) return typeOf(shape) === "anything";
      return constsOf(shape, theirs).every(([name, value]) => !tag.has(name) || same(tag.get(name), value));
    });
    const tries = alike.map((shape) => ({
      shape,
      found: this.tried(() => {
        if (!("const" in one)) this.shape(fromPlugin ? one : shape, fromPlugin ? shape : one, at, fromPlugin);
        else if (!("const" in shape)) this.adds(`${at} ${fromPlugin ? "takes" : "brings"} ${fromPlugin ? "more" : "less"} than it did`);
      }),
    }));
    return tries.sort((a, b) => a.found.breaks.length - b.found.breaks.length)[0];
  }

  shape(was, now, at, fromPlugin) {
    if (typeOf(was) !== typeOf(now)) {
      this.adds(`${at} ${fromPlugin ? "takes more" : "brings less"} than it did`);
      return;
    }
    if (was.type !== now.type) {
      const wider = now.type === "number";
      if (wider === fromPlugin) this.adds(`${at} takes a wider number`);
      else this.breaks(`${at} goes from ${was.type} to ${now.type}`);
    }
    this.bounds(was, now, at, fromPlugin);
    this.fields(was, now, at, fromPlugin);
    if (was.items !== undefined || now.items !== undefined) this.value(was.items ?? true, now.items ?? true, `${at}[]`, fromPlugin);
    this.others(was, now, at, fromPlugin);
    if (now.deprecated && !was.deprecated) this.adds(`${at} is announced as going away`);
    for (const key of new Set([...Object.keys(was), ...Object.keys(now)])) {
      if (TOLD_APART.has(key) || same(was[key], now[key])) continue;
      const looser = fromPlugin ? !(key in now) : !(key in was);
      if (looser) this.adds(`${at} changes its ${key}`);
      else this.breaks(`${at} changes its ${key}`);
    }
  }

  bounds(was, now, at, fromPlugin) {
    for (const [keys, none] of [
      [MOST, Infinity],
      [LEAST, -Infinity],
    ]) {
      for (const key of keys) {
        const [before, after] = [was[key] ?? none, now[key] ?? none];
        if (before === after) continue;
        const wider = none === Infinity ? after > before : after < before;
        const told = `${at} goes from ${key} ${was[key] ?? "none"} to ${now[key] ?? "none"}`;
        const safe = fromPlugin ? wider : !wider || none === Infinity;
        if (safe) this.adds(told);
        else this.breaks(told);
      }
    }
  }

  fields(was, now, at, fromPlugin) {
    const [before, after] = [was.properties ?? {}, now.properties ?? {}];
    const [needed, needs] = [new Set(was.required), new Set(now.required)];
    for (const [name, one] of Object.entries(before)) {
      const field = `${at}.${name}`;
      if (!(name in after)) {
        this.breaks(`${field} is gone`);
        if (!one.deprecated) this.found.unannounced.push(field);
        continue;
      }
      if (after[name].deprecated && !one.deprecated) this.adds(`${field} is announced as going away`);
      if (needed.has(name) !== needs.has(name)) {
        const safe = fromPlugin ? needed.has(name) : needs.has(name);
        if (safe) this.adds(`${field} is ${needs.has(name) ? "always there" : "no longer needed"}`);
        else this.breaks(`${field} is ${needs.has(name) ? "now needed" : "no longer always there"}`);
      }
      this.value(one, after[name], field, fromPlugin);
    }
    for (const [name, one] of Object.entries(after)) {
      if (name in before) continue;
      const field = `${at}.${name}`;
      if (fromPlugin && needs.has(name)) this.breaks(`${field} is new and needed`);
      else this.adds(`${field} is new`);
      this.found.fresh.push({ what: field, since: one["x-tisty-since"] });
    }
  }

  others(was, now, at, fromPlugin) {
    const [before, after] = [was.additionalProperties ?? true, now.additionalProperties ?? true];
    if (same(before, after) && typeof before === "boolean") return;
    if (typeof before === "boolean" && typeof after === "boolean") {
      if (fromPlugin && !after) this.breaks(`${at} no longer takes other fields`);
      else this.adds(`${at} ${after ? "may carry" : "carries no"} other fields`);
      return;
    }
    this.value(before, after, `${at}.*`, fromPlugin);
  }
}

// A closed list a plugin already chooses among: one more is told apart from those it knows, as a new word is.
const grows = (one, known, mine, theirs) => {
  if ("const" in one) return known.some((shape) => "const" in shape && typeOf(shape) === typeOf(one));
  const tag = constsOf(one, mine).map(([name]) => name);
  const objects = known.filter((shape) => shape.type === "object");
  return objects.length > 0 && tag.some((name) => objects.every((shape) => constsOf(shape, theirs).some(([other]) => other === name)));
};

const enough = (held, { needs, of, also = [] }) => {
  const ids = of.map(({ id }) => id);
  const main = ids.length === 0 || (needs === "any" ? ids.some((id) => held.has(id)) : ids.every((id) => held.has(id)));
  return main && also.every(({ id }) => held.has(id));
};

const inOrder = ({ needs, of, also = [], may = [] }) => ({ needs, of: byId(of), also: byId(also), may: byId(may) });
const byId = (rules) => rules.toSorted((a, b) => (a.id < b.id ? -1 : 1));

const permissions = (was, now, changes, grew) => {
  if (same(inOrder(was), inOrder(now))) return;
  const held = was.needs === "any" && was.of.length > 1 ? [] : was.of;
  const known = new Set([...held, ...(was.also ?? []), ...(was.may ?? [])].map(({ id }) => id));
  for (const { id } of now.may ?? []) if (!grew && !known.has(id)) changes.breaks(`part of it may no longer be done without ${id}`);
  const also = (was.also ?? []).map(({ id }) => id);
  const ids = was.of.map(({ id }) => id);
  const holders = was.needs === "any" && ids.length > 0 ? ids.map((id) => [id, ...also]) : [[...ids, ...also]];
  const left = holders.find((held) => !enough(new Set(held), now));
  if (left) changes.breaks(`who holds ${left.join(" and ") || "no permission"} may no longer call it`);
  else changes.adds("its permission changes");
  const reach = (one) => new Map([...one.of, ...(one.also ?? []), ...(one.may ?? [])].map(({ id, risk, ...rest }) => [id, rest]));
  const [before, after] = [reach(was), reach(now)];
  for (const [id, rest] of after) {
    if (before.has(id) && !same(before.get(id), rest)) changes.breaks(`${id} reaches something else`);
  }
};

const limits = (was, now, changes) => {
  const grew = changes.found.adds.length > 0;
  for (const name of new Set([...Object.keys(was), ...Object.keys(now)])) {
    const [before, after] = [was[name], now[name]];
    if (before === after) continue;
    const larger = after > before;
    const looser = after === undefined || (before === undefined ? grew && ON_SIZE.test(name) : larger !== TIGHTER_WHEN_LARGER.has(name));
    const told = `its limit ${name} goes from ${before ?? "none"} to ${after ?? "none"}`;
    if (looser) changes.adds(told);
    else changes.breaks(told);
  }
};

const refusals = (was, now, changes) => {
  const [before, after] = [Object.keys(was), Object.keys(now)];
  for (const word of after.filter((one) => !before.includes(one))) changes.adds(`it may also be refused as ${word}`);
  for (const word of before.filter((one) => !after.includes(one))) changes.adds(`it is no longer refused as ${word}`);
};

const ofMethod = (was, now, changes) => {
  const answeredByPlugin = was["x-implemented-by"].includes("plugin");
  changes.value(was["x-tisty-args"], now["x-tisty-args"], "arguments", !answeredByPlugin);
  changes.value(was.result.schema, now.result.schema, "answer", answeredByPlugin);
  const grew = changes.found.adds.length > 0;
  limits(was["x-tisty-limits"], now["x-tisty-limits"], changes);
  permissions(was["x-tisty-permissions"], now["x-tisty-permissions"], changes, grew);
  refusals(was["x-tisty-errors"], now["x-tisty-errors"], changes);
  if (!same(was["x-implemented-by"].toSorted(), now["x-implemented-by"].toSorted())) changes.breaks("somebody else answers it");
  if (was["x-tisty-since"] !== now["x-tisty-since"]) changes.breaks("it says it came in another version");
  const [waited, waits] = [Boolean(was["x-tisty-asks-the-person"]), Boolean(now["x-tisty-asks-the-person"])];
  if (!waited && waits) changes.breaks("it now waits for the person");
  if (waited && !waits) changes.adds("it no longer waits for the person");
  if (!was.deprecated && now.deprecated) changes.adds("it is announced as going away");
  for (const key of new Set([...Object.keys(was), ...Object.keys(now)])) {
    if (!METHOD.has(key) && !same(was[key], now[key])) changes.breaks(`it changes its ${key}`);
  }
};

const reachOf = (was, now) => {
  if (same(was, now)) return "same";
  if (!was) return now.needed ? "narrower" : "wider";
  return now && now.by === was.by && was.needed && !now.needed ? "wider" : "narrower";
};

const permissionOf = (id, was, now, changes, announced) => {
  if (!now) {
    changes.breaks(`${id} is gone`);
    if (!announced) changes.found.unannounced.push(id);
    return;
  }
  const risk = RISKS.indexOf(now.risk) - RISKS.indexOf(was.risk);
  if (risk > 0) changes.breaks(`${id} goes from ${was.risk} to ${now.risk}`);
  if (risk < 0) changes.adds(`${id} goes from ${was.risk} to ${now.risk}`);
  const reach = reachOf(was.reach, now.reach);
  if (reach === "narrower") changes.breaks(`${id} is narrowed another way`);
  if (reach === "wider") changes.adds(`${id} is narrowed another way`);
  for (const [key, told] of [
    ["optionalOnly", "asked for only as optional"],
    ["changesTisty", "kept for Tisty's own plugins"],
  ]) {
    if (Boolean(was[key]) === Boolean(now[key])) continue;
    const said = `${id} is ${now[key] ? "now" : "no longer"} ${told}`;
    if (now[key]) changes.breaks(said);
    else changes.adds(said);
  }
};

// What grows with no new version: a plugin that needs a word added later says so in `tisty`, and none may go.
const GROWING = ["licenses"];

// A plugin sends its manifest, so it is judged as the arguments of a call are.
const ofManifest = (was, now, changes) => {
  changes.value(was.fields, now.fields, "manifest.json", true);
  // Before what follows adds anything, or a first limit on something old would pass as that of something new.
  limits(was.limits, now.limits, changes);
  const announced = (of, one) => Boolean(was.going[of]?.[one]);
  for (const [kind, words] of Object.entries(was.words)) {
    for (const word of words.filter((one) => !now.words[kind]?.includes(one))) {
      changes.breaks(`${kind} no longer takes ${word}`);
      if (!announced(kind, word)) changes.found.unannounced.push(`${word} in ${kind}`);
    }
  }
  for (const [kind, words] of Object.entries(now.words).filter(([one]) => !GROWING.includes(one))) {
    for (const word of words.filter((one) => !was.words[kind]?.includes(one))) changes.adds(`${kind} also takes ${word}`);
  }
  for (const [kind, words] of Object.entries(now.refuses)) {
    for (const word of words.filter((one) => !was.refuses[kind]?.includes(one))) changes.breaks(`${kind} also refuses ${word}`);
  }
  for (const [kind, words] of Object.entries(was.refuses)) {
    for (const word of words.filter((one) => !now.refuses[kind]?.includes(one))) changes.adds(`${kind} no longer refuses ${word}`);
  }
  for (const [id, one] of Object.entries(was.permissions)) permissionOf(id, one, now.permissions[id], changes, announced("permissions", id));
  for (const id of Object.keys(now.permissions)) if (!(id in was.permissions)) changes.adds(`${id} is a new permission`);
  for (const [of, all] of Object.entries(now.going)) {
    for (const one of Object.keys(all).filter((each) => !announced(of, each))) changes.adds(`${one} in ${of} is announced as going away`);
  }
};

export const compared = (was, now) => {
  const all = nothing();
  const [shapes, today] = [was.components.schemas, now.components.schemas];
  const moved = movedIn(shapes, today);
  const still = (one, other) => same(one, other) && !namesIn(other).some((name) => moved.has(name));
  const under = (name, work) => {
    const changes = new Changes(shapes, today, moved);
    work(changes);
    const each = (list) => [...new Set(list)].map((one) => `${name}: ${one}`);
    const { breaks, adds, fresh, unannounced } = changes.found;
    all.breaks.push(...each(breaks));
    all.adds.push(...each(adds));
    all.unannounced.push(...each(unannounced));
    all.fresh.push(...fresh.map(({ what, since }) => ({ what: `${name}: ${what}`, since })));
  };
  const after = new Map(now.methods.map((one) => [one.name, one]));
  const before = new Map(was.methods.map((one) => [one.name, one]));
  for (const [name, one] of before) {
    const kept = after.get(name);
    if (kept && still(one, kept)) continue;
    if (kept) under(name, (changes) => ofMethod(one, kept, changes));
    else {
      all.breaks.push(`${name}: it is gone`);
      if (!one.deprecated) all.unannounced.push(name);
    }
  }
  for (const [name, one] of after) {
    if (before.has(name)) continue;
    all.adds.push(`${name}: it is new`);
    all.fresh.push({ what: name, since: one["x-tisty-since"] });
  }
  under("a message", (changes) => limits(was["x-tisty-limits"] ?? {}, now["x-tisty-limits"] ?? {}, changes));
  const [greeted, greets] = [was["x-tisty-hello"], now["x-tisty-hello"]];
  if (greeted && !greets) all.breaks.push("the greeting: it is gone");
  if (greeted && greets) under("the greeting", (changes) => changes.value(greeted, greets, "what it says", false));
  if (!greeted && greets) all.adds.push("the greeting: it is new");
  const [asked, asks] = [was["x-tisty-manifest"], now["x-tisty-manifest"]];
  if (asked && !asks) all.breaks.push("the manifest: it is gone");
  if (asked && asks) under("the manifest", (changes) => ofManifest(asked, asks, changes));
  if (!asked && asks) all.adds.push("the manifest: it is new");
  const [words, known] = [now.components.errors, was.components.errors];
  for (const [word, one] of Object.entries(known)) {
    if (!same(one, words[word])) all.breaks.push(`the refusal ${word}: ${words[word] ? "its number or its word changes" : "it is gone"}`);
  }
  for (const word of Object.keys(words)) if (!(word in known)) all.adds.push(`the refusal ${word}: it is new`);
  const [carries, carried] = [now["x-tisty-error-data"] ?? {}, was["x-tisty-error-data"] ?? {}];
  for (const [word, one] of Object.entries(carried)) {
    if (carries[word]) under(`the refusal ${word}`, (changes) => changes.value(one, carries[word], "data", false));
    else all.breaks.push(`the refusal ${word}: it no longer carries data`);
  }
  for (const word of Object.keys(carries)) if (!(word in carried)) all.adds.push(`the refusal ${word}: it now carries data`);
  return all;
};

export const judged = (was, now) => {
  const [before, after] = [numbersIn(was.info.version), numbersIn(now.info.version)];
  if (!after) return [`the contract says ${now.info.version}, which is no version`];
  if (isAfter(before, after)) return [`the contract goes from ${was.info.version} back to ${now.info.version}`];
  const { breaks, adds, fresh, unannounced } = compared(was, now);
  const major = after[0] > before[0];
  const minor = major || after[1] > before[1];
  const wrong = [];
  if (!major) wrong.push(...breaks.map((one) => `${one}. A plugin written for ${was.info.version} would break: it takes a new major version`));
  else wrong.push(...unannounced.map((one) => `${one} is gone, and no version before marked it as deprecated`));
  if (!minor) wrong.push(...adds.map((one) => `${one}. It takes a new minor version, after ${was.info.version}`));
  else {
    const newest = after.slice(0, 2).join(".");
    for (const { what, since } of fresh) {
      const from = numbersIn(since);
      if (!from || !isAfter(from, before) || isAfter(from, after)) wrong.push(`${what}: it is new, so its x-tisty-since is ${newest}`);
    }
  }
  return wrong;
};

/// The kit goes to who writes a plugin only with a version, so a change of its files takes one.
export const kitJudged = (was, now) =>
  same(was.files, now.files) || isAfter(numbersIn(now.api), numbersIn(was.api))
    ? []
    : [`what a plugin carries of Tisty changed since ${was.api}, and nobody would get it: it takes a new version of the contract, a patch at least`];

export const newestTag = (lines) =>
  lines
    .map((line) => TAG.exec(line))
    .filter(Boolean)
    .map(([, tag, ...numbers]) => ({ tag, numbers: numbers.map(Number) }))
    .sort((a, b) => (isAfter(a.numbers, b.numbers) ? -1 : 1))[0]?.tag;

const git = (...args) => execFileSync("git", args, { encoding: "utf8", maxBuffer: 64 * 1024 * 1024 });

const checked = () => {
  const root = join(dirname(fileURLToPath(import.meta.url)), "..");
  const published = spawnSync("git", ["ls-remote", "--tags", "origin", "refs/tags/plugin-api-v*"], { encoding: "utf8" });
  if (published.status !== 0) {
    console.error(`x  the published versions of the plugin contract could not be read: ${published.stderr.trim()}`);
    process.exitCode = 1;
    return;
  }
  const tag = newestTag(published.stdout.split(/\r?\n/));
  if (!tag) {
    console.log("ok no version of the plugin contract is published yet, so there is nothing to compare with");
    return;
  }
  // With a depth, a whole clone would be cut short for good.
  const depth = git("rev-parse", "--is-shallow-repository").trim() === "true" ? ["--depth=1"] : [];
  git("fetch", "--quiet", "--no-tags", ...depth, "origin", `refs/tags/${tag}`);
  const was = JSON.parse(git("show", `FETCH_HEAD:${CONTRACT}`));
  const now = JSON.parse(readFileSync(join(root, CONTRACT), "utf8"));
  const kitThen = spawnSync("git", ["show", `FETCH_HEAD:${KIT}`], { encoding: "utf8" });
  const wrong = [
    ...judged(was, now),
    ...(kitThen.status === 0 ? kitJudged(JSON.parse(kitThen.stdout), JSON.parse(readFileSync(join(root, KIT), "utf8"))) : []),
  ];
  const mark = process.env.GITHUB_ACTIONS ? "::error::" : "x  ";
  for (const one of wrong) console.error(`${mark}${one}`);
  if (wrong.length > 0) process.exitCode = 1;
  else console.log(`ok the plugin contract keeps what ${tag} promised`);
};

if (process.argv[1] === fileURLToPath(import.meta.url)) checked();
