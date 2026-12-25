import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { beforeEach, mock, test } from "node:test";
import { isInOrder, isRead, isReplaced, isWrite, openLine } from "../create-tisty-plugin/template/sdk/line.ts";
import { wear } from "../create-tisty-plugin/template/sdk/look.ts";
import { patienceFor } from "../create-tisty-plugin/template/sdk/patience.ts";
import { RULES } from "../create-tisty-plugin/template/sdk/rules.mjs";

const HELLO = {
  kind: "hello",
  api: "1.0",
  page: "view",
  permissions: ["tasks.read"],
  look: { theme: {}, hues: {}, urgent: "", lift: "", dark: false, language: "en" },
};
const top = { name: "Tisty" };
const page = { name: "a document" };
let heard;
let worn;
let opened = 0;

const bridgeIn = async (parent) => {
  const window = {
    top,
    parent,
    addEventListener: (_, hear) => {
      heard = hear;
    },
  };
  worn = {};
  const documentElement = { dataset: {}, style: { setProperty: (name, value) => (worn[name] = value) } };
  Object.assign(globalThis, { window, document: { documentElement } });
  opened += 1;
  return import(`../create-tisty-plugin/template/sdk/bridge.ts?${opened}`);
};

const greets = async (bridge, source) => {
  const { port1, port2 } = new MessageChannel();
  heard({ data: HELLO, source, ports: [port2] });
  const met = await Promise.race([
    bridge.hello.then(() => true),
    new Promise((done) => setTimeout(done, 20, false)),
  ]);
  port1.close();
  return met;
};

beforeEach(() => {
  heard = () => {};
});

test("a view that hangs from Tisty's window hears its hello", async () => {
  assert.equal(await greets(await bridgeIn(top), top), true);
});

test("a block in a document hears the hello of Tisty's window, which is not its parent", async () => {
  assert.equal(await greets(await bridgeIn(page), top), true);
});

test("the page of a document cannot say hello in Tisty's place", async () => {
  const bridge = await bridgeIn(page);
  assert.equal(await greets(bridge, page), false);
  assert.equal(await greets(bridge, top), true);
});

test("a message of another kind, with no look or with no port is no hello", async () => {
  const bridge = await bridgeIn(top);
  const { port1, port2 } = new MessageChannel();
  heard({ data: { ...HELLO, kind: "bye" }, source: top, ports: [port2] });
  heard({ data: { ...HELLO, look: undefined }, source: top, ports: [port2] });
  heard({ data: HELLO, source: top, ports: [] });
  port1.close();
  assert.equal(await greets(bridge, page), false);
  assert.equal(await greets(bridge, top), true);
});

const talking = async () => {
  const bridge = await bridgeIn(top);
  const { port1, port2 } = new MessageChannel();
  const said = [];
  port1.onmessage = ({ data }) => said.push(JSON.parse(data));
  heard({ data: HELLO, source: top, ports: [port2] });
  const say = (message) =>
    port1.postMessage(JSON.stringify({ jsonrpc: "2.0", ...message }));
  const next = async (count) => {
    for (let i = 0; i < 100 && said.length < count; i++)
      await new Promise((done) => setTimeout(done, 5));
    return said[count - 1];
  };
  const close = () => {
    port1.close();
    port2.close();
  };
  return { bridge, say, raw: (text) => port1.postMessage(text), next, close };
};

test("a call goes out as JSON-RPC and takes the result that names it", async () => {
  const { bridge, say, next, close } = await talking();
  const answered = bridge.call("tasks.list", {});
  assert.deepEqual(await next(1), { jsonrpc: "2.0", id: 1, method: "tasks.list", params: {} });
  say({ id: 1, result: [] });
  assert.deepEqual(await answered, []);
  close();
});

test("a refusal keeps the word Tisty said and the data it sent", async () => {
  const { bridge, say, next, close } = await talking();
  const answered = bridge.call("tasks.list", {});
  await next(1);
  say({ id: 1, error: { code: -32602, message: "invalid", data: { field: "list" } } });
  await assert.rejects(answered, (refused) => {
    assert.ok(refused instanceof bridge.Refused);
    assert.equal(refused.why, "invalid");
    assert.deepEqual(refused.data, { field: "list" });
    return true;
  });
  close();
});

test("Tisty is answered when it asks whether the page lives, and told of a call it has not got", async () => {
  const { say, next, close } = await talking();
  say({ id: 4, method: "ping", params: {} });
  assert.deepEqual(await next(1), { jsonrpc: "2.0", id: 4, result: null });
  say({ id: 5, method: "other", params: {} });
  assert.deepEqual(await next(2), {
    jsonrpc: "2.0",
    id: 5,
    error: { code: -32601, message: "unknown" },
  });
  close();
});

test("a command hears its params, and one that throws says nothing of why", async () => {
  const { bridge, say, next, close } = await talking();
  bridge.onCommands({
    run: async () => {},
    break: async () => {
      throw new Error("a secret");
    },
  });
  say({ id: 1, method: "command.run", params: { command: "run" } });
  assert.deepEqual(await next(1), { jsonrpc: "2.0", id: 1, result: null });
  say({ id: 2, method: "command.run", params: { command: "break" } });
  assert.deepEqual(await next(2), {
    jsonrpc: "2.0",
    id: 2,
    error: { code: -32603, message: "failed" },
  });
  close();
});

test("what is not kept is told with its reason, and no other refusal goes back", async () => {
  const { bridge, say, next, close } = await talking();
  bridge.onCommands({
    full: async () => bridge.decline("unfit", { reason: "It is full" }),
    other: async () => {
      throw new bridge.Refused("denied");
    },
  });
  say({ id: 1, method: "command.run", params: { command: "full" } });
  assert.deepEqual(await next(1), {
    jsonrpc: "2.0",
    id: 1,
    error: { code: 10, message: "unfit", data: { reason: "It is full" } },
  });
  say({ id: 2, method: "command.run", params: { command: "other" } });
  assert.deepEqual(await next(2), {
    jsonrpc: "2.0",
    id: 2,
    error: { code: -32603, message: "failed" },
  });
  close();
});

test("a page knows which one it is and what the person gave it", async () => {
  const { bridge, close } = await talking();
  const { page, permissions } = await bridge.hello;
  assert.deepEqual([page, permissions], ["view", ["tasks.read"]]);
  close();
});

test("what Tisty asks can be refused with a word of its table, its number and its data", async () => {
  const { bridge, say, next, close } = await talking();
  const untilAt = "2026-12-21T18:08:00Z";
  const noes = [
    { why: "too-big", say: () => bridge.decline("too-big") },
    { why: "unfit", say: () => bridge.decline("unfit") },
    { why: "busy", data: { untilAt }, say: () => bridge.decline("busy", { untilAt }) },
    { why: "absent", data: {}, say: () => bridge.decline("absent", {}) },
    {
      why: "full",
      data: { kind: "quota", untilAt },
      say: () => bridge.decline("full", { kind: "quota", untilAt }),
    },
  ];
  for (const [at, { why, data, say: no }] of noes.entries()) {
    bridge.onAsked("share.create", no);
    say({ id: at + 1, method: "share.create", params: {} });
    assert.deepEqual(await next(at + 1), {
      jsonrpc: "2.0",
      id: at + 1,
      error: { code: RULES.refusals[why], message: why, ...(data ? { data } : {}) },
    });
  }
  close();
});

test("what Tisty refused the plugin is not told back as the plugin's own no", async () => {
  const { bridge, say, next, close } = await talking();
  bridge.onAsked("share.delete", async () => {
    await bridge.call("tasks.list", {});
    return null;
  });
  say({ id: 7, method: "share.delete", params: { share: "s1" } });
  assert.equal((await next(1)).method, "tasks.list");
  say({ id: 1, error: { code: 9, message: "too-big" } });
  assert.deepEqual(await next(2), {
    jsonrpc: "2.0",
    id: 7,
    error: { code: -32603, message: "failed" },
  });
  close();
});

test("a command that lets out what Tisty refused it says which, with none of its words", async () => {
  const { bridge, say, next, close } = await talking();
  bridge.onCommands({ new: async () => void (await bridge.call("agents.createRule", {})) });
  say({ id: 7, method: "command.run", params: { command: "new" } });
  assert.equal((await next(1)).method, "agents.createRule");
  say({ id: 1, error: { code: 5, message: "agents-off", data: { said: "They are off." } } });
  assert.deepEqual(await next(2), { jsonrpc: "2.0", id: 7, error: { code: 5, message: "agents-off" } });
  close();
});

test("a call that asks the person waits for them, and any other gives up", async () => {
  const { bridge, say, next, close } = await talking();
  const turn = () => new Promise((done) => setImmediate(done));
  const stateOf = (answered) =>
    Promise.race([
      answered.then(
        () => "answered",
        (refused) => refused.why,
      ),
      turn().then(() => "waiting"),
    ]);
  mock.timers.enable({ apis: ["setTimeout"] });
  try {
    const asked = bridge.call("permissions.ask", {});
    const listed = bridge.call("tasks.list", {});
    await turn();
    mock.timers.tick(34_999);
    assert.equal(await stateOf(listed), "waiting");
    mock.timers.tick(1);
    assert.equal(await stateOf(listed), "timeout");
    mock.timers.tick(3_600_000);
    assert.equal(await stateOf(asked), "waiting");
    mock.timers.reset();
    assert.equal((await next(2)).method, "tasks.list");
    say({ id: 1, result: { lacks: null } });
    assert.deepEqual(await asked, { lacks: null });
  } finally {
    mock.timers.reset();
    close();
  }
});

const turn = () => new Promise((done) => setImmediate(done));
const COLOURS = { theme: { ink: "#111111", "accent-soft": "#222222" }, hues: { teal: "#333333" } };

test("the page wears what Tisty wears, and again when it changes, whoever else hears of it", async () => {
  const { bridge, say, next, close } = await talking();
  const seen = [];
  bridge.onAsked("look.changed", (look) => void seen.push(look.language));
  const look = { ...HELLO.look, ...COLOURS, urgent: "#444444", onAccent: "#555555", shade: "0 1px 2px #0003", block: "#66666680", dark: true, language: "fr", size: 18 };
  say({ id: 1, method: "look.changed", params: look });
  assert.deepEqual(await next(1), { jsonrpc: "2.0", id: 1, result: null });
  assert.deepEqual(worn, {
    "--tisty-ink": "#111111",
    "--tisty-accent-soft": "#222222",
    "--tisty-hue-teal": "#333333",
    "--tisty-urgent": "#444444",
    "--tisty-on-accent": "#555555",
    "--tisty-shade": "0 1px 2px #0003",
    "--tisty-block": "#66666680",
    "--tisty-size": "18px",
  });
  assert.deepEqual([document.documentElement.lang, document.documentElement.dataset.theme, document.documentElement.style.colorScheme, seen], ["fr", "dark", "dark", ["fr"]]);
  close();
});

test("a look that comes with no size or with an empty colour leaves the ones the page wore", async () => {
  const { say, next, close } = await talking();
  say({ id: 1, method: "look.changed", params: { ...HELLO.look, ...COLOURS, urgent: "#444444", size: 18 } });
  await next(1);
  say({ id: 2, method: "look.changed", params: { ...HELLO.look, theme: { ink: "#666666" }, urgent: "" } });
  await next(2);
  assert.deepEqual(worn, { "--tisty-ink": "#666666", "--tisty-accent-soft": "#222222", "--tisty-hue-teal": "#333333", "--tisty-urgent": "#444444", "--tisty-size": "18px" });
  close();
});

test("an answer with neither a result nor a reason is told as failed", async () => {
  const { bridge, say, next, close } = await talking();
  const calls = [bridge.call("tasks.list", {}), bridge.call("tasks.list", {})];
  await next(2);
  say({ id: 1 });
  say({ id: 2, error: "no" });
  for (const one of calls) await assert.rejects(one, (refused) => refused instanceof bridge.Refused && refused.why === "failed");
  close();
});

test("an answer that comes after the page gave up changes nothing, and the next call has its own", async () => {
  const { bridge, say, next, close } = await talking();
  mock.timers.enable({ apis: ["setTimeout"] });
  try {
    const late = assert.rejects(bridge.call("tasks.list", {}), { why: "timeout" });
    await turn();
    mock.timers.tick(35_000);
    await late;
  } finally {
    mock.timers.reset();
  }
  await next(1);
  say({ id: 1, result: "late" });
  const listed = bridge.call("tasks.list", {});
  await next(2);
  say({ id: 2, result: { items: [], next: null } });
  assert.deepEqual(await listed, { items: [], next: null });
  close();
});

test("a message that is no JSON, or no message, is left alone", async () => {
  const { bridge, say, raw, next, close } = await talking();
  const listed = bridge.call("tasks.list", {});
  await next(1);
  for (const one of ["{", "null", "[]", '"1"']) raw(one);
  say({ id: 99, result: "nobody waits for it" });
  say({ id: 1, result: { items: [], next: null } });
  assert.deepEqual(await listed, { items: [], next: null });
  close();
});

test("what is too long for Tisty is refused here, and never sent", async () => {
  const { bridge, say, next, close } = await talking();
  await assert.rejects(bridge.call("tasks.create", { title: "a".repeat(1_000_000) }), { why: "too-big" });
  bridge.onAsked("block.draw", () => ({ svg: "a".repeat(1_000_000) }));
  say({ id: 1, method: "block.draw", params: {} });
  assert.equal((await next(1)).error.message, "failed");
  close();
});

test("a message as long as Tisty takes goes out, and one letter more does not", async () => {
  const { bridge, say, next, close } = await talking();
  const args = (letters) => ({ title: "a".repeat(letters) });
  const room = 1_000_000 - JSON.stringify({ jsonrpc: "2.0", id: 1, method: "tasks.create", params: args(0) }).length;
  const kept = bridge.call("tasks.create", args(room));
  assert.equal(JSON.stringify(await next(1)).length, 1_000_000);
  await assert.rejects(bridge.call("tasks.create", args(room + 1)), { why: "too-big" });
  say({ id: 1, result: null });
  assert.equal(await kept, null);
  const listed = bridge.call("tasks.list", {});
  assert.equal((await next(2)).method, "tasks.list");
  say({ id: (await next(2)).id, result: [] });
  await listed;
  close();
});

test("a command the page has no handler for is told as not done, as one of every object would be", async () => {
  const { bridge, say, next, close } = await talking();
  bridge.onCommands({ run: async () => {} });
  for (const [at, command] of ["other", "toString"].entries()) {
    say({ id: at + 1, method: "command.run", params: { command } });
    assert.equal((await next(at + 1)).error.message, "failed");
  }
  close();
});

test("reads take turns of two, and what asks the person and what writes go past them", async () => {
  const { bridge, say, next, close } = await talking();
  const all = ["tasks.list", "tasks.list", "tasks.list", "tasks.list", "linked.ask", "tasks.create"].map((one) => bridge.call(one, {}));
  await next(4);
  await new Promise((done) => setTimeout(done, 20));
  const sent = [];
  for (let at = 1; at <= 4; at += 1) sent.push((await next(at)).method);
  assert.deepEqual(sent.sort(), ["linked.ask", "tasks.create", "tasks.list", "tasks.list"]);
  for (let id = 1; id <= 6; id += 1) {
    await next(id);
    say({ id, result: null });
  }
  await Promise.all(all);
  close();
});

test("a page writes more than Tisty keeps waiting, and each one is sent in its turn", async () => {
  const { bridge, say, next, close } = await talking();
  const all = Array.from({ length: 40 }, (_, title) => bridge.call("tasks.create", { title: String(title) }));
  await next(16);
  await new Promise((done) => setTimeout(done, 20));
  let past = false;
  void next(17).then(() => (past = true));
  await new Promise((done) => setTimeout(done, 20));
  assert.equal(past, false);
  for (let id = 1; id <= 40; id += 1) {
    assert.equal((await next(id)).params.title, String(id - 1));
    say({ id, result: { id: String(id) } });
  }
  assert.equal((await Promise.all(all)).length, 40);
  close();
});

test("a read that finds Tisty busy is made again, and a write is left to Tisty, which holds it", async () => {
  const { bridge, say, next, close } = await talking();
  const listed = bridge.call("tasks.list", {});
  assert.equal((await next(1)).id, 1);
  say({ id: 1, error: { code: 2, message: "busy" } });
  assert.deepEqual([(await next(2)).method, (await next(2)).id], ["tasks.list", 2]);
  say({ id: 2, result: { items: [], next: null } });
  assert.deepEqual(await listed, { items: [], next: null });

  const made = bridge.call("tasks.create", { title: "one" });
  assert.equal((await next(3)).id, 3);
  say({ id: 3, error: { code: 2, message: "busy" } });
  await assert.rejects(made, { why: "busy" });
  close();
});

test("a write waits for its answer, however long Tisty takes", async () => {
  const { bridge, say, close } = await talking();
  mock.timers.enable({ apis: ["setTimeout"] });
  let ended = false;
  const made = bridge.call("docs.append", {}).finally(() => (ended = true));
  await turn();
  mock.timers.tick(600_000);
  await turn();
  assert.equal(ended, false);
  mock.timers.reset();
  say({ id: 1, result: { id: "one" } });
  assert.deepEqual(await made, { id: "one" });
  close();
});

const CONTRACT = JSON.parse(readFileSync(new URL("../packages/tisty-api/contract/openrpc.json", import.meta.url), "utf8"));
const OF_TISTY = CONTRACT.methods.filter((one) => Object.hasOwn(RULES.methods, one.name));

test("the line knows by its name what the contract says of each call", () => {
  assert.ok(OF_TISTY.length > 80);
  for (const { name, "x-tisty-asks-the-person": asks = false } of OF_TISTY) {
    const lasts = patienceFor(name) === null;
    assert.equal(isWrite(name), lasts && !asks, name);
    assert.ok(!(isRead(name) && lasts), `${name} is read, and lasts as a write does`);
  }
});

test("asked while it runs, however many times, it runs once more", async () => {
  const { oneAtATime } = await import("../create-tisty-plugin/template/sdk/line.ts");
  let runs = 0;
  const ends = [];
  const start = oneAtATime(() => new Promise((done) => {
    runs += 1;
    ends.push(done);
  }));
  for (let at = 0; at < 5; at += 1) start();
  assert.equal(runs, 1);
  ends[0]();
  await turn();
  assert.equal(runs, 2);
  ends[1]();
  await turn();
  assert.equal(runs, 2);
  start();
  assert.equal(runs, 3);
});

const lineBusyOnce = () => {
  const [asked, reached] = [[], []];
  let busy = true;
  const line = openLine((why) => why === "busy");
  const tell = (method, on) =>
    line(method, async () => {
      asked.push(`${method} ${on}`);
      if (busy) {
        busy = false;
        throw "busy";
      }
      reached.push(`${method} ${on}`);
    });
  return { asked, reached, tell };
};

test("what a page shows reaches Tisty whole and in order, though the first finds it busy", async () => {
  const { reached, tell } = lineBusyOnce();
  await Promise.all([tell("ui.setItems", false), tell("ui.setItems", true)]);
  assert.deepEqual(reached, ["ui.setItems false", "ui.setItems true"]);
});

test("what a page holds goes at once, since the page may go too, and an earlier one is never asked again over it", async () => {
  const { asked, reached, tell } = lineBusyOnce();
  const said = [tell("sheet.hold", "a"), tell("sheet.hold", "ab")];
  assert.deepEqual(asked, ["sheet.hold a", "sheet.hold ab"]);
  assert.deepEqual((await Promise.allSettled(said)).map(({ reason }) => reason), ["busy", undefined]);
  assert.deepEqual(reached, ["sheet.hold ab"]);
});

test("the last one a page holds is asked again when Tisty was busy for it", async () => {
  const { reached, tell } = lineBusyOnce();
  await tell("block.hold", "a");
  assert.deepEqual(reached, ["block.hold a"]);
});

test("each call is read, written, shown in order, replaced by the next, or one that may be asked again", () => {
  const asks = (name) => !isRead(name) && !isWrite(name) && !isInOrder(name) && !isReplaced(name) && patienceFor(name) !== null;
  assert.deepEqual(Object.keys(RULES.methods).filter(asks).sort(), ["block.open", "card.copyPath", "card.openMenu", "notices.show", "sync.run", "ui.copy", "ui.leave", "ui.open"]);
  assert.deepEqual(Object.keys(RULES.methods).filter(isReplaced).sort(), [
    "block.hold",
    "block.propose",
    "block.resize",
    "block.setDrawing",
    "block.update",
    "card.resize",
    "sheet.hold",
    "sheet.resize",
  ]);
  assert.deepEqual(Object.keys(RULES.methods).filter(isInOrder).sort(), ["tree.show", "ui.setItems"]);
});

test("one that fails is run again when asked again", async () => {
  const { oneAtATime } = await import("../create-tisty-plugin/template/sdk/line.ts");
  let runs = 0;
  const start = oneAtATime(async () => {
    runs += 1;
    if (runs === 1) throw new Error("no luck");
  });
  start();
  await turn();
  start();
  assert.equal(runs, 2);
});

test("a look that is none is told as not done, and the page stays as it was", async () => {
  const { say, next, close } = await talking();
  say({ id: 1, method: "look.changed", params: {} });
  assert.equal((await next(1)).error.message, "failed");
  assert.deepEqual(worn, {});
  close();
});

test("what a command answers goes back to Tisty", async () => {
  const { bridge, say, next, close } = await talking();
  bridge.onCommands({ export: async () => ({ back: true }) });
  say({ id: 1, method: "command.run", params: { command: "export", left: 12 } });
  assert.deepEqual((await next(1)).result, { back: true });
  close();
});

test("Tisty's words for a refusal are at hand, and none are made up when it sent none", async () => {
  const { bridge, say, next, close } = await talking();
  const listed = bridge.call("tasks.list", {}).catch((error) => error);
  await next(1);
  say({ id: 1, error: { code: 1, message: "denied", data: { said: "You did not allow it." } } });
  assert.equal(bridge.saidOf(await listed), "You did not allow it.");
  assert.equal(bridge.saidOf(new bridge.Refused("timeout")), undefined);
  assert.equal(bridge.saidOf(new Error("a secret")), undefined);
  close();
});

test("a refusal is told in the plugin's own words for its reason, and in Tisty's for any other", async () => {
  const { bridge, close } = await talking();
  const reasons = { full: "Take a note out first.", timeout: "It is late." };
  const refused = (why) => new bridge.Refused(why, { said: `Tisty's ${why}` });
  assert.equal(bridge.saidOf(refused("full"), reasons), "Take a note out first.");
  assert.equal(bridge.saidOf(refused("denied"), reasons), "Tisty's denied");
  assert.equal(bridge.saidOf(new bridge.Refused("timeout"), reasons), "It is late.");
  assert.equal(bridge.saidOf(new bridge.Refused("failed"), reasons), undefined);
  assert.equal(bridge.saidOf(new Error("full"), reasons), undefined);
  close();
});

test("a refusal the person need not be told of is left in the console, and breaks nothing", async () => {
  const { bridge, say, next, close } = await talking();
  const warned = mock.method(console, "warn", () => {});
  try {
    bridge.unminded(bridge.call("ui.open", { kind: "task", id: "one" }));
    await next(1);
    say({ id: 1, error: { code: 1, message: "denied" } });
    for (let i = 0; i < 100 && warned.mock.callCount() === 0; i++) await turn();
    assert.equal(warned.mock.calls[0].arguments[1].why, "denied");
  } finally {
    warned.mock.restore();
    close();
  }
});

const LOOK = {
  theme: { bg: "#fff", "accent-soft": "#eef", hair: "" },
  hues: { red: "#f00", gray: "#888" },
  urgent: "#c00",
  lift: "none",
  shade: "0 0 0 1px #ddd",
  block: "#fafafa",
  onAccent: "#fff",
  dark: false,
  language: "es",
  size: 16,
};

const wornBy = (look) => {
  const put = [];
  const root = { dataset: {}, style: { setProperty: (name, value) => put.push([name, value]) } };
  wear(look, root);
  return { put, theme: root.dataset.theme, scheme: root.style.colorScheme, lang: root.lang };
};

test("a page wears each thing Tisty says of its look, in the same order, and nothing that comes empty", () => {
  assert.deepEqual(wornBy(LOOK), {
    put: [
      ["--tisty-bg", "#fff"],
      ["--tisty-accent-soft", "#eef"],
      ["--tisty-hue-red", "#f00"],
      ["--tisty-hue-gray", "#888"],
      ["--tisty-urgent", "#c00"],
      ["--tisty-lift", "none"],
      ["--tisty-shade", "0 0 0 1px #ddd"],
      ["--tisty-block", "#fafafa"],
      ["--tisty-on-accent", "#fff"],
      ["--tisty-size", "16px"],
    ],
    theme: "light",
    scheme: "light",
    lang: "es",
  });
  assert.deepEqual([wornBy({ ...LOOK, dark: true }).theme, wornBy({ ...LOOK, size: undefined }).put.length], ["dark", 9]);
});

test("a name that every object has is worn as any other, wherever it comes, and changes no object", () => {
  const names = ["__proto__", "constructor", "prototype", "toString"];
  const said = (value) => Object.fromEntries(names.map((name) => [name, value]));
  const kept = Object.getOwnPropertyDescriptors(Object.prototype);
  const worn = (look) => wornBy({ ...LOOK, ...look }).put.filter(([, value]) => value === "#123").map(([name]) => name);
  assert.deepEqual(worn({ theme: said("#123") }), ["--tisty-__proto__", "--tisty-constructor", "--tisty-prototype", "--tisty-to-string"]);
  assert.deepEqual(worn({ hues: said("#123") }), ["--tisty-hue-__proto__", "--tisty-hue-constructor", "--tisty-hue-prototype", "--tisty-hue-to-string"]);
  assert.deepEqual(worn(said("#123")), ["--tisty-__proto__", "--tisty-constructor", "--tisty-prototype", "--tisty-to-string"]);
  assert.deepEqual(Object.getOwnPropertyDescriptors(Object.prototype), kept);
});
