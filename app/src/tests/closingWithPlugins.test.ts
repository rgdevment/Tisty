import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { OpenPlugin } from "../api/pluginOpened";

type Port = {
  onmessage: ((event: { data: string }) => void) | null;
  postMessage(said: string): void;
};
const pages = vi.hoisted(() => [] as Port[]);
const ipc = vi.hoisted(() => ({
  commands: [] as string[],
  write: (_args: { n: number }): Promise<unknown> => Promise.resolve(null),
}));

vi.mock("@tauri-apps/api/core", () => ({
  invoke: (cmd: string) => {
    ipc.commands.push(cmd);
    return Promise.resolve(null);
  },
}));
vi.mock("../api/plugins", () => ({
  callToken: () => "token",
  pluginCall: (_: string, _name: string, args: { n: number }) => ipc.write(args),
  pluginCancel: () => Promise.resolve(),
}));

import { departing } from "../departing";
import { adopt, fill } from "../locales";
import { MOST_PENDING } from "../plugins/bridge";
import { mountPlugin } from "../plugins/frame";
import { setOpen } from "../plugins/host";
import { reads } from "../plugins/methods";
import { MOST_WRITING, writesIn } from "../plugins/writing";
import { PATIENCE } from "../saving";
import { asksSure } from "../sure";

class Wire {
  port1: Port & { close(): void };
  port2: Port;
  constructor() {
    this.port1 = {
      onmessage: null,
      postMessage: (data) => this.port2.onmessage?.({ data }),
      close: () => undefined,
    };
    this.port2 = { onmessage: null, postMessage: (data) => this.port1.onmessage?.({ data }) };
    pages.push(this.port2);
  }
}

const SCRIBE = { id: "scribe", name: "Scribe", hears: [], granted: ["docs.write"] };
const MANY = 30;
let written: number[] = [];
let asked: string[] = [];
let closes = true;

const page = (answered: (ask: (n: number) => void) => void = () => {}) => {
  const frame = mountPlugin(
    document.body,
    { id: "scribe", page: "sheet" },
    {
      methods: reads("scribe"),
      grants: new Map([["docs.write", { permission: "docs.write" }]]),
    },
  );
  const port = pages[pages.length - 1];
  const told: string[] = [];
  const ask = (n: number, method = "docs.append") =>
    port.postMessage(JSON.stringify({ jsonrpc: "2.0", id: n, method, params: { id: "doc-1", n } }));
  port.onmessage = ({ data }) => {
    const { id, method, error } = JSON.parse(data);
    if (method === "command.run") return;
    if (method) return port.postMessage(JSON.stringify({ jsonrpc: "2.0", id, result: null }));
    told.push(error?.message ?? "ok");
    answered(ask);
  };
  return { frame, ask, told };
};

const each = (ms: number) => {
  ipc.write = ({ n }) =>
    new Promise((done) =>
      setTimeout(() => {
        written.push(n);
        done(null);
      }, ms),
    );
};
const closed = () => ipc.commands.includes("parted");
const pass = (ms: number) => vi.advanceTimersByTimeAsync(ms);
const all = Array.from({ length: MANY }, (_, at) => at + 1);

beforeEach(() => {
  vi.useFakeTimers();
  vi.stubGlobal("MessageChannel", Wire);
  adopt("en");
  setOpen([SCRIBE as unknown as OpenPlugin]);
  written = [];
  asked = [];
  closes = true;
  ipc.commands.length = 0;
  asksSure((said) => {
    asked.push(said);
    return Promise.resolve(closes);
  });
});
afterEach(async () => {
  await pass(200_000);
  asksSure(null);
  setOpen(null);
  document.body.replaceChildren();
  vi.unstubAllGlobals();
  vi.useRealTimers();
});

describe("closing Tisty while a plugin's page is open and its writes wait in line", () => {
  it.each([400, 900])("writes all of them before it goes, at %i ms each", async (ms) => {
    each(ms);
    const { ask, told } = page();
    for (const n of all) ask(n);
    void departing();

    await pass(ms * MANY - 1);
    expect(closed()).toBe(false);
    await pass(1_000);

    expect(closed()).toBe(true);
    expect(written).toEqual(all);
    expect(told).toEqual(all.map(() => "ok"));
    expect(asked).toEqual([]);
  });

  it("writes one that takes longer than any other call may", async () => {
    each(12_000);
    page().ask(1);
    void departing();
    await pass(12_500);

    expect(written).toEqual([1]);
    expect(closed()).toBe(true);
  });

  it("asks at thirty seconds, naming the plugin, and closes all the same if told so", async () => {
    each(1_500);
    const { ask } = page();
    for (const n of all) ask(n);
    void departing();
    await pass(PATIENCE - 1);
    expect(asked).toEqual([]);

    await pass(1_000);

    expect(asked).toEqual([fill("partingUnsavedIn", "Scribe")]);
    expect(closed()).toBe(true);
  });

  it("stays if told so, and goes on writing", async () => {
    closes = false;
    each(1_500);
    const { ask } = page();
    for (const n of all) ask(n);
    void departing();
    await pass(PATIENCE + 30_000);

    expect(closed()).toBe(false);
    expect(ipc.commands).toContain("parting_stays");
    expect(written).toEqual(all);
  });

  it("asks when one was refused meanwhile, and not when it was then made good", async () => {
    closes = false;
    ipc.write = () => new Promise((_, no) => setTimeout(() => no("locked"), 100));
    page().ask(1);
    void departing();
    await pass(1_000);
    expect(asked).toEqual([fill("partingUnsavedIn", "Scribe")]);

    asked = [];
    ipc.write = ({ n }) =>
      new Promise((done, no) => setTimeout(() => (n === 1 ? no("locked") : done(null)), 100));
    let again = true;
    page((ask) => {
      if (again) ask(2);
      again = false;
    }).ask(1);
    void departing();
    await pass(1_000);
    expect(asked).toEqual([]);
    expect(closed()).toBe(true);
  });

  it("is never kept in by one that writes without end", async () => {
    each(100);
    let n = 1;
    const { ask, frame } = page((more) => {
      n += 1;
      more(n);
    });
    ask(1);
    void departing();
    await pass(PATIENCE + 1_000);

    expect(asked).toEqual([fill("partingUnsavedIn", "Scribe")]);
    expect(closed()).toBe(true);
    frame.stop();
  });
});

describe("the writes a plugin has in line", () => {
  it("hold the clock of what Tisty asked of it, which may be waiting for them", async () => {
    each(12_000);
    const { frame, ask } = page();
    const failed = vi.fn();
    void frame.bridge.call("command.run", {}, 10_000).catch(failed);
    ask(1);
    await pass(12_000);
    expect(failed).not.toHaveBeenCalled();

    await pass(10_000);
    expect(failed).toHaveBeenCalledOnce();
  });

  it("are refused as busy past the most, counting those of a page already gone", async () => {
    each(100);
    for (let pages = MOST_WRITING / MOST_PENDING; pages > 0; pages -= 1) {
      const left = page();
      for (let n = 1; n <= MOST_PENDING; n += 1) left.ask(n);
      left.frame.stop();
    }
    const next = page();
    next.ask(1);
    next.ask(2, "docs.get");
    await pass(0);
    expect(next.told).toContain("busy");

    await pass(150);
    next.ask(3);
    await pass(100_000);
    expect(next.told[next.told.length - 1]).toBe("ok");
    expect(written).toHaveLength(MOST_WRITING + 1);
  });

  it("are waited for by whoever opens the document they go to, and by no other", async () => {
    each(1_000);
    const { ask } = page();
    ask(1);
    expect(writesIn(["doc-2"])).toBeUndefined();
    const done = vi.fn();
    void writesIn(["doc-1"])?.then(done);
    await pass(900);
    expect(done).not.toHaveBeenCalled();
    await pass(200);
    expect(done).toHaveBeenCalled();
    expect(writesIn(["doc-1"])).toBeUndefined();
  });
});
