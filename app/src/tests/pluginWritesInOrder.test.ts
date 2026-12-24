import { existsSync, readFileSync } from "node:fs";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { above } from "./above";

const ipc = vi.hoisted(() => ({ call: vi.fn(), cancel: vi.fn(async () => undefined) }));
let tokens = 0;
vi.mock("../api/plugins", () => ({
  callToken: () => {
    tokens += 1;
    return `token-${tokens}`;
  },
  pluginCall: ipc.call,
  pluginCancel: ipc.cancel,
}));

import { isWrite } from "../../../templates/plugin/sdk/line";
import { patienceFor } from "../../../templates/plugin/sdk/patience";
import { CALL_TIMEOUT_MS, type Methods, openBridge, TURN_TIMEOUT_MS } from "../plugins/bridge";
import { reads } from "../plugins/methods";
import { unsettled } from "../saving";

const GRANTED = ["docs.read", "docs.write", "tasks.write", "store.own", "linked.write"];

type Sent = {
  name: string;
  key: unknown;
  done: (value: unknown) => void;
  fail: (why: unknown) => void;
};
let sent: Sent[] = [];
let many = 0;
let plugin = "";
const names = () => sent.map(({ name, key }) => `${name} ${key}`);

const page = (
  limits: { timeoutMs?: number; turnMs?: number } = {},
  more: Methods = {},
  id = plugin,
) => {
  const { port1, port2 } = new MessageChannel();
  const bridge = openBridge(port1, {
    methods: { ...reads(id), ...more },
    grants: new Map(GRANTED.map((permission) => [permission, { permission }])),
    ...limits,
  });
  const told = new Map<number, string>();
  port2.onmessage = ({ data }) => {
    const { id: which, error } = JSON.parse(data);
    told.set(which, error?.message ?? "ok");
  };
  let last = 0;
  const ask = (method: string, key: unknown) => {
    last += 1;
    port2.postMessage(JSON.stringify({ jsonrpc: "2.0", id: last, method, params: { key } }));
    return last;
  };
  return { bridge, ask, told };
};

const until = (what: () => void) => vi.waitFor(what, { timeout: 5_000, interval: 5 });
const quiet = (ms = 40) => new Promise((done) => setTimeout(done, ms));

beforeEach(() => {
  many += 1;
  plugin = `acme-${many}`;
  sent = [];
  ipc.cancel.mockClear();
  ipc.call.mockReset().mockImplementation(
    (_: string, name: string, args: { key: unknown }) =>
      new Promise((done, fail) => {
        sent.push({ name, key: args.key, done, fail });
      }),
  );
});
afterEach(async () => {
  while (unsettled()) {
    for (const one of sent) one.done(null);
    await quiet(5);
  }
});

describe("what a plugin writes, one call right after another", () => {
  it.each(["store.set", "store.delete", "docs.update", "tasks.addNote"])(
    "sends each %s once the one before it ended, even refused, so the newest is the last",
    async (name) => {
      const { ask, told } = page();
      for (const one of [1, 2, 3]) ask(name, one);
      await until(() => expect(names()).toEqual([`${name} 1`]));
      await quiet();
      expect(names()).toEqual([`${name} 1`]);

      sent[0].fail("failed");
      await until(() => expect(names()).toEqual([`${name} 1`, `${name} 2`]));
      expect(told.get(1)).toBe("failed");

      sent[1].done(null);
      await until(() => expect(names()).toEqual([`${name} 1`, `${name} 2`, `${name} 3`]));
      expect(told.get(2)).toBe("ok");
    },
  );

  it("reads its own store after what it had just written there", async () => {
    const { ask } = page();
    ask("store.set", 1);
    ask("store.get", 2);
    await until(() => expect(sent).toHaveLength(1));
    await quiet();
    expect(names()).toEqual(["store.set 1"]);

    sent[0].done(null);

    await until(() => expect(names()).toEqual(["store.set 1", "store.get 2"]));
  });

  it("keeps nothing else waiting: other plugins, other kinds and plain reads", async () => {
    const mine = page();
    const other = page({}, {}, `${plugin}-other`);
    mine.ask("store.set", 1);
    mine.ask("docs.update", 2);
    mine.ask("docs.get", 3);
    other.ask("store.set", 4);

    await until(() =>
      expect(names().sort()).toEqual(["docs.get 3", "docs.update 2", "store.set 1", "store.set 4"]),
    );
  });

  it("goes on while the plugin waits for the person to answer a question", async () => {
    const asking: Methods = {
      "linked.propose": {
        permission: "linked.write",
        patient: true,
        run: () => new Promise(() => {}),
      },
    };
    const { ask, told } = page({}, asking);
    const question = ask("linked.propose", 1);
    const write = ask("store.set", 2);
    await until(() => expect(names()).toEqual(["store.set 2"]));

    sent[0].done(null);

    await until(() => expect(told.get(write)).toBe("ok"));
    expect(told.has(question)).toBe(false);
  });

  it("starts the clock of a read at its turn, not while it waits", async () => {
    const { ask, told } = page({ timeoutMs: 400 });
    for (const one of [1, 2, 3]) ask("store.get", one);
    for (const n of [0, 1, 2]) {
      await until(() => expect(sent).toHaveLength(n + 1));
      await quiet(250);
      sent[n].done(null);
    }

    await until(() => expect([...told.values()]).toEqual(["ok", "ok", "ok"]));
    expect(ipc.cancel).not.toHaveBeenCalled();
  });

  it.each(["store.set", "docs.addEntry", "tasks.create"])(
    "never gives up on a %s by the clock, neither at its turn nor while it waits for it",
    async (name) => {
      const { ask, told } = page({ timeoutMs: 20, turnMs: 40 });
      ask(name, 1);
      ask(name, 2);
      await quiet(150);
      expect(told.size).toBe(0);
      expect(ipc.cancel).not.toHaveBeenCalled();
      expect(names()).toEqual([`${name} 1`]);

      sent[0].done(null);
      await until(() => expect(names()).toEqual([`${name} 1`, `${name} 2`]));
      sent[1].done(null);

      await until(() => expect([...told.values()]).toEqual(["ok", "ok"]));
    },
  );

  it("tells a read whose turn never comes, and never sends it after that", async () => {
    const { ask, told } = page({ timeoutMs: 20, turnMs: 60 });
    ask("store.set", 1);
    ask("store.get", 2);
    await until(() => expect(told.get(2)).toBe("timeout"));

    sent[0].done(null);
    await quiet();
    expect(names()).toEqual(["store.set 1"]);

    ask("store.set", 3);
    await until(() => expect(names()).toEqual(["store.set 1", "store.set 3"]));
  });

  it("still sends the ones in line when the person leaves the page, before what the next page writes", async () => {
    const left = page();
    left.ask("store.set", 1);
    left.ask("store.set", 2);
    await until(() => expect(sent).toHaveLength(1));
    left.bridge.stop();
    page().ask("store.set", 3);
    await quiet();
    expect(names()).toEqual(["store.set 1"]);

    sent[0].done(null);
    await until(() => expect(sent).toHaveLength(2));
    sent[1].done(null);

    await until(() => expect(names()).toEqual(["store.set 1", "store.set 2", "store.set 3"]));
    expect(ipc.cancel).not.toHaveBeenCalled();
  });

  it("is answered before the library of a plugin gives up on a read", () => {
    expect(patienceFor("tasks.list")).toBeGreaterThan(TURN_TIMEOUT_MS + CALL_TIMEOUT_MS);
  });

  it("is waited for by the library of a plugin and by Tisty's own, all that Tisty writes and nothing else", () => {
    const lasting = Object.keys(reads("p")).filter((name) => reads("p")[name].lasting);
    expect(lasting).not.toEqual([]);
    expect(Object.keys(reads("p")).filter(isWrite)).toEqual(lasting);

    const contract: { methods: { name: string; "x-tisty-limits": object }[] } = JSON.parse(
      readFileSync(above("packages/tisty-api/contract/openrpc.json"), "utf8"),
    );
    const endless = contract.methods
      .filter((one) => !("timeoutMs" in one["x-tisty-limits"]))
      .map((one) => one.name);
    expect(Object.keys(reads("p")).filter((name) => endless.includes(name))).toEqual(lasting);
    for (const own of ["agents", "brainsty", "diagrams", "diary", "ideas"]) {
      const folders = above(`core-plugins/${own}`);
      const at = ["sdk", "src"]
        .map((folder) => `${folders}/${folder}/bridge.ts`)
        .find((one) => existsSync(one));
      const code = readFileSync(at ?? "", "utf8");
      expect(code, own).toMatch(/patienceFor\(method\)/);
    }
  });

  it("has no time limit in the contract for any call whose permission is to write", () => {
    const contract: {
      methods: {
        name: string;
        "x-tisty-limits": object;
        "x-tisty-permissions": { of: { id: string }[] };
      }[];
    } = JSON.parse(readFileSync("../packages/tisty-api/contract/openrpc.json", "utf8"));
    const writing = contract.methods.filter(
      ({ "x-tisty-permissions": { of } }) =>
        of.length > 0 && of.every(({ id }) => id.endsWith(".write")),
    );
    expect(writing.map((one) => one.name)).toContain("block.update");
    const cut = writing.filter((one) => "timeoutMs" in one["x-tisty-limits"]);
    expect(cut.map((one) => one.name)).toEqual([]);
  });

  it("has Tisty wait for them as it closes", async () => {
    expect(unsettled()).toBe(false);
    page().ask("store.set", 1);
    await until(() => expect(sent).toHaveLength(1));
    expect(unsettled()).toBe(true);

    sent[0].done(null);

    await until(() => expect(unsettled()).toBe(false));
  });
});
