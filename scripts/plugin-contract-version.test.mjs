import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { compared, judged, kitJudged, newestTag } from "./plugin-contract-version.mjs";

const TEXT = { type: "string" };
const NIL = { type: "null" };
const obj = (properties = {}, required = []) => ({ type: "object", properties, required, additionalProperties: false });
const list = (...words) => ({ type: "string", enum: words });
const ref = (name) => ({ $ref: `#/components/schemas/${name}` });
const allow = (needs, ...ids) => ({ needs, of: ids.map((id) => ({ id, risk: "low" })) });
const refusal = { gone: { code: 1, message: "gone" } };

const method = ({ name = "a.do", args = obj(), answer = NIL, by = ["tisty"], limits = {}, needs = allow("all", "x"), ...rest } = {}) => ({
  name,
  params: [],
  result: { name: "out", schema: answer },
  "x-implemented-by": by,
  "x-tisty-args": args,
  "x-tisty-errors": {},
  "x-tisty-limits": limits,
  "x-tisty-permissions": needs,
  "x-tisty-since": "1.0",
  ...rest,
});

const contract = ({ version = "1.0.0", methods = [method()], schemas = {}, errors = refusal } = {}) => ({
  info: { version },
  methods,
  components: { schemas, errors },
});

const diff = (was, now) => compared(contract({ methods: [method(was)] }), contract({ methods: [method(now)] }));
const breaks = (was, now) => assert.notDeepEqual(diff(was, now).breaks, [], JSON.stringify(now));
const adds = (was, now) => {
  const found = diff(was, now);
  assert.deepEqual(found.breaks, []);
  assert.notDeepEqual(found.adds, [], JSON.stringify(now));
};
const free = (was, now) => assert.deepEqual(diff(was, now), { breaks: [], adds: [], fresh: [], unannounced: [] });
const args = (properties, required) => ({ args: obj(properties, required) });
const answer = (properties, required) => ({ answer: obj(properties, required) });
const takes = (schema) => args({ v: schema });
const gives = (schema) => answer({ v: schema });
const plugin = (more) => ({ by: ["plugin"], ...more });
const released = (version, was, now) =>
  judged(contract({ methods: was.map(method) }), contract({ version, methods: now.map(method) }));

test("removing or renaming a method breaks", () => {
  for (const now of [[], [method({ name: "a.redo" })]]) {
    assert.notDeepEqual(compared(contract(), contract({ methods: now })).breaks, []);
  }
});

test("removing or renaming an argument or an answer field breaks", () => {
  for (const side of [args, answer]) {
    breaks(side({ v: TEXT }), side({}));
    breaks(side({ v: TEXT }), side({ w: TEXT }));
  }
});

test("an argument that becomes required, or a new required one, breaks", () => {
  breaks(args({ v: TEXT }), args({ v: TEXT }, ["v"]));
  breaks(args({}), args({ v: TEXT }, ["v"]));
});

test("a narrower argument breaks", () => {
  breaks(takes({ ...TEXT, maxLength: 9 }), takes({ ...TEXT, maxLength: 8 }));
  breaks(takes(TEXT), takes({ ...TEXT, maxLength: 8 }));
  breaks(takes({ ...TEXT, minLength: 1 }), takes({ ...TEXT, minLength: 2 }));
  breaks(takes(list("a", "b")), takes(list("a")));
  breaks(takes(TEXT), takes(list("a", "b")));
  breaks(takes({ type: ["string", "null"] }), takes(TEXT));
});

test("swapping the permission for another breaks", () => {
  breaks({ needs: allow("all", "x") }, { needs: allow("all", "y") });
});

test("removing a value the answer could bring breaks", () => {
  breaks(gives(list("a", "b")), gives(list("a")));
});

test("an answer that may now be null or a type it never was breaks", () => {
  breaks(gives(TEXT), gives({ type: ["string", "null"] }));
  breaks(gives(TEXT), gives({ type: "number" }));
  breaks(gives(TEXT), gives({ anyOf: [TEXT, { type: "boolean" }] }));
});

test("an answer field that is no longer always there breaks", () => {
  breaks(answer({ v: TEXT }, ["v"]), answer({ v: TEXT }));
});

test("a refusal whose number changes breaks", () => {
  const now = contract({ errors: { gone: { code: 2, message: "gone" } } });
  assert.notDeepEqual(compared(contract(), now).breaks, []);
});

test("a method that starts to wait for the person breaks", () => {
  breaks({}, { "x-tisty-asks-the-person": true });
});

test("a limit that tightens breaks and one that loosens is an addition", () => {
  const at = (name, value) => ({ limits: { [name]: value } });
  breaks(at("timeoutMs", 50), at("timeoutMs", 40));
  adds(at("timeoutMs", 40), at("timeoutMs", 50));
  for (const name of ["heightLeast", "apartMs", "whileMs"]) {
    breaks(at(name, 40), at(name, 50));
    adds(at(name, 50), at(name, 40));
  }
});

test("a first limit on size breaks alone and is an addition when it comes with a new argument", () => {
  for (const name of ["textCharacters", "aboveMost", "storeBytes", "rows"]) {
    breaks({}, { limits: { [name]: 50 } });
    adds({}, { limits: { [name]: 50 }, ...args({ v: TEXT }) });
  }
});

test("a first limit on how often or how long breaks whatever else is new", () => {
  for (const name of ["timeoutMs", "callsADay", "apartMs", "runningAtOnce", "callsInAWhile", "whileMs"]) {
    breaks({}, { limits: { [name]: 50 }, ...args({ v: TEXT }) });
  }
});

test("a change in a keyword or a method key nobody knows breaks", () => {
  for (const side of [takes, gives]) breaks(side({ ...TEXT, pattern: "a" }), side({ ...TEXT, pattern: "b" }));
  breaks({ "x-new": 1 }, { "x-new": 2 });
});

test("new methods, arguments and answer fields are additions", () => {
  const now = contract({ methods: [method(), method({ name: "a.more" })] });
  assert.deepEqual(compared(contract(), now).breaks, []);
  assert.notDeepEqual(compared(contract(), now).adds, []);
  adds(args({}), args({ v: TEXT }));
  adds(answer({}), answer({ v: TEXT }));
});

test("one more word in a closed list of an answer and a wider argument are additions", () => {
  adds(gives(list("a", "b")), gives(list("a", "b", "c")));
  adds(takes({ ...TEXT, maxLength: 8 }), takes({ ...TEXT, maxLength: 9 }));
  adds(takes({ ...TEXT, minLength: 2 }), takes({ ...TEXT, minLength: 1 }));
  adds(takes(list("a")), takes(list("a", "b")));
  adds(takes(list("a")), takes(TEXT));
  adds(takes(TEXT), takes({ type: ["string", "null"] }));
});

test("a new alternative permission is an addition", () => {
  adds({ needs: allow("any", "x") }, { needs: allow("any", "x", "y") });
});

test("a method, argument or answer field that becomes deprecated is an addition", () => {
  adds({}, { deprecated: true });
  adds(takes(TEXT), takes({ ...TEXT, deprecated: true }));
  adds(gives(TEXT), gives({ ...TEXT, deprecated: true }));
});

test("words for people change freely", () => {
  for (const key of ["summary", "description", "examples"]) free({ [key]: "a" }, { [key]: "b" });
  for (const key of ["title", "description", "examples"]) free(takes({ ...TEXT, [key]: "a" }), takes({ ...TEXT, [key]: "b" }));
});

test("a renamed schema with the same content is free", () => {
  const under = (name) => contract({ methods: [method({ args: ref(name), answer: ref(name) })], schemas: { [name]: obj({ v: TEXT }) } });
  assert.deepEqual(compared(under("One"), under("Two")), { breaks: [], adds: [], fresh: [], unannounced: [] });
});

test("keys in another order are free", () => {
  free(takes({ type: "string", maxLength: 3 }), takes({ maxLength: 3, type: "string" }));
});

test("required, tags, words and types in another order are free", () => {
  free(args({ v: TEXT, w: TEXT }, ["v", "w"]), args({ v: TEXT, w: TEXT }, ["w", "v"]));
  free({ tags: [{ name: "a" }, { name: "b" }] }, { tags: [{ name: "b" }, { name: "a" }] });
  free(gives(list("a", "b")), gives(list("b", "a")));
  free(takes({ type: ["string", "null"] }), takes({ type: ["null", "string"] }));
});

test("a permission only part of a call needs comes with a new part, and is never asked for the whole of it", () => {
  const partly = { ...allow("all", "x"), may: allow("all", "y").of };
  const whole = { ...allow("all", "x"), also: allow("all", "y").of };
  breaks({}, { needs: partly });
  breaks({ limits: { runningAtOnce: 4 } }, { limits: { runningAtOnce: 99 }, needs: partly });
  breaks({ needs: allow("any", "x", "y") }, { needs: { ...allow("any", "x", "y"), may: allow("all", "y").of } });
  adds(args({ v: TEXT }, ["v"]), { ...args({ v: TEXT, w: TEXT }, ["v"]), needs: partly });
  breaks({ needs: partly }, { needs: whole });
  adds({ needs: whole }, { needs: partly });
  adds({ needs: partly }, {});
});

test("permissions listed in another order are free", () => {
  free({ needs: allow("all", "x", "y") }, { needs: allow("all", "y", "x") });
});

test("what a plugin answers to Tisty is judged the other way round", () => {
  adds(plugin(args({})), plugin(args({ v: TEXT })));
  breaks(plugin(args({ v: TEXT })), plugin(args({})));
  breaks(plugin(answer({})), plugin(answer({ v: TEXT }, ["v"])));
});

test("the same shared schema gets opposite verdicts as an argument and as an answer", () => {
  const under = (required) =>
    contract({ methods: [method({ args: ref("S"), answer: ref("S") })], schemas: { S: obj({ v: TEXT }, required) } });
  const found = compared(under(["v"]), under([]));
  assert.match(found.breaks.join(), /^a\.do: answer\.v [^,]*$/);
  assert.match(found.adds.join(), /^a\.do: arguments\.v [^,]*$/);
});

test("a schema that lists itself ends", () => {
  const schemas = { N: obj({ kids: { type: "array", items: ref("N") } }) };
  const under = () => contract({ methods: [method({ answer: ref("N") })], schemas });
  assert.deepEqual(compared(under(), under()).breaks, []);
});

test("a schema that may hold itself or nothing ends", () => {
  const under = () => contract({ methods: [method({ answer: ref("N") })], schemas: { N: obj({ next: { anyOf: [ref("N"), NIL] } }) } });
  assert.deepEqual(compared(under(), under()).breaks, []);
});

test("a break needs a new major version", () => {
  const [was, now] = [[takes(TEXT)], [args({})]];
  assert.notDeepEqual(released("1.1.0", was, now), []);
  assert.notDeepEqual(released("1.0.1", was, now), []);
});

test("an addition needs a new minor version", () => {
  const now = [{}, { name: "a.more", "x-tisty-since": "1.1" }];
  assert.notDeepEqual(released("1.0.1", [{}], now), []);
  assert.deepEqual(released("1.1.0", [{}], now), []);
});

test("a new major lets go of what was deprecated in the version before and nothing else", () => {
  const old = { ...TEXT, deprecated: true };
  assert.deepEqual(released("2.0.0", [{ deprecated: true }], []), []);
  assert.notDeepEqual(released("2.0.0", [{}], []), []);
  for (const side of [takes, gives]) {
    assert.deepEqual(released("2.0.0", [side(old)], [side === takes ? args({}) : answer({})]), []);
    assert.notDeepEqual(released("2.0.0", [side(TEXT)], [side === takes ? args({}) : answer({})]), []);
  }
});

test("a version that goes backwards is wrong", () => {
  assert.notDeepEqual(judged(contract({ version: "1.2.0" }), contract({ version: "1.1.9" })), []);
});

test("something new says it came after the last published version and no later than today", () => {
  const field = (since) => ({ v: { ...TEXT, "x-tisty-since": since } });
  const came = (since) => [
    [answer({}), { name: "a.more", "x-tisty-since": since }],
    [{ ...answer({}), ...args(field(since)) }],
    [answer(field(since))],
  ];
  for (const [index, since] of ["1.0", "1.2", undefined, "1.1"].entries()) {
    for (const now of came(since)) assert.equal(released("1.1.0", [answer({})], now).length === 0, index === 3, `${since}`);
  }
});

test("the newest tag is picked by number among the tags of the plugin API", () => {
  const line = (tag) => `0123abc\trefs/tags/${tag}`;
  const tags = ["plugin-api-v1.10.0", "plugin-api-v1.9.0", "v9.0.0", "contracts-v8.0.0", "plugin-api-v7.0.0^{}"];
  assert.equal(newestTag(tags.map(line)), "plugin-api-v1.10.0");
  assert.equal(newestTag([line("v1.0.0"), ""]), undefined);
  assert.equal(newestTag([]), undefined);
});

const real = JSON.parse(readFileSync(new URL("../packages/tisty-api/contract/openrpc.json", import.meta.url), "utf8"));
const resolved = (schema) => (schema?.$ref ? real.components.schemas[schema.$ref.split("/").at(-1)] : schema);

const missedWithout = (read, write) => {
  const missed = [];
  let tried = 0;
  for (const [index, one] of real.methods.entries()) {
    const whole = resolved(read(one));
    for (const [at, shape] of (whole.anyOf ?? [whole]).entries()) {
      for (const name of Object.keys(resolved(shape).properties ?? {})) {
        const now = structuredClone(real);
        const copy = structuredClone(whole);
        const cut = structuredClone(resolved(shape));
        delete cut.properties[name];
        if (cut.required) cut.required = cut.required.filter((other) => other !== name);
        if (copy.anyOf) copy.anyOf[at] = cut;
        write(now.methods[index], copy.anyOf ? copy : cut);
        const found = compared(real, now).breaks;
        if (!found.length || found.some((said) => !said.startsWith(`${one.name}: `))) missed.push(`${one.name}.${name}`);
        tried += 1;
      }
    }
  }
  assert.ok(tried > 0);
  return missed;
};

test("the real contract compared with itself gives nothing", () => {
  assert.deepEqual(compared(real, structuredClone(real)), { breaks: [], adds: [], fresh: [], unannounced: [] });
});

test("removing any method of the real contract breaks", () => {
  const missed = real.methods.filter(({ name }) => {
    const now = { ...real, methods: real.methods.filter((one) => one.name !== name) };
    return !compared(real, now).breaks.includes(`${name}: it is gone`);
  });
  assert.deepEqual(missed, []);
});

test("removing any argument of the real contract breaks", () => {
  const write = (one, copy) => (one["x-tisty-args"] = copy);
  assert.deepEqual(missedWithout((one) => one["x-tisty-args"], write), []);
});

test("removing any answer field of the real contract breaks", () => {
  const write = (one, copy) => (one.result.schema = copy);
  assert.deepEqual(missedWithout((one) => one.result.schema, write), []);
});

test("who implements a method, listed in another order, is free", () => {
  free({ by: ["tisty", "window"] }, { by: ["window", "tisty"] });
});

const LIMITS = { messageCharacters: 1_000_000, messagesASecond: 200, callsAtOnce: 32 };
const HELLO = { $ref: "#/components/schemas/Hello" };
const greeting = (properties, required = Object.keys(properties), { limits = LIMITS, hello = HELLO } = {}) => ({
  ...contract({ schemas: { Hello: obj(properties, required) } }),
  "x-tisty-hello": hello,
  "x-tisty-limits": limits,
});

test("a shorter longest message breaks and a longer one is an addition", () => {
  const at = (messageCharacters) => greeting({ api: TEXT }, ["api"], { limits: { ...LIMITS, messageCharacters } });
  assert.notDeepEqual(compared(at(1_000_000), at(999_999)).breaks, []);
  const longer = compared(at(1_000_000), at(1_000_001));
  assert.deepEqual(longer.breaks, []);
  assert.notDeepEqual(longer.adds, []);
});

test("a field the greeting loses breaks and a new one is an addition", () => {
  const was = greeting({ api: TEXT, page: TEXT });
  assert.notDeepEqual(compared(was, greeting({ api: TEXT })).breaks, []);
  const more = compared(was, greeting({ api: TEXT, page: TEXT, near: TEXT }, ["api", "page"]));
  assert.deepEqual(more.breaks, []);
  assert.notDeepEqual(more.adds, []);
});

test("a published contract without a greeting does not fail, and one that loses it does", () => {
  const without = { ...contract(), "x-tisty-limits": LIMITS };
  const greeted = greeting({ api: TEXT });
  assert.deepEqual(compared(without, greeted).breaks, []);
  assert.notDeepEqual(compared(greeted, without).breaks, []);
});

test("what a plugin carries of Tisty changes only with a new version, whatever its number", () => {
  const was = { api: "1.2.9", files: { "bridge.ts": "a" } };
  assert.deepEqual(kitJudged(was, was), []);
  assert.equal(kitJudged(was, { api: "1.2.9", files: { "bridge.ts": "b" } }).length, 1);
  assert.deepEqual(kitJudged(was, { api: "1.2.10", files: { "bridge.ts": "b" } }), []);
});

const manifest = (change = () => {}) => {
  const said = structuredClone(real["x-tisty-manifest"]);
  change(said);
  return { ...real, "x-tisty-manifest": said };
};
const bars = (said) => said.fields.properties.contributes.properties.bars.items;
const found = (was, now) => compared(manifest(was), manifest(now));
const same = () => {};

test("the real manifest compared with itself gives nothing", () => {
  assert.deepEqual(found(same, same), { breaks: [], adds: [], fresh: [], unannounced: [] });
});

test("the manifest takes no less than it did: each field, word, limit and permission", () => {
  for (const [name, now] of [
    ["a field is gone", (it) => delete it.fields.properties.awake],
    ["a field deep inside is gone", (it) => delete bars(it).properties.reason],
    ["a field is now needed", (it) => it.fields.required.push("uses")],
    ["a place of an option is gone", (it) => bars(it).properties.where.enum.pop()],
    ["an icon is gone", (it) => it.words.icons.pop()],
    ["a licence is gone", (it) => it.words.licenses.shift()],
    ["a library Tisty lends is gone", (it) => (it.words.libraries = ["mermaid@14"])],
    ["a list of words is gone", (it) => delete it.words.theme],
    ["fewer views", (it) => (it.limits.viewsMost -= 1)],
    ["a shorter why", (it) => (it.limits.whyCharacters -= 1)],
    ["a permission is gone", (it) => delete it.permissions["tasks.read"]],
    ["a permission is riskier", (it) => (it.permissions["tasks.read"].risk = "medium")],
    ["a permission now has to be narrowed", (it) => (it.permissions["tasks.read"].reach.needed = true)],
    ["a permission is no longer narrowed", (it) => delete it.permissions["tasks.read"].reach],
    ["a permission is only optional", (it) => (it.permissions["tasks.read"].optionalOnly = true)],
    ["a permission is Tisty's alone", (it) => (it.permissions["tasks.read"].changesTisty = true)],
    ["one more id is refused", (it) => it.refuses.ids.push("notes")],
    ["one more ending is refused", (it) => it.refuses.linkedEndings.push("zzz")],
    ["the manifest is not told", null],
  ]) {
    const { breaks } = now ? found(same, now) : compared(real, { ...real, "x-tisty-manifest": undefined });
    assert.ok(breaks.length > 0, name);
    for (const one of breaks) assert.match(one, /^the manifest: /, name);
  }
});

test("a licence Tisty comes to take is no addition, so it asks for no new version", () => {
  const { breaks, adds } = found(same, (it) => it.words.licenses.push("0BSD"));
  assert.deepEqual([breaks, adds], [[], []]);
});

test("what a manifest may say besides is an addition, and says since when", () => {
  const more = (since) => (it) => {
    it.fields.properties.brandNew = { type: "boolean", "x-tisty-since": since };
    it.words.icons.push("rocket");
    it.words.libraries.push("mermaid@14");
    it.permissions["brand.new"] = { risk: "minimal" };
    it.limits.brandNewMost = 5;
  };
  const { breaks, adds } = found(same, more("1.1"));
  assert.deepEqual(breaks, []);
  assert.equal(adds.length, 5, `${adds}`);
  const next = (change) => {
    const now = manifest(change);
    return { ...now, info: { ...now.info, version: "1.1.0" } };
  };
  assert.deepEqual(judged(real, next(more("1.1"))), []);
  assert.equal(judged(real, next(more(undefined))).length, 1);
  assert.equal(judged(real, manifest(more("1.1"))).length, 5);
});

test("a permission that asks less of whoever gives it is an addition", () => {
  const tight = (it) => Object.assign(it.permissions["tasks.read"], { risk: "risky", optionalOnly: true, reach: { by: "list", needed: true } });
  const { breaks, adds } = found(tight, same);
  assert.deepEqual(breaks, []);
  assert.equal(adds.length, 3, `${adds}`);
});

test("one thing less refused is an addition, in each list of what is not taken", () => {
  for (const kind of ["ids", "idPrefixes", "linkedEndings", "linkedFiles", "linkedFolders"]) {
    const { breaks, adds } = found(same, (it) => it.refuses[kind].pop());
    assert.deepEqual(breaks, [], kind);
    assert.equal(adds.length, 1, kind);
    assert.match(adds[0], new RegExp(`^the manifest: ${kind} no longer refuses `), kind);
  }
});

test("a new major lets go of a permission or a library only once it was said", () => {
  const next = (said) => ({ ...said, info: { ...said.info, version: "2.0.0" } });
  for (const [of, one, drop] of [
    ["permissions", "tasks.read", (it) => delete it.permissions["tasks.read"]],
    ["libraries", "mermaid@13", (it) => (it.words.libraries = ["mermaid@14"])],
  ]) {
    const announced = manifest((it) => (it.going = { [of]: { [one]: { since: "1.1", instead: "b" } } }));
    assert.equal(judged(real, next(manifest(drop))).length, 1, one);
    assert.deepEqual(judged(announced, next(manifest(drop))), [], one);
    assert.notDeepEqual(compared(announced, manifest(drop)).breaks, [], one);
    assert.deepEqual(compared(real, announced).breaks, []);
    assert.match(compared(real, announced).adds.join(), /announced as going away/);
  }
});

test("a first limit on something old breaks whatever words or permissions are new", () => {
  const { breaks } = found(same, (it) => {
    it.limits.platformsMost = 1;
    it.words.icons.push("rocket");
    it.permissions["brand.new"] = { risk: "minimal" };
  });
  assert.deepEqual(breaks, ["the manifest: its limit platformsMost goes from none to 1"]);
});

test("saying what goes away, and what to use instead, is an addition and never a break", () => {
  const going = { deprecated: true, "x-tisty-deprecated": { since: "1.1", instead: "a.more" } };
  adds({}, going);
  adds(takes(TEXT), takes({ ...TEXT, ...going }));
  adds(gives(TEXT), gives({ ...TEXT, ...going }));
});
