import assert from "node:assert/strict";
import { beforeEach, mock, test } from "node:test";
import { RULES } from "../../tisty/rules.mjs";

type Heard = (event: object) => void;
type Bridge = typeof import("../../src/bridge.ts");

const HELLO = {
  tisty: 1,
  kind: "hello",
  api: "1.0",
  page: "view",
  permissions: ["tasks.read"],
  look: { theme: {}, hues: {}, urgent: "", lift: "", dark: false, language: "en" },
};
const top = { name: "Tisty" };
const page = { name: "a document" };
let heard: Heard;
let opened = 0;

const bridgeIn = async (parent: object): Promise<Bridge> => {
  const window = {
    top,
    parent,
    addEventListener: (_: string, hear: Heard) => {
      heard = hear;
    },
  };
  const documentElement = { style: { setProperty: () => {} } };
  Object.assign(globalThis, { window, document: { documentElement } });
  opened += 1;
  return import(`../../src/bridge.ts?${opened}`);
};

const greets = async (bridge: Bridge, source: object) => {
  const { port1, port2 } = new MessageChannel();
  heard({ data: HELLO, source, ports: [port2] });
  const met = await Promise.race([
    bridge.ready.then(() => true),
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

const talking = async () => {
  const bridge = await bridgeIn(top);
  const { port1, port2 } = new MessageChannel();
  const said: Record<string, unknown>[] = [];
  port1.onmessage = ({ data }) => said.push(JSON.parse(data as string));
  heard({ data: HELLO, source: top, ports: [port2] });
  const say = (message: object) =>
    port1.postMessage(JSON.stringify({ jsonrpc: "2.0", ...message }));
  const next = async (count: number) => {
    for (let i = 0; i < 100 && said.length < count; i++)
      await new Promise((done) => setTimeout(done, 5));
    return said[count - 1];
  };
  const close = () => {
    port1.close();
    port2.close();
  };
  return { bridge, say, next, close };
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
  await assert.rejects(answered, (refused: InstanceType<Bridge["Refused"]>) => {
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
  bridge.onCommand((asked) => {
    if (asked.command === "break") throw new Error("a secret");
    return asked.command;
  });
  say({ id: 1, method: "command.run", params: { command: "run" } });
  assert.deepEqual(await next(1), { jsonrpc: "2.0", id: 1, result: "run" });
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
  bridge.onCommand((asked) => {
    if (asked.command === "full") bridge.refuse("unfit", { reason: "It is full" });
    throw new bridge.Refused("denied");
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
    { why: "too-big", say: () => bridge.refuse("too-big") },
    { why: "unfit", say: () => bridge.refuse("unfit") },
    { why: "busy", data: { untilAt }, say: () => bridge.refuse("busy", { untilAt }) },
    { why: "absent", data: {}, say: () => bridge.refuse("absent", {}) },
    {
      why: "full",
      data: { kind: "quota", untilAt },
      say: () => bridge.refuse("full", { kind: "quota", untilAt }),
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

test("a call that asks the person waits for them, and any other gives up", async () => {
  const { bridge, say, next, close } = await talking();
  const turn = () => new Promise((done) => setImmediate(done));
  const stateOf = (answered: Promise<unknown>) =>
    Promise.race([
      answered.then(
        () => "answered",
        (refused: InstanceType<Bridge["Refused"]>) => refused.why,
      ),
      turn().then(() => "waiting"),
    ]);
  mock.timers.enable({ apis: ["setTimeout"] });
  try {
    const asked = bridge.call("permissions.ask" as "tasks.list", {});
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
