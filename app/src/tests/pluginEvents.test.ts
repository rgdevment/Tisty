import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { type Bridge, BridgeRefusal, openBridge } from "../plugins/bridge";
import {
  type Changes,
  EVENT_KINDS,
  type EventKind,
  isEventKind,
  kindsHeard,
  kindsOf,
  type Listener,
  merged,
  openHall,
} from "../plugins/events";

const nap = (ms: number) => new Promise((resolve) => setTimeout(resolve, ms));
const open: { close(): void }[] = [];
const rejections: unknown[] = [];
const onRejection = (reason: unknown) => rejections.push(reason);

beforeEach(() => {
  rejections.length = 0;
  process.on("unhandledRejection", onRejection);
});

afterEach(() => {
  process.off("unhandledRejection", onRejection);
  for (const one of open.splice(0)) one.close();
});

type Asked = { jsonrpc: string; id: number; method: string; params: Changes & { kind: string } };

const rpc = (message: object) => JSON.stringify({ jsonrpc: "2.0", ...message });
const UNSAID: Changes = { items: [], more: true };
const STRAY = rpc({ id: 999, result: null });

const event = (id: number, kind: EventKind, changes: Changes = UNSAID) => ({
  jsonrpc: "2.0",
  id,
  method: "events.changed",
  params: { kind, ...changes },
});

function wardOf() {
  return { failed: vi.fn(), worked: vi.fn() };
}

function plugin(hears: EventKind[], answers = false, timeoutMs = 5_000, id = "a-plugin") {
  const channel = new MessageChannel();
  const seen: Asked[] = [];
  channel.port2.onmessage = (event) => {
    const asked: Asked = JSON.parse(event.data);
    seen.push(asked);
    if (answers) channel.port2.postMessage(rpc({ id: asked.id, result: null }));
  };
  const bridge: Bridge = openBridge(channel.port1, {
    methods: {},
    grants: new Map(),
    timeoutMs,
  });
  open.push(channel.port1, channel.port2);
  const listener: Listener = { plugin: id, bridge, hears: new Set(hears) };
  return { bridge, listener, seen, port: channel.port2 };
}

describe("telling the hall", () => {
  it("returns synchronously even when a plugin never answers", async () => {
    const hall = openHall(5_000);
    const hung = plugin(["tasks"]);
    hall.join("hung", hung.listener);
    const order: string[] = [];
    const result = hall.tell("tasks");
    order.push("after tell");
    expect(result).toBeUndefined();
    expect(order).toEqual(["after tell"]);
    await nap(30);
    expect(hung.seen).toHaveLength(1);
  });

  it("never reaches a plugin that was not granted the kind", async () => {
    const hall = openHall(5_000);
    const deaf = plugin(["docs"]);
    hall.join("deaf", deaf.listener);
    hall.tell("tasks");
    await nap(40);
    expect(deaf.seen).toEqual([]);
  });

  it("posts a granted kind nobody named items for as more, with none", async () => {
    const hall = openHall(5_000);
    const hearing = plugin(["tasks"]);
    hall.join("hearing", hearing.listener);
    hall.tell("tasks");
    for (let i = 0; i < 100 && hearing.seen.length < 1; i++) await nap(5);
    expect(hearing.seen).toEqual([event(1, "tasks")]);
  });

  it("posts each plugin the tasks named for it, and nothing to one that has none", async () => {
    const hall = openHall(5_000);
    const named = plugin(["tasks"], true, 5_000, "named");
    const other = plugin(["tasks"], true, 5_000, "other");
    hall.join("named#1", named.listener);
    hall.join("other#1", other.listener);
    const changes: Changes = { items: [{ id: "t1", change: "closed" }], more: false };
    hall.tell("tasks", { named: changes });
    await vi.waitFor(() => expect(named.seen).toEqual([event(1, "tasks", changes)]));
    await nap(30);
    expect(other.seen).toEqual([]);
  });

  it("tells nothing to a plugin whose id is a word every object carries", async () => {
    const hall = openHall(5_000);
    const odd = plugin(["tasks"], true, 5_000, "constructor");
    hall.join("constructor#1", odd.listener);
    hall.tell("tasks", {});
    await nap(30);
    expect(odd.seen).toEqual([]);
  });

  it("tells together what changed while a page had not answered", async () => {
    const hall = openHall(5_000);
    const slow = plugin(["tasks"]);
    hall.join("slow#1", slow.listener);
    const of = (id: string, change: "created" | "closed" | "removed"): Changes => ({
      items: [{ id, change }],
      more: false,
    });
    hall.tell("tasks", { "a-plugin": of("a", "created") });
    await vi.waitFor(() => expect(slow.seen).toHaveLength(1));
    hall.tell("tasks", { "a-plugin": of("b", "created") });
    hall.tell("tasks", { "a-plugin": of("b", "closed") });
    hall.tell("tasks", { "a-plugin": of("c", "removed") });
    hall.tell("tasks", {});
    slow.port.postMessage(rpc({ id: 1, result: null }));
    await vi.waitFor(() => expect(slow.seen).toHaveLength(2));
    expect(slow.seen[1]?.params).toEqual({
      kind: "tasks",
      items: [
        { id: "b", change: "created" },
        { id: "c", change: "removed" },
      ],
      more: false,
    });
  });
});

describe("kindsHeard", () => {
  it("hears nothing from a grant without within", () => {
    expect(kindsHeard([{ permission: "events.hear" }]).size).toBe(0);
  });

  it("ignores unknown kinds", () => {
    const heard = kindsHeard([{ permission: "events.hear", within: ["tasks", "nope", "TASKS"] }]);
    expect([...heard]).toEqual(["tasks"]);
  });

  it("ignores other permissions", () => {
    expect(kindsHeard([{ permission: "tasks.read", within: ["tasks", "docs"] }]).size).toBe(0);
  });

  it("unions several grants", () => {
    const heard = kindsHeard([
      { permission: "events.hear", within: ["tasks"] },
      { permission: "tasks.read", within: ["links"] },
      { permission: "events.hear", within: ["docs", "tasks"] },
    ]);
    expect([...heard].sort()).toEqual(["docs", "tasks"]);
  });

  it("recognises only the known kinds", () => {
    for (const kind of EVENT_KINDS) expect(isEventKind(kind)).toBe(true);
    for (const other of ["x", "", 1, null, undefined, {}]) expect(isEventKind(other)).toBe(false);
  });
});

describe("a plugin that never answers", () => {
  it("gets one call at a time out of a thousand tells and never blocks a healthy one", async () => {
    const hall = openHall(80);
    const hung = plugin(["tasks"]);
    const healthy = plugin(["tasks"], true);
    hall.join("hung", hung.listener);
    hall.join("healthy", healthy.listener);
    for (let i = 0; i < 1000; i++) hall.tell("tasks");
    await nap(30);
    expect(hung.seen).toHaveLength(1);
    expect(healthy.seen).toHaveLength(2);
    expect(healthy.seen[0]).toEqual(event(1, "tasks"));
    await nap(150);
    expect(hung.seen).toHaveLength(2);
    expect(hung.seen[1]).toEqual(event(2, "tasks"));
    await nap(200);
    expect(hung.seen).toHaveLength(2);
    expect(rejections).toEqual([]);
  });

  it("drops the stuck delivery after the timeout and sends one coalesced follow-up", async () => {
    const hall = openHall(40);
    const hung = plugin(["tasks", "docs"]);
    hall.join("hung", hung.listener);
    hall.tell("tasks");
    hall.tell("docs");
    await nap(15);
    hall.tell("tasks");
    hall.tell("tasks");
    hall.tell("tasks");
    expect(hung.seen).toHaveLength(2);
    await nap(120);
    const kinds = hung.seen.map((one) => one.params.kind);
    expect(kinds.filter((one) => one === "tasks")).toHaveLength(2);
    expect(kinds.filter((one) => one === "docs")).toHaveLength(1);
    await nap(120);
    expect(hung.seen).toHaveLength(3);
    expect(rejections).toEqual([]);
  });

  it("delivers again once the plugin has answered", async () => {
    const hall = openHall(5_000);
    const healthy = plugin(["tasks"], true);
    hall.join("healthy", healthy.listener);
    hall.tell("tasks");
    for (let i = 0; i < 100 && healthy.seen.length < 1; i++) await nap(5);
    await nap(10);
    hall.tell("tasks");
    for (let i = 0; i < 100 && healthy.seen.length < 2; i++) await nap(5);
    expect(healthy.seen).toHaveLength(2);
  });
});

describe("leaving the hall", () => {
  it("drops a stopped bridge on the next tell without throwing", async () => {
    const hall = openHall(5_000);
    const one = plugin(["tasks"]);
    const two = plugin(["tasks"], true);
    hall.join("one", one.listener);
    hall.join("two", two.listener);
    expect(hall.listening).toBe(2);
    one.bridge.stop();
    expect(() => hall.tell("tasks")).not.toThrow();
    expect(hall.listening).toBe(1);
    for (let i = 0; i < 100 && two.seen.length < 1; i++) await nap(5);
    expect(two.seen).toHaveLength(1);
    expect(one.seen).toEqual([]);
    expect(rejections).toEqual([]);
  });

  it("drops a bridge stopped mid-delivery without a follow-up", async () => {
    const hall = openHall(5_000);
    const one = plugin(["tasks"]);
    hall.join("one", one.listener);
    hall.tell("tasks");
    hall.tell("tasks");
    await nap(20);
    one.bridge.stop();
    await nap(20);
    expect(hall.listening).toBe(0);
    expect(one.seen).toHaveLength(1);
    expect(rejections).toEqual([]);
  });

  it("returns a leave function that removes the listener", async () => {
    const hall = openHall(5_000);
    const one = plugin(["tasks"]);
    const leave = hall.join("one", one.listener);
    expect(hall.listening).toBe(1);
    leave();
    expect(hall.listening).toBe(0);
    hall.tell("tasks");
    await nap(30);
    expect(one.seen).toEqual([]);
  });

  it("does not let an old leave remove a listener that joined again under the same id", () => {
    const hall = openHall(5_000);
    const first = plugin(["tasks"]);
    const second = plugin(["tasks"]);
    const leaveFirst = hall.join("p", first.listener);
    hall.join("p", second.listener);
    leaveFirst();
    expect(hall.listening).toBe(1);
  });
});

describe("reporting what is wanted", () => {
  const sorted = (kinds: ReadonlySet<EventKind>) => [...kinds].sort();

  it("reports the union of kinds when a plugin joins", () => {
    const seen: EventKind[][] = [];
    const hall = openHall(5_000, (kinds) => seen.push(sorted(kinds)));
    hall.join("one", plugin(["tasks"]).listener);
    hall.join("two", plugin(["docs", "tasks"]).listener);
    expect(seen).toEqual([["tasks"], ["docs", "tasks"]]);
  });

  it("reports again only when the union changes", () => {
    const seen: EventKind[][] = [];
    const hall = openHall(5_000, (kinds) => seen.push(sorted(kinds)));
    hall.join("one", plugin(["tasks"]).listener);
    hall.join("two", plugin(["tasks"]).listener);
    hall.join("three", plugin(["tasks"]).listener);
    expect(seen).toEqual([["tasks"]]);
    hall.join("four", plugin(["sync"]).listener);
    expect(seen).toEqual([["tasks"], ["sync", "tasks"]]);
  });

  it("reports a smaller union when a plugin leaves and an empty one when the last leaves", () => {
    const seen: EventKind[][] = [];
    const hall = openHall(5_000, (kinds) => seen.push(sorted(kinds)));
    const leaveOne = hall.join("one", plugin(["tasks"]).listener);
    const leaveTwo = hall.join("two", plugin(["docs"]).listener);
    leaveOne();
    leaveTwo();
    expect(seen).toEqual([["tasks"], ["docs", "tasks"], ["docs"], []]);
  });

  it("reports an empty set when the last listener is found stopped", () => {
    const seen: EventKind[][] = [];
    const hall = openHall(5_000, (kinds) => seen.push(sorted(kinds)));
    const one = plugin(["tasks"]);
    hall.join("one", one.listener);
    one.bridge.stop();
    hall.tell("tasks");
    expect(seen).toEqual([["tasks"], []]);
  });

  it("reports an empty set when the last listener is found stopped after a delivery", async () => {
    const seen: EventKind[][] = [];
    const hall = openHall(5_000, (kinds) => seen.push(sorted(kinds)));
    const one = plugin(["tasks"]);
    hall.join("one", one.listener);
    hall.tell("tasks");
    await nap(20);
    one.bridge.stop();
    await nap(20);
    expect(seen).toEqual([["tasks"], []]);
  });

  it("does not report when a stale leave finds the id taken by another listener", () => {
    const seen: EventKind[][] = [];
    const hall = openHall(5_000, (kinds) => seen.push(sorted(kinds)));
    const leaveFirst = hall.join("p", plugin(["tasks"]).listener);
    hall.join("p", plugin(["tasks"]).listener);
    leaveFirst();
    expect(seen).toEqual([["tasks"]]);
  });

  it("does not report a plugin that hears nothing", () => {
    const seen: EventKind[][] = [];
    const hall = openHall(5_000, (kinds) => seen.push(sorted(kinds)));
    hall.join("quiet", plugin([]).listener);
    expect(seen).toEqual([]);
  });
});

describe("the event kinds", () => {
  it("match the EVENTS table in the Rust permission module", () => {
    const source = readFileSync(
      resolve(process.cwd(), "../crates/tisty-plugin/src/permission.rs"),
      "utf8",
    );
    const found = /pub const EVENTS: &\[&str\] = &\[([^\]]*)\]/.exec(source);
    expect(found).not.toBeNull();
    const rust = [...(found?.[1] ?? "").matchAll(/"([^"]+)"/g)].map((one) => one[1]);
    expect([...EVENT_KINDS]).toEqual(rust);
  });
});

describe("a per-call timeout on the bridge", () => {
  it("cuts a call at its own limit even when the bridge limit is larger", async () => {
    const hung = plugin([], false, 5_000);
    const started = Date.now();
    await expect(hung.bridge.call("events.changed", { kind: "tasks" }, 30)).rejects.toMatchObject({
      code: "timeout",
    });
    expect(Date.now() - started).toBeLessThan(1_000);
  });
});

// A frame that said something to Tisty, so it is expected to answer.
async function talking(one: { bridge: Bridge }, port: MessagePort) {
  port.postMessage(STRAY);
  for (let i = 0; i < 100 && !one.bridge.heard; i++) await nap(5);
}

describe("the health of a plugin that hears", () => {
  it("tells a delivery answered in time as work done, under the plugin's id", async () => {
    const ward = wardOf();
    const hall = openHall(5_000, undefined, ward);
    const healthy = plugin(["tasks"], true, 5_000, "healthy");
    hall.join("healthy#1", healthy.listener);
    hall.tell("tasks");
    for (let i = 0; i < 100 && ward.worked.mock.calls.length === 0; i++) await nap(5);
    expect(ward.worked).toHaveBeenCalledWith("healthy");
    expect(ward.failed).not.toHaveBeenCalled();
  });

  it("tells a frame that talks and does not answer in time as silent, never swallowing it", async () => {
    const ward = wardOf();
    const hall = openHall(30, undefined, ward);
    const hung = plugin(["tasks"], false, 5_000, "hung");
    await talking(hung, hung.port);
    hall.join("hung#1", hung.listener);
    hall.tell("tasks");
    for (let i = 0; i < 100 && ward.failed.mock.calls.length === 0; i++) await nap(5);
    expect(ward.failed).toHaveBeenCalledWith("hung", "silent");
    expect(ward.worked).not.toHaveBeenCalled();
    expect(rejections).toEqual([]);
  });

  it("counts nothing against a frame that never talked, as one still loading", async () => {
    const ward = wardOf();
    const hall = openHall(30, undefined, ward);
    const loading = plugin(["tasks"], false, 5_000, "loading");
    hall.join("loading#1", loading.listener);
    hall.tell("tasks");
    await nap(120);
    expect(ward.failed).not.toHaveBeenCalled();
    expect(ward.worked).not.toHaveBeenCalled();
  });

  it("delivers to each frame of a plugin, and one leaving does not deafen the other", async () => {
    const hall = openHall(5_000, undefined, wardOf());
    const hidden = plugin(["links"], true, 5_000, "brainsty");
    const view = plugin(["links"], true, 5_000, "brainsty");
    const leave = hall.join("brain#1", hidden.listener);
    hall.join("brain#2", view.listener);
    hall.tell("links");
    await nap(30);
    expect(hidden.seen).toHaveLength(1);
    expect(view.seen).toHaveLength(1);
    leave();
    hall.tell("links");
    await nap(30);
    expect(hidden.seen).toHaveLength(1);
    expect(view.seen).toHaveLength(2);
  });

  it("takes a refusal answered in time as the plugin being there, not as a failure", async () => {
    const ward = wardOf();
    const hall = openHall(5_000, undefined, ward);
    const channel = new MessageChannel();
    channel.port2.onmessage = (event) =>
      channel.port2.postMessage(
        rpc({ id: JSON.parse(event.data).id, error: { code: 1, message: "x" } }),
      );
    const bridge: Bridge = openBridge(channel.port1, { methods: {}, grants: new Map() });
    open.push(channel.port1, channel.port2);
    channel.port2.postMessage(STRAY);
    for (let i = 0; i < 100 && !bridge.heard; i++) await nap(5);
    hall.join("refuses#1", { plugin: "refuses", bridge, hears: new Set(["tasks"]) });
    hall.tell("tasks");
    for (let i = 0; i < 100 && ward.worked.mock.calls.length === 0; i++) await nap(5);
    expect(ward.worked).toHaveBeenCalledWith("refuses");
    expect(ward.failed).not.toHaveBeenCalled();
  });
});

describe("the health of a plugin that answers with its own error", () => {
  const answering = async (answer: object) => {
    const ward = wardOf();
    const hall = openHall(5_000, undefined, ward);
    const channel = new MessageChannel();
    channel.port2.onmessage = (event) =>
      channel.port2.postMessage(rpc({ id: JSON.parse(event.data).id, ...answer }));
    const bridge = openBridge(channel.port1, { methods: {}, grants: new Map() });
    open.push(channel.port1, channel.port2);
    await talking({ bridge }, channel.port2);
    hall.join("own#1", { plugin: "own", bridge, hears: new Set(["docs"]) });
    hall.tell("docs");
    await vi.waitFor(() =>
      expect(ward.worked.mock.calls.length + ward.failed.mock.calls.length).toBe(1),
    );
    return ward;
  };

  it.each(["timeout", "stopped", "invalid", "busy", "unreadable"])(
    "takes the plugin's own %s as an answer, never as silence or garbage",
    async (message) => {
      const ward = await answering({ error: { code: 3, message } });
      expect(ward.worked).toHaveBeenCalledWith("own");
      expect(ward.failed).not.toHaveBeenCalled();
    },
  );

  it("counts an answer with neither a result nor an error as unreadable", async () => {
    const ward = await answering({});
    expect(ward.failed).toHaveBeenCalledWith("own", "unreadable");
    expect(ward.worked).not.toHaveBeenCalled();
  });
});

describe("merging what changed", () => {
  const NAMES = ["created", "changed", "closed", "reopened", "removed"] as const;
  const AFTER = {
    created: ["created", "created", "created", "created", "removed"],
    changed: ["created", "changed", "closed", "reopened", "removed"],
    closed: ["changed", "closed", "closed", "changed", "removed"],
    reopened: ["changed", "reopened", "changed", "reopened", "removed"],
    removed: ["changed", "changed", "changed", "changed", "removed"],
  } as const;
  const pairs = NAMES.flatMap((was) => NAMES.map((now, at) => [was, now, AFTER[was][at]] as const));
  const one = (change: (typeof NAMES)[number], id = "t"): Changes => ({
    items: [{ id, change }],
    more: false,
  });
  const many = (from: number, to: number): Changes => ({
    items: Array.from({ length: to - from }, (_, n) => ({
      id: `t${from + n}`,
      change: "changed" as const,
    })),
    more: false,
  });

  it.each(pairs)("tells %s then %s as %s", (was, now, both) => {
    expect(merged(one(was), one(now))).toEqual(one(both as (typeof NAMES)[number]));
  });

  it("keeps what is now said when nothing waited", () => {
    const now = one("closed");
    expect(merged(undefined, now)).toBe(now);
  });

  it("keeps the items of both sides", () => {
    expect(merged(one("created", "a"), one("removed", "b"))).toEqual({
      items: [
        { id: "a", change: "created" },
        { id: "b", change: "removed" },
      ],
      more: false,
    });
  });

  it.each([
    [UNSAID, one("closed")],
    [one("closed"), UNSAID],
  ])("says only more when either side has more: %j then %j", (was, now) => {
    expect(merged(was, now)).toEqual(UNSAID);
  });

  it("names 200 tasks and says only more past them", () => {
    expect(merged(many(0, 100), many(100, 200)).items).toHaveLength(200);
    expect(merged(many(0, 100), many(100, 201))).toEqual(UNSAID);
  });
});

describe("the health of a delivery that never reached the frame", () => {
  const refusing = (code: ConstructorParameters<typeof BridgeRefusal>[0]): Bridge => ({
    call: vi.fn(() => Promise.reject(new BridgeRefusal(code))),
    stop: vi.fn(),
    stopped: false,
    heard: true,
    usedAt: Number.NEGATIVE_INFINITY,
  });

  it("counts garbage a frame answers an event with, as unreadable", async () => {
    const ward = wardOf();
    const hall = openHall(30, undefined, ward);
    hall.join("odd#1", { plugin: "odd", bridge: refusing("invalid"), hears: new Set(["docs"]) });
    hall.tell("docs");
    await vi.waitFor(() => expect(ward.failed).toHaveBeenCalledWith("odd", "unreadable"));
  });

  it("counts nothing against a frame the window let go while it was asked", async () => {
    const ward = wardOf();
    const hall = openHall(30, undefined, ward);
    const bridge = { ...refusing("stopped"), stopped: true };
    hall.join("gone#1", { plugin: "gone", bridge, hears: new Set(["docs"]) });
    hall.tell("docs");
    await nap(30);
    expect(ward.failed).not.toHaveBeenCalled();
    expect(ward.worked).not.toHaveBeenCalled();
  });

  it("counts nothing from a wait far past its limit, as when the computer slept", async () => {
    vi.useFakeTimers();
    try {
      const ward = wardOf();
      const hall = openHall(500, undefined, ward);
      const asleep: Bridge = {
        call: vi.fn(() => {
          vi.setSystemTime(Date.now() + 60_000);
          return Promise.reject(new BridgeRefusal("timeout"));
        }),
        stop: vi.fn(),
        stopped: false,
        heard: true,
        usedAt: Number.NEGATIVE_INFINITY,
      };
      hall.join("asleep#1", { plugin: "asleep", bridge: asleep, hears: new Set(["docs"]) });
      hall.tell("docs");
      await vi.advanceTimersByTimeAsync(10);
      expect(ward.failed).not.toHaveBeenCalled();
    } finally {
      vi.useRealTimers();
    }
  });

  // A delivery Tisty refused as busy was never sent, so it must not reset the count a silent one raised.
  it("does not take a busy refusal as an answer that shows the plugin works", async () => {
    const ward = wardOf();
    const hall = openHall(30, undefined, ward);
    hall.join("full#1", { plugin: "full", bridge: refusing("busy"), hears: new Set(["docs"]) });
    hall.tell("docs");
    await nap(30);
    expect(ward.worked).not.toHaveBeenCalled();
  });
});

describe("kindsOf", () => {
  it("keeps the kinds Rust lists and drops any other word", () => {
    expect([...kindsOf(["tasks", "calendar", "links", ""])]).toEqual(["tasks", "links"]);
  });

  it("hears nothing when Rust lists nothing", () => {
    expect(kindsOf(undefined).size).toBe(0);
    expect(kindsOf([]).size).toBe(0);
  });
});
