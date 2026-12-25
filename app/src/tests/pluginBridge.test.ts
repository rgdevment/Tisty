import type { Lacks, Refusal } from "tisty-api";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { t } from "../locales";
import {
  type Bridge,
  BridgeRefusal,
  type Grant,
  granted,
  type Methods,
  openBridge,
  type Wiring,
} from "../plugins/bridge";
import { wordsOf } from "../plugins/saying";

const nap = (ms: number) => new Promise((resolve) => setTimeout(resolve, ms));
const open: { close(): void }[] = [];

type Message = {
  jsonrpc?: string;
  id?: number | null;
  method?: string;
  params?: unknown;
  result?: unknown;
  error?: { code: number; message: string; data?: unknown };
};

const rpc = (message: object) => JSON.stringify({ jsonrpc: "2.0", ...message });
const result = (id: number, value: unknown) => ({ jsonrpc: "2.0", id, result: value });
const error = (id: number | null, code: number, message: Refusal, data?: { lacks?: Lacks }) => ({
  jsonrpc: "2.0",
  id,
  error: { code, message, data: { ...data, said: wordsOf(message, data?.lacks) } },
});
const notGiven = (permission: string): { lacks: Lacks } => ({
  lacks: { by: "person", permission, ask: "never" },
});
const textOfLength = (length: number) => {
  const empty = rpc({ id: 1, method: "m", params: { text: "" } });
  return rpc({ id: 1, method: "m", params: { text: "x".repeat(length - empty.length) } });
};

function connect(methods: Methods, extra: Partial<Wiring> = {}, grants?: Grant[]) {
  const channel = new MessageChannel();
  const seen: Message[] = [];
  channel.port2.onmessage = (event) => seen.push(JSON.parse(event.data));
  const approved =
    grants ??
    [...new Set(Object.values(methods).map((m) => m.permission))].map((permission) => ({
      permission,
    }));
  const onStopped = vi.fn();
  const bridge: Bridge = openBridge(channel.port1, {
    methods,
    grants: granted(approved, approved),
    onStopped,
    ...extra,
  });
  open.push(channel.port1, channel.port2);
  const settled = async (count = 1) => {
    for (let i = 0; i < 200 && seen.length < count; i++) await nap(5);
    return seen;
  };
  const stopped = async () => {
    for (let i = 0; i < 200 && !bridge.stopped; i++) await nap(5);
    return bridge.stopped;
  };
  const say = (message: object) => channel.port2.postMessage(rpc(message));
  const call = async (id: unknown, method: unknown, params?: unknown) => {
    const before = seen.length;
    say({ id, method, params });
    await settled(before + 1);
    return seen[before];
  };
  return { bridge, plugin: channel.port2, seen, settled, stopped, say, call, onStopped };
}

const echo: Methods = { echo: { permission: "read", run: async (args) => args } };

afterEach(() => {
  for (const one of open.splice(0)) one.close();
});

describe("the bridge answering the plugin", () => {
  it("answers a granted call with its value", async () => {
    const { call } = connect(echo);
    expect(await call(1, "echo", { a: [1, 2] })).toEqual(result(1, { a: [1, 2] }));
  });

  it("speaks to the plugin in JSON text", async () => {
    const { plugin, say } = connect(echo);
    const raw: unknown[] = [];
    plugin.onmessage = (event) => raw.push(event.data);
    say({ id: 1, method: "echo" });
    await vi.waitFor(() => expect(raw).toHaveLength(1));
    expect(raw[0]).toBe('{"jsonrpc":"2.0","id":1,"result":{}}');
  });

  it("takes params left out as none", async () => {
    const run = vi.fn(async (args: unknown) => args);
    const { call } = connect({ m: { permission: "read", run } });
    expect(await call(1, "m")).toEqual(result(1, {}));
    expect(run.mock.calls[0]?.[0]).toEqual({});
  });

  it("answers null when a method returns nothing", async () => {
    const { call } = connect({ m: { permission: "read", run: async () => undefined } });
    expect(await call(1, "m")).toEqual(result(1, null));
  });

  it.each([[[]], [null], [5], ["text"]])(
    "answers invalid to params %j and never runs the method",
    async (params) => {
      const run = vi.fn(async () => 1);
      const { call } = connect({ m: { permission: "read", run } });
      expect(await call(1, "m", params)).toEqual(error(1, -32602, "invalid"));
      expect(run).not.toHaveBeenCalled();
    },
  );

  it("refuses a method that is declared but not approved and never runs it", async () => {
    const run = vi.fn(async () => 1);
    const { call } = connect(
      { x: { permission: "write", run } },
      { grants: granted([{ permission: "write" }], []) },
    );
    expect(await call(1, "x")).toEqual(error(1, 1, "denied", notGiven("write")));
    expect(run).not.toHaveBeenCalled();
  });

  it("lets a call through by the other permission that opens it, and names the one that can still come", async () => {
    const methods = {
      "docs.read": { permission: "docs.read", beside: "docs.private", run: async () => 1 },
    };
    const given = granted([{ permission: "docs.private" }], [{ permission: "docs.private" }]);
    expect(await connect(methods, { grants: given }).call(1, "docs.read")).toEqual(result(1, 1));

    const none = granted([], []);
    const lacking = async (off: string[]) =>
      connect(methods, { grants: none, off }).call(1, "docs.read");
    expect(await lacking(["docs.private"])).toEqual(
      error(1, 1, "denied", {
        lacks: { by: "person", permission: "docs.private", ask: "settings" },
      }),
    );
    expect(await lacking([])).toEqual(error(1, 1, "denied", notGiven("docs.read")));
  });

  it("tells the window which permission a refused call lacks, and nothing of any other refusal", async () => {
    const lacks: Lacks = { by: "system", permission: "folders", ask: "now" };
    const onLacking = vi.fn();
    const refusing = (why: BridgeRefusal) => ({
      permission: "read",
      run: () => Promise.reject(why),
    });
    const { call } = connect(
      {
        shut: refusing(new BridgeRefusal("barred", { data: { lacks } })),
        bad: refusing(new BridgeRefusal("invalid", { data: { field: "id" } })),
        off: { permission: "write", run: async () => 1 },
      },
      { onLacking },
      [{ permission: "read" }],
    );
    await call(1, "shut", { path: "a" });
    await call(2, "bad");
    await call(3, "off", { id: "b" });
    expect(onLacking.mock.calls).toEqual([
      ["shut", { path: "a" }, lacks, false],
      ["off", { id: "b" }, notGiven("write").lacks, false],
    ]);
  });

  it("refuses a method that is approved but not declared and never runs it", async () => {
    const run = vi.fn(async () => 1);
    const { call } = connect(
      { x: { permission: "write", run } },
      { grants: granted([], [{ permission: "write" }]) },
    );
    expect(await call(1, "x")).toEqual(error(1, 1, "denied", notGiven("write")));
    expect(run).not.toHaveBeenCalled();
  });

  it("answers timeout to a hung call and never sends the late result as a second reply", async () => {
    let finish: (value: unknown) => void = () => {};
    const run = () => new Promise((resolve) => (finish = resolve));
    const { call, seen } = connect({ hang: { permission: "read", run } }, { timeoutMs: 30 });
    expect(await call(1, "hang")).toEqual(error(1, 3, "timeout"));
    finish("late");
    await nap(50);
    expect(seen).toHaveLength(1);
  });

  it("aborts the signal of a call that runs out of time, so the work behind it can stop", async () => {
    let given: AbortSignal | undefined;
    const run = (_: unknown, signal?: AbortSignal) => {
      given = signal;
      return new Promise(() => {});
    };
    const { call } = connect({ hang: { permission: "read", run } }, { timeoutMs: 30 });
    expect(given).toBeUndefined();
    expect(await call(1, "hang")).toMatchObject({ error: { message: "timeout" } });
    expect(given?.aborted).toBe(true);
  });

  it("leaves the signal of a call that answers in time alone", async () => {
    let given: AbortSignal | undefined;
    const run = async (args: unknown, signal?: AbortSignal) => {
      given = signal;
      return args;
    };
    const { call } = connect({ quick: { permission: "read", run } }, { timeoutMs: 1_000 });
    expect(await call(1, "quick", { a: "x" })).toEqual(result(1, { a: "x" }));
    expect(given?.aborted).toBe(false);
  });

  it("aborts every running call when the bridge stops", async () => {
    const signals: AbortSignal[] = [];
    const run = (_: unknown, signal?: AbortSignal) => {
      if (signal) signals.push(signal);
      return new Promise(() => {});
    };
    const { bridge, say } = connect({ hang: { permission: "read", run } }, { timeoutMs: 5_000 });
    say({ id: 1, method: "hang" });
    say({ id: 2, method: "hang" });
    for (let i = 0; i < 100 && signals.length < 2; i++) await nap(5);
    bridge.stop();
    expect(signals).toHaveLength(2);
    expect(signals.every((one) => one.aborted)).toBe(true);
  });

  it("answers unknown to a method nobody wired", async () => {
    const { call } = connect(echo);
    expect(await call(1, "nope")).toEqual(error(1, -32601, "unknown"));
  });

  it("answers unknown to a name inherited from Object.prototype", async () => {
    const { call } = connect(echo);
    let id = 0;
    for (const name of ["toString", "__proto__", "constructor", "hasOwnProperty", "valueOf"]) {
      id += 1;
      expect(await call(id, name)).toEqual(error(id, -32601, "unknown"));
    }
  });

  it("answers unknown to a method name that is too long, even a wired one", async () => {
    const name = "a".repeat(65);
    const run = vi.fn(async () => 1);
    const { call } = connect({ [name]: { permission: "read", run } });
    expect(await call(1, name)).toEqual(error(1, -32601, "unknown"));
    expect(run).not.toHaveBeenCalled();
  });

  it.each([
    ["a batch", "[]", null],
    ["a bare word", '"call"', null],
    ["a number", "7", null],
    ["null", "null", null],
    ["no version", '{"id":1,"method":"echo"}', null],
    ["another version", '{"jsonrpc":"1.0","id":1,"method":"echo"}', null],
    ["a negative id", '{"jsonrpc":"2.0","id":-1,"method":"echo"}', null],
    ["a fractional id", '{"jsonrpc":"2.0","id":1.5,"method":"echo"}', null],
    ["a written id", '{"jsonrpc":"2.0","id":"1","method":"echo"}', null],
    ["no id", '{"jsonrpc":"2.0","method":"echo"}', null],
    ["a method that is no word", '{"jsonrpc":"2.0","id":4,"method":5}', 4],
    ["neither method nor answer", '{"jsonrpc":"2.0","id":6}', 6],
  ])("answers malformed to %s and stays open", async (_, text, id) => {
    const { plugin, seen, settled, call, bridge, onStopped } = connect(echo);
    plugin.postMessage(text);
    await settled(1);
    expect(seen).toEqual([error(id, -32600, "malformed")]);
    expect(await call(9, "echo")).toEqual(result(9, {}));
    expect(bridge.stopped).toBe(false);
    expect(onStopped).not.toHaveBeenCalled();
  });

  it.each([
    ["something that is not text", { jsonrpc: "2.0", id: 1, method: "m" }],
    ["text that is not JSON", "{nope"],
    ["text over eight times the cap", textOfLength(8_000_001)],
  ])("answers unreadable to %s and lets the page go", async (_, sent) => {
    const run = vi.fn(async () => 1);
    const { plugin, seen, settled, stopped, say, onStopped } = connect({
      m: { permission: "read", run },
    });
    plugin.postMessage(sent);
    expect(await stopped()).toBe(true);
    await settled(1);
    say({ id: 2, method: "m" });
    await nap(40);
    expect(seen).toEqual([error(null, -32700, "unreadable")]);
    expect(onStopped).toHaveBeenCalledTimes(1);
    expect(onStopped).toHaveBeenCalledWith("unreadable");
    expect(run).not.toHaveBeenCalled();
  });

  it("accepts a message of exactly the cap", async () => {
    const { plugin, seen, settled, bridge } = connect({
      m: { permission: "read", run: async () => 1 },
    });
    const text = textOfLength(1_000_000);
    expect(text).toHaveLength(1_000_000);
    plugin.postMessage(text);
    await settled(1);
    expect(seen).toEqual([result(1, 1)]);
    expect(bridge.stopped).toBe(false);
  });

  it("rejects a host call whose args hold a BigInt or weigh too much", async () => {
    const { bridge } = connect(echo);
    await expect(bridge.call("echo", { n: 1n })).rejects.toThrow();
    await expect(bridge.call("echo", "x".repeat(1_000_001))).rejects.toMatchObject({
      code: "too-big",
    });
  });

  it("answers failed when the value a method returns cannot be serialised", async () => {
    const { call } = connect({ m: { permission: "read", run: async () => 1n } });
    expect(await call(1, "m")).toEqual(error(1, -32603, "failed"));
  });

  it("answers too-big when the value a method returns is over the cap", async () => {
    const { call, bridge } = connect({
      m: { permission: "read", run: async () => "x".repeat(1_000_001) },
    });
    expect(await call(1, "m")).toEqual(error(1, 9, "too-big"));
    expect(bridge.stopped).toBe(false);
  });

  it("lets a method whose size Tisty bounds answer past the cap, up to its own", async () => {
    const answers = (length: number) => ({
      permission: "read",
      longestAnswer: 2_000_000,
      run: async () => "x".repeat(length),
    });
    const { call } = connect({ large: answers(1_500_000), larger: answers(2_000_001) });
    expect((await call(1, "large")).result).toHaveLength(1_500_000);
    expect(await call(2, "larger")).toMatchObject({ error: { message: "too-big" } });
  });

  it("answers failed to a run that throws and leaks none of its text", async () => {
    const { call, seen } = connect({
      boom: {
        permission: "read",
        run: async () => {
          throw new Error("secret path C:\\users");
        },
      },
    });
    expect(await call(1, "boom")).toEqual(error(1, -32603, "failed"));
    expect(JSON.stringify(seen)).not.toContain("secret");
  });

  it("answers failed to a run that throws before returning a promise", async () => {
    const { call } = connect({
      boom: {
        permission: "read",
        run: () => {
          throw new Error("x");
        },
      },
    });
    expect(await call(1, "boom")).toEqual(error(1, -32603, "failed"));
  });

  it("answers full to a store call that Rust refused as full", async () => {
    const { call } = connect({
      "store.set": {
        permission: "store.own",
        run: async () => {
          throw new BridgeRefusal("full");
        },
      },
    });
    expect(await call(1, "store.set", { key: "k", value: 1 })).toEqual(error(1, 6, "full"));
  });

  it("tells the plugin the data a refusal carries", async () => {
    const { call } = connect({
      m: {
        permission: "read",
        run: async () => {
          throw new BridgeRefusal("invalid", { data: { field: "id" } });
        },
      },
    });
    expect(await call(1, "m")).toEqual({
      jsonrpc: "2.0",
      id: 1,
      error: {
        code: -32602,
        message: "invalid",
        data: { field: "id", said: t("pluginSaidInvalid") },
      },
    });
  });

  it("answers busy to calls beyond the most pending", async () => {
    const run = () => new Promise<never>(() => {});
    const { say, seen, settled } = connect(
      { hang: { permission: "read", run } },
      { mostPending: 2, timeoutMs: 5_000 },
    );
    for (const id of [1, 2, 3, 4]) say({ id, method: "hang" });
    await settled(2);
    expect(seen).toEqual([error(3, 2, "busy"), error(4, 2, "busy")]);
  });

  it("takes what the page writes though its readings fill the most pending", async () => {
    const run = () => new Promise<never>(() => {});
    const kept = { permission: "read", lasting: true as const, run: async () => "written" };
    const { say, seen, settled } = connect(
      { hang: { permission: "read", run }, keep: kept },
      { mostPending: 1, timeoutMs: 5_000, full: () => false },
    );
    say({ id: 1, method: "hang" });
    say({ id: 2, method: "keep" });
    await settled(1);
    expect(seen).toEqual([{ jsonrpc: "2.0", id: 2, result: "written" }]);
  });

  it("keeps a timed-out run's slot until the run itself ends", async () => {
    let finish: () => void = () => {};
    const run = () =>
      new Promise((resolve) => {
        finish = () => resolve("late");
      });
    const { say, seen, settled } = connect(
      { hang: { permission: "read", run } },
      { mostPending: 1, timeoutMs: 20 },
    );
    say({ id: 1, method: "hang" });
    await settled(1);
    expect(seen[0]).toEqual(error(1, 3, "timeout"));
    say({ id: 2, method: "hang" });
    await settled(2);
    expect(seen[1]).toEqual(error(2, 2, "busy"));
    finish();
    await nap(10);
    say({ id: 3, method: "hang" });
    await settled(3);
    expect(seen[2]).toEqual(error(3, 3, "timeout"));
    expect(seen).toHaveLength(3);
  });

  it("ignores a repeated call id while the first is unanswered", async () => {
    let finish: (value: unknown) => void = () => {};
    const run = vi.fn(() => new Promise((resolve) => (finish = resolve)));
    const { say, seen, settled } = connect({ w: { permission: "read", run } });
    say({ id: 7, method: "w" });
    say({ id: 7, method: "w" });
    await nap(30);
    finish(1);
    await settled(1);
    await nap(30);
    expect(seen).toEqual([result(7, 1)]);
    expect(run).toHaveBeenCalledTimes(1);
  });

  it("stays silent to an answer for a call it never made", async () => {
    const { say, seen, bridge } = connect(echo);
    say({ id: 999, result: 1 });
    say({ id: 999, error: { code: 1, message: "denied" } });
    await nap(40);
    expect(seen).toEqual([]);
    expect(bridge.stopped).toBe(false);
  });
});

describe("narrowing a grant to a few things", () => {
  const list = { permission: "tasks", within: ["inbox"] };
  const reaching = (reach?: (args: unknown) => string | undefined): Methods => ({
    reach: {
      permission: "tasks",
      run: async () => "ok",
      ...(reach ? { reach } : {}),
    },
  });

  it("allows what is reached inside the list and finds the rest missing", async () => {
    const { call } = connect(
      reaching((args) => (args as { list?: string }).list),
      {},
      [list],
    );
    expect(await call(1, "reach", { list: "inbox" })).toEqual(result(1, "ok"));
    expect(await call(2, "reach", { list: "work" })).toEqual(error(2, 8, "missing"));
  });

  it("finds nothing when reach returns undefined", async () => {
    const { call } = connect(
      reaching(() => undefined),
      {},
      [list],
    );
    expect(await call(1, "reach", {})).toEqual(error(1, 8, "missing"));
  });

  it("finds nothing when the method has no reach", async () => {
    const { call } = connect(reaching(), {}, [list]);
    expect(await call(1, "reach", { list: "inbox" })).toEqual(error(1, 8, "missing"));
  });
});

describe("granted", () => {
  it("keeps only what is both declared and approved", () => {
    const kept = granted(
      [{ permission: "a" }, { permission: "b" }],
      [{ permission: "b" }, { permission: "c" }],
    );
    expect([...kept.keys()]).toEqual(["b"]);
    expect(kept.get("b")).toEqual({ permission: "b" });
  });

  it("intersects the within lists", () => {
    const kept = granted(
      [{ permission: "a", within: ["x", "y"] }],
      [{ permission: "a", within: ["y", "z"] }],
    );
    expect(kept.get("a")).toEqual({ permission: "a", within: ["y"] });
  });

  it("keeps the one side that narrows when the other does not", () => {
    expect(granted([{ permission: "a" }], [{ permission: "a", within: ["z"] }]).get("a")).toEqual({
      permission: "a",
      within: ["z"],
    });
    expect(granted([{ permission: "a", within: ["x"] }], [{ permission: "a" }]).get("a")).toEqual({
      permission: "a",
      within: ["x"],
    });
  });

  it("keeps an empty within when the two lists share nothing", () => {
    expect(
      granted([{ permission: "a", within: ["x"] }], [{ permission: "a", within: ["y"] }]).get("a"),
    ).toEqual({ permission: "a", within: [] });
  });
});

describe("the bridge calling the plugin", () => {
  const answering = (plugin: MessagePort, answer: (asked: Message) => object) => {
    plugin.onmessage = (event) => {
      const asked: Message = JSON.parse(event.data);
      plugin.postMessage(rpc({ id: asked.id, ...answer(asked) }));
    };
  };

  it("resolves with the value the plugin answers", async () => {
    const { bridge, plugin } = connect(echo);
    answering(plugin, (asked) => ({ result: asked.params }));
    await expect(bridge.call("ping", { a: 1 })).resolves.toEqual({ a: 1 });
  });

  it("posts a JSON-RPC call as one text, with empty params when none are given", async () => {
    const { bridge, plugin } = connect(echo, { timeoutMs: 50 });
    const sent: unknown[] = [];
    plugin.onmessage = (event) => sent.push(event.data);
    await expect(bridge.call("ping", { a: [1] })).rejects.toMatchObject({ code: "timeout" });
    await expect(bridge.call("ping")).rejects.toMatchObject({ code: "timeout" });
    expect(sent).toEqual([
      '{"jsonrpc":"2.0","id":1,"method":"ping","params":{"a":[1]}}',
      '{"jsonrpc":"2.0","id":2,"method":"ping","params":{}}',
    ]);
  });

  it("rejects invalid when the plugin answers with neither a result nor an error", async () => {
    const { bridge, plugin, seen, onStopped } = connect(echo);
    answering(plugin, () => ({}));
    await expect(bridge.call("ping")).rejects.toMatchObject({ code: "invalid" });
    expect(bridge.stopped).toBe(false);
    expect(onStopped).not.toHaveBeenCalled();
    expect(seen).toEqual([]);
  });

  it.each([
    ["text that is not JSON", "{nope"],
    ["a text over eight times the cap", rpc({ id: 1, result: "x".repeat(8_000_001) })],
    ["something that is not text", { jsonrpc: "2.0", id: 1, result: 1 }],
  ])(
    "stops the bridge when the plugin answers with %s",
    async (_, answer) => {
      const { bridge, plugin, onStopped } = connect(echo, { timeoutMs: 5_000 });
      plugin.onmessage = () => plugin.postMessage(answer);
      await expect(bridge.call("ping")).rejects.toMatchObject({ code: "stopped" });
      expect(bridge.stopped).toBe(true);
      expect(onStopped).toHaveBeenCalledTimes(1);
      expect(onStopped).toHaveBeenCalledWith("unreadable");
    },
    2_000,
  );

  it("says flooded when the plugin sends past the messages it may in a second", async () => {
    const { say, stopped, onStopped } = connect(echo, { mostPerSecond: 3 });
    for (let i = 0; i < 6; i++) say({ id: 999, result: null });
    expect(await stopped()).toBe(true);
    expect(onStopped).toHaveBeenCalledWith("flooded");
  });

  it("names no fault when the window lets a bridge go", () => {
    const { bridge, onStopped } = connect(echo);
    bridge.stop();
    expect(onStopped).toHaveBeenCalledTimes(1);
    expect(onStopped).toHaveBeenCalledWith(undefined);
  });

  it("counts a plugin as heard once it sends anything at all", async () => {
    const { bridge, plugin } = connect(echo);
    expect(bridge.heard).toBe(false);
    plugin.postMessage("not a message of the bridge");
    for (let i = 0; i < 100 && !bridge.heard; i++) await nap(5);
    expect(bridge.heard).toBe(true);
  });

  it.each([
    [
      { code: 1, message: "own words", data: { a: 1 } },
      { message: "own words", data: { a: 1 } },
    ],
    [{ code: -32603, message: "denied" }, { message: "denied" }],
    [{ code: 1 }, undefined],
    ["whatever", undefined],
    [null, undefined],
  ])("rejects with failed and keeps what the plugin said of %j", async (said, theirs) => {
    const { bridge, plugin } = connect(echo);
    answering(plugin, () => ({ error: said }));
    const refusal = await bridge.call("ping").catch((thrown: BridgeRefusal) => thrown);
    expect(refusal).toMatchObject({ code: "failed" });
    expect((refusal as BridgeRefusal).theirs).toEqual(theirs);
    expect((refusal as BridgeRefusal).data).toBeUndefined();
  });

  describe("a call the plugin fails for what Tisty refused it", () => {
    const off: Methods = {
      make: {
        permission: "read",
        run: async () => {
          throw new BridgeRefusal("agents-off", { data: {} });
        },
      },
    };
    const theirs = { code: 5, message: "agents-off", data: { said: "Words of the plugin" } };
    const failed = (bridge: Bridge) =>
      bridge.call("command.run").catch((thrown: BridgeRefusal) => thrown.said);

    it("says it in the words of Tisty, whatever the plugin sends with it", async () => {
      const { bridge, plugin, say, seen } = connect(off);
      const said = failed(bridge);
      await vi.waitFor(() => expect(seen).toHaveLength(1));
      say({ id: 9, method: "make" });
      await vi.waitFor(() => expect(seen).toHaveLength(2));
      plugin.postMessage(rpc({ id: 1, error: theirs }));
      expect(await said).toBe(wordsOf("agents-off"));
    });

    it("says nothing of one Tisty never gave, gave before, or gave by another code", async () => {
      const { bridge, plugin, call, seen } = connect(off);
      await call(9, "make");
      const before = failed(bridge);
      await vi.waitFor(() => expect(seen).toHaveLength(2));
      plugin.postMessage(rpc({ id: 1, error: theirs }));
      expect(await before).toBeUndefined();

      const other = failed(bridge);
      await call(10, "make");
      plugin.postMessage(rpc({ id: 2, error: { code: 12, message: "locked" } }));
      expect(await other).toBeUndefined();
    });
  });

  it("rejects with timeout when the plugin never answers and ignores a late reply", async () => {
    const { bridge, plugin } = connect(echo, { timeoutMs: 30 });
    const sent: Message[] = [];
    plugin.onmessage = (event) => sent.push(JSON.parse(event.data));
    const outcome = bridge.call("ping").then(
      () => "resolved",
      (error: BridgeRefusal) => error.code,
    );
    expect(await outcome).toBe("timeout");
    plugin.postMessage(rpc({ id: sent[0]?.id, result: 1 }));
    await nap(40);
    expect(bridge.stopped).toBe(false);
    expect(sent).toHaveLength(1);
  });

  it("rejects with busy beyond the most pending host calls", async () => {
    const { bridge } = connect(echo, { mostPending: 2, timeoutMs: 5_000 });
    const first = bridge.call("a").catch((error: BridgeRefusal) => error.code);
    const second = bridge.call("b").catch((error: BridgeRefusal) => error.code);
    await expect(bridge.call("c")).rejects.toMatchObject({ code: "busy" });
    bridge.stop();
    expect(await first).toBe("stopped");
    expect(await second).toBe("stopped");
  });
});

describe("stopping the bridge", () => {
  it("rejects pending host calls with stopped, ignores later messages and fires onStopped once", async () => {
    const run = vi.fn(async () => 1);
    const { bridge, say, seen, onStopped } = connect(
      { m: { permission: "read", run } },
      {
        timeoutMs: 5_000,
      },
    );
    const pending = bridge.call("ping");
    const caught = pending.catch((error: BridgeRefusal) => error);
    bridge.stop();
    bridge.stop();
    const error = await caught;
    expect(error).toBeInstanceOf(BridgeRefusal);
    expect((error as BridgeRefusal).code).toBe("stopped");
    expect(bridge.stopped).toBe(true);
    expect(onStopped).toHaveBeenCalledTimes(1);
    expect(() => say({ id: 1, method: "m" })).not.toThrow();
    await nap(40);
    expect(run).not.toHaveBeenCalled();
    expect(seen.filter((one) => one.method === undefined)).toEqual([]);
    await expect(bridge.call("again")).rejects.toMatchObject({ code: "stopped" });
  });
});

describe("the rate of messages", () => {
  const at = (ms: number) => vi.setSystemTime(new Date(2026, 5, 10, 9, 0, 0, 0).getTime() + ms);

  it("stops the bridge on the message past the most per second", async () => {
    at(0);
    const { bridge, say, seen, settled, onStopped } = connect(echo, { mostPerSecond: 5 });
    for (let id = 1; id <= 5; id++) say({ id, method: "echo" });
    await settled(5);
    expect(bridge.stopped).toBe(false);
    say({ id: 6, method: "echo" });
    for (let i = 0; i < 200 && !bridge.stopped; i++) await nap(5);
    expect(bridge.stopped).toBe(true);
    expect(onStopped).toHaveBeenCalledTimes(1);
    await nap(30);
    expect(seen).toHaveLength(5);
  });

  it("counts malformed messages too", async () => {
    at(0);
    const { plugin, stopped, onStopped } = connect(echo, { mostPerSecond: 5 });
    for (let i = 0; i < 6; i++) plugin.postMessage("[]");
    expect(await stopped()).toBe(true);
    expect(onStopped).toHaveBeenCalledWith("flooded");
  });

  it("does not stop when each second holds no more than the limit", async () => {
    at(0);
    const { bridge, say, settled } = connect(echo, { mostPerSecond: 5 });
    let id = 0;
    for (const second of [0, 1, 2]) {
      at(second * 1000);
      for (let i = 0; i < 5; i++) say({ id: ++id, method: "echo" });
      await settled(id);
    }
    expect(bridge.stopped).toBe(false);
  });
});

describe("a method that waits on the person", () => {
  function waits() {
    let answer: (value: unknown) => void = () => {};
    const run: Methods[string]["run"] = (_args, _signal, waiting) => {
      const asked = new Promise((done) => (answer = done));
      return waiting ? waiting(asked) : asked;
    };
    const methods: Methods = { ask: { permission: "read", patient: true, run } };
    return { methods, answer: (value: unknown) => answer(value) };
  }

  it("runs past the time any other method has", async () => {
    const asked = waits();
    const { say, seen, settled } = connect(asked.methods, { timeoutMs: 20 });
    say({ id: 1, method: "ask" });
    await nap(80);
    expect(seen).toEqual([]);
    asked.answer("yes");
    expect(await settled(1)).toEqual([result(1, "yes")]);
  });

  it("holds the clock of what Tisty awaits from the plugin, which may wait for that answer", async () => {
    const asked = waits();
    const { bridge, say, seen } = connect(asked.methods, { timeoutMs: 40 });
    const command = bridge.call("command.run", null);
    const ended = vi.fn();
    command.then(ended, ended);
    say({ id: 1, method: "ask" });
    await nap(120);
    expect(ended).not.toHaveBeenCalled();

    asked.answer("yes");
    await nap(15);
    say({ id: seen[0]?.id, result: 1 });
    await expect(command).resolves.toBe(1);
  });

  it("counts again once the person answered, so a silent plugin is still found out", async () => {
    const asked = waits();
    const { bridge, say } = connect(asked.methods, { timeoutMs: 30 });
    const command = bridge.call("command.run", null);
    command.catch(() => undefined);
    say({ id: 1, method: "ask" });
    await nap(80);
    asked.answer("yes");
    await expect(command).rejects.toMatchObject({ code: "timeout" });
  });

  it("holds no clock before there is a question on screen", async () => {
    const methods: Methods = {
      ask: { permission: "read", patient: true, run: () => new Promise(() => {}) },
    };
    const { bridge, say } = connect(methods, { timeoutMs: 30 });
    const command = bridge.call("command.run", null);
    say({ id: 1, method: "ask" });
    await expect(command).rejects.toMatchObject({ code: "timeout" });
  });

  it("is aborted when the bridge stops", async () => {
    const heard = vi.fn();
    const methods: Methods = {
      ask: {
        permission: "read",
        patient: true,
        run: (_args, signal) =>
          new Promise((done) => {
            signal?.addEventListener("abort", () => {
              heard();
              done(null);
            });
          }),
      },
    };
    const { bridge, say } = connect(methods);
    say({ id: 1, method: "ask" });
    await nap(20);
    bridge.stop();
    expect(heard).toHaveBeenCalledOnce();
  });
});

describe("the sizes of a message", () => {
  const answering = () => {
    const run = vi.fn(async () => 1);
    return { run, ...connect({ m: { permission: "read", run } }) };
  };

  it("takes one of exactly the most characters", async () => {
    const { plugin, seen, settled, run } = answering();
    plugin.postMessage(textOfLength(1_000_000));
    await settled(1);
    expect(seen).toEqual([result(1, 1)]);
    expect(run).toHaveBeenCalledTimes(1);
  });

  it.each([1_000_001, 8_000_000])(
    "refuses a call of %i characters by its id as too big, and the page lives on",
    async (length) => {
      const { plugin, seen, settled, call, run, onStopped } = answering();
      plugin.postMessage(textOfLength(length));
      await settled(1);
      expect(seen).toEqual([error(1, 9, "too-big")]);
      expect(run).not.toHaveBeenCalled();
      expect(await call(2, "m")).toEqual(result(2, 1));
      expect(onStopped).not.toHaveBeenCalled();
    },
  );

  it("rejects the call whose answer is over the most, and the page lives on", async () => {
    const { bridge, plugin, onStopped } = connect(echo, { timeoutMs: 5_000 });
    plugin.onmessage = ({ data }) => {
      const { id } = JSON.parse(data);
      if (id !== undefined) plugin.postMessage(rpc({ id, result: "x".repeat(1_000_001) }));
    };
    await expect(bridge.call("ping")).rejects.toMatchObject({ code: "too-big" });
    expect(bridge.stopped).toBe(false);
    expect(onStopped).not.toHaveBeenCalled();
  });
});

describe("when a page was last used", () => {
  let now = 0;

  beforeEach(() => {
    now = 1_000;
    vi.spyOn(performance, "now").mockImplementation(() => now);
  });
  afterEach(() => {
    vi.mocked(performance.now).mockRestore();
  });

  const slow = (over: Partial<Methods[string]> = {}) => {
    let answer: () => void = () => {};
    const run = vi.fn(
      () =>
        new Promise<void>((done) => {
          answer = done;
        }),
    );
    const methods: Methods = { slow: { permission: "read", run, ...over } };
    return { methods, run, answer: () => answer() };
  };

  it.each([
    ["a plain one", {}],
    ["one that waits on the person", { patient: true as const }],
  ])("is now while a call of the page is unanswered, then stays: %s", async (_which, over) => {
    const asked = slow(over);
    const { bridge, say, settled } = connect(asked.methods);
    expect(bridge.usedAt).toBe(1_000);

    say({ id: 1, method: "slow" });
    await vi.waitFor(() => expect(asked.run).toHaveBeenCalled());
    now = 5_000;
    expect(bridge.usedAt).toBe(5_000);
    now = 9_000;
    expect(bridge.usedAt).toBe(9_000);
    asked.answer();
    await settled();
    now = 20_000;

    expect(bridge.usedAt).toBe(9_000);
  });

  it("is now while a call waits its turn behind another page", async () => {
    const asked = slow({ line: "usedAt" });
    const ahead = connect(asked.methods);
    ahead.say({ id: 1, method: "slow" });
    await vi.waitFor(() => expect(asked.run).toHaveBeenCalledTimes(1));
    const next = slow({ line: "usedAt" });
    const { bridge, say, settled } = connect(next.methods);

    now = 5_000;
    say({ id: 1, method: "slow" });
    await vi.waitFor(() => expect(bridge.usedAt).toBe(5_000));
    now = 9_000;
    expect(bridge.usedAt).toBe(9_000);
    expect(next.run).not.toHaveBeenCalled();

    asked.answer();
    await vi.waitFor(() => expect(next.run).toHaveBeenCalled());
    next.answer();
    await settled();
    now = 20_000;
    expect(bridge.usedAt).toBe(9_000);
  });

  it("is now while work goes on after the page was told it took too long", async () => {
    const asked = slow();
    const { bridge, say, settled } = connect(asked.methods, { timeoutMs: 20 });
    say({ id: 1, method: "slow" });
    await settled();

    now = 5_000;
    expect(bridge.usedAt).toBe(5_000);
    asked.answer();
    await nap(10);
    now = 20_000;

    expect(bridge.usedAt).toBe(5_000);
  });

  it.each([
    ["a method there is not", "gone"],
    ["a method it was not granted", "echo"],
  ])("moves with a call that was refused, for %s", async (_which, method) => {
    const { bridge, call } = connect(echo, {}, []);
    now = 7_000;

    await call(1, method);
    now = 20_000;

    expect(bridge.usedAt).toBe(7_000);
  });

  it.each(["ping", "look.changed"])(
    "does not move when Tisty calls the page: %s",
    async (method) => {
      const { bridge, plugin, seen, settled } = connect(echo);
      now = 5_000;

      const asked = bridge.call(method, {});
      await settled();
      expect(bridge.usedAt).toBe(1_000);
      plugin.postMessage(rpc({ id: seen[0]?.id, result: null }));
      await asked;

      expect(bridge.usedAt).toBe(1_000);
    },
  );
});
