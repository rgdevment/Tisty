import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

const LOOK = {
  theme: { bg: "#fff", ink: "#111" },
  dark: false,
  language: "es",
  hues: { teal: "#0a8" },
  urgent: "#c00",
};

type Said = {
  jsonrpc: string;
  id: number;
  method?: string;
  params?: unknown;
  result?: unknown;
  error?: { code: number; message: string };
};

const UNKNOWN = { code: -32601, message: "unknown" };
const FAILED = { code: -32603, message: "failed" };

let host: MessagePort;
let heard: Said[];
let posted: string[];
let bridge: typeof import("../src/bridge");

const greeted = (data: object, from: unknown = window.parent, ports = true) => {
  const line = new MessageChannel();
  window.dispatchEvent(
    new MessageEvent("message", {
      data,
      source: from as Window,
      ports: ports ? [line.port2] : [],
    }),
  );
  return line.port1;
};
const HELLO = { tisty: 1, kind: "hello", look: LOOK };

beforeEach(async () => {
  vi.resetModules();
  heard = [];
  posted = [];
  bridge = await import("../src/bridge");
});

afterEach(() => host?.close());

const met = async () => {
  host = greeted(HELLO);
  host.onmessage = (event) => {
    posted.push(event.data as string);
    heard.push(JSON.parse(event.data as string) as Said);
  };
  await bridge.hello();
};
const say = (message: object) => host.postMessage(JSON.stringify({ jsonrpc: "2.0", ...message }));
const answered = (id: number, result: unknown) => say({ id, result });
const refused = (id: number, message: string) => say({ id, error: { code: 1, message } });
const asked = (id: number, method: string, params: unknown) => say({ id, method, params });

describe("the hello", () => {
  it("is taken from the window that holds the frame, and no other", async () => {
    const said = vi.fn();
    void bridge.hello().then(said);

    greeted(HELLO, null).close();
    await new Promise((done) => setTimeout(done));
    expect(said).not.toHaveBeenCalled();

    await met();
    expect((await bridge.hello()).look).toEqual(LOOK);
  });

  it("is refused in another version, another kind, with no look, or with no port", async () => {
    const said = vi.fn();
    void bridge.hello().then(said);

    greeted({ ...HELLO, tisty: 2 }).close();
    greeted({ ...HELLO, kind: "bye" }).close();
    greeted({ ...HELLO, look: {} }).close();
    greeted({ ...HELLO, look: { theme: {}, dark: "yes" } }).close();
    greeted({ ...HELLO, look: null }).close();
    greeted(HELLO, window.parent, false).close();
    greeted("hello" as unknown as object).close();
    await new Promise((done) => setTimeout(done));

    expect(said).not.toHaveBeenCalled();
  });
});

describe("the window that greets it", () => {
  const other = { name: "elsewhere" } as unknown as Window;
  const real = Object.getOwnPropertyDescriptor(window, "parent");

  afterEach(() => {
    if (real) Object.defineProperty(window, "parent", real);
    else Reflect.deleteProperty(window, "parent");
  });

  const apart = () => Object.defineProperty(window, "parent", { configurable: true, value: other });

  it("takes the greeting of the window at the top, where the page holds the frame", async () => {
    apart();
    const said = vi.fn();
    void bridge.hello().then(said);

    greeted(HELLO, window.top).close();
    await vi.waitFor(() => expect(said).toHaveBeenCalledTimes(1));
  });

  it("ignores a greeting of its parent when that is not the window at the top", async () => {
    apart();
    const said = vi.fn();
    void bridge.hello().then(said);

    greeted(HELLO, other).close();
    await new Promise((done) => setTimeout(done));

    expect(said).not.toHaveBeenCalled();
  });

  it("ignores a greeting from any other window and from none", async () => {
    apart();
    const said = vi.fn();
    void bridge.hello().then(said);

    greeted(HELLO, { name: "stranger" }).close();
    greeted(HELLO, null).close();
    await new Promise((done) => setTimeout(done));

    expect(said).not.toHaveBeenCalled();
  });
});

describe("the calls it makes", () => {
  it("are JSON-RPC 2.0 text, and each gets the answer that names it", async () => {
    await met();
    const read = bridge.call("block.get", {});
    const size = bridge.call("block.resize", { height: 90 });
    await vi.waitFor(() => expect(heard).toHaveLength(2));

    expect(heard.map((one) => [one.jsonrpc, one.method, one.params])).toEqual([
      ["2.0", "block.get", {}],
      ["2.0", "block.resize", { height: 90 }],
    ]);
    answered(heard[1].id, null);
    answered(heard[0].id, { source: "flowchart TD" });
    await expect(size).resolves.toBeNull();
    await expect(read).resolves.toEqual({ source: "flowchart TD" });
  });

  it("is refused when Tisty answers with neither a result nor a reason", async () => {
    await met();
    const one = bridge.call("block.open", {});
    const another = bridge.call("block.open", {});
    await vi.waitFor(() => expect(heard).toHaveLength(2));

    say({ id: heard[0].id });
    say({ id: heard[1].id, error: "no" });

    for (const call of [one, another]) {
      await expect(call).rejects.toBeInstanceOf(bridge.Refused);
      await expect(call).rejects.toMatchObject({ code: "failed", message: "failed" });
    }
  });

  it("is refused with the code Tisty gave for no", async () => {
    await met();
    const write = bridge.call("block.update", { source: "x" });
    await vi.waitFor(() => expect(heard).toHaveLength(1));

    refused(heard[0].id, "changed");

    await expect(write).rejects.toBeInstanceOf(bridge.Refused);
    await expect(write).rejects.toMatchObject({ code: "changed", message: "changed" });
  });

  it("ignores a reply nobody waits for and what is not a message", async () => {
    await met();
    const one = bridge.call("block.open", {});
    await vi.waitFor(() => expect(heard).toHaveLength(1));

    answered(99, null);
    host.postMessage("noise");
    host.postMessage({ id: heard[0].id, result: "not text" });
    say({ id: "x", method: "ping" });
    answered(heard[0].id, null);

    await expect(one).resolves.toBeNull();
    expect(heard).toHaveLength(1);
  });
});

describe("the time a call waits", () => {
  it("is Tisty's turn and its time to do it, and a late answer changes nothing", async () => {
    await met();
    const read = bridge.call("block.get", {});
    await vi.waitFor(() => expect(heard).toHaveLength(1));

    const gaveUp = vi.fn();
    void read.catch(gaveUp);
    const late = expect(read).rejects.toMatchObject({ code: "timeout" });
    await vi.advanceTimersByTimeAsync(30_000);
    expect(gaveUp).not.toHaveBeenCalled();
    vi.advanceTimersByTime(5_000);
    await late;

    answered(heard[0].id, { source: "late" });
    await new Promise((done) => setTimeout(done));
  });

  it("does not run out for a file, which waits on the person in Tisty's dialog", async () => {
    await met();
    const save = bridge.call("ui.save", { name: "Flow", kind: "svg", text: "<svg/>" });
    await vi.waitFor(() => expect(heard).toHaveLength(1));

    vi.advanceTimersByTime(60 * 60 * 1_000);
    answered(heard[0].id, { answer: "done" });

    await expect(save).resolves.toEqual({ answer: "done" });
    expect(heard[0].method).toBe("ui.save");
    expect(heard[0].params).toEqual({ name: "Flow", kind: "svg", text: "<svg/>" });
  });
});

describe("what Tisty asks of the page", () => {
  it("answers that it lives, and hands on each new look until told to stop", async () => {
    await met();
    const worn = vi.fn();
    const stop = bridge.onLook(worn);
    const dark = { ...LOOK, dark: true };

    asked(7, "ping", {});
    asked(8, "look.changed", dark);
    await vi.waitFor(() => expect(heard).toHaveLength(2));
    expect(heard.map((one) => [one.id, one.result])).toEqual([
      [7, null],
      [8, null],
    ]);
    expect(worn).toHaveBeenCalledExactlyOnceWith(dark);

    stop();
    asked(9, "look.changed", LOOK);
    await vi.waitFor(() => expect(heard).toHaveLength(3));
    expect(worn).toHaveBeenCalledTimes(1);
  });

  it("answers unknown to a look that is not one, and to a method it does not serve", async () => {
    await met();
    const worn = vi.fn();
    bridge.onLook(worn);

    asked(1, "look.changed", { dark: true });
    asked(2, "other", {});
    asked(3, "block.draw", { source: "flowchart TD", dark: false });
    await vi.waitFor(() => expect(heard).toHaveLength(3));

    expect(heard.map((one) => one.error)).toEqual([UNKNOWN, UNKNOWN, UNKNOWN]);
    expect(worn).not.toHaveBeenCalled();
  });

  it("answers a picture with what the page draws for what was asked", async () => {
    await met();
    const how = vi.fn(async () => ({ svg: "<svg/>" }));
    bridge.draws(how);
    const wanted = { source: "flowchart TD", dark: true, width: 600, language: "mermaid" };

    asked(1, "block.draw", wanted);
    await vi.waitFor(() => expect(heard).toHaveLength(1));

    expect(heard[0].result).toEqual({ svg: "<svg/>" });
    expect(how).toHaveBeenCalledExactlyOnceWith(wanted);
  });

  it("answers unknown to a picture without words or a look, and failed to one it cannot draw", async () => {
    await met();
    const how = vi.fn(async () => {
      throw new Error("unreadable");
    });
    bridge.draws(how);

    asked(1, "block.draw", { source: 3, dark: false });
    asked(2, "block.draw", { source: "x" });
    asked(3, "block.draw", { source: "x", dark: false });
    await vi.waitFor(() => expect(heard).toHaveLength(3));

    const byId = [...heard].sort((one, other) => one.id - other.id);
    expect(byId.map((one) => one.error)).toEqual([UNKNOWN, UNKNOWN, FAILED]);
    expect(how).toHaveBeenCalledTimes(1);
  });

  it("hands on what the person decided on a proposal, once something listens", async () => {
    await met();
    const said = { accepted: false, source: "flowchart TD" };

    asked(1, "block.decided", said);
    await vi.waitFor(() => expect(heard).toHaveLength(1));
    const decided = vi.fn();
    bridge.onDecided(decided);
    asked(2, "block.decided", said);
    asked(3, "block.decided", { accepted: "no", source: "x" });
    asked(4, "block.decided", { accepted: true });
    await vi.waitFor(() => expect(heard).toHaveLength(4));

    const byId = [...heard].sort((one, other) => one.id - other.id);
    expect(byId.map((one) => one.error)).toEqual([UNKNOWN, undefined, UNKNOWN, UNKNOWN]);
    expect(decided).toHaveBeenCalledExactlyOnceWith(said);
  });
});

describe("the words being written in the block's place", () => {
  it("are handed on as Tisty tells them, and answered as heard", async () => {
    await met();
    const rewritten = vi.fn();
    bridge.onChanged(rewritten);

    asked(1, "block.changed", { source: "flowchart TD\n  A --> B" });
    asked(2, "block.changed", { source: "" });
    await vi.waitFor(() => expect(heard).toHaveLength(2));

    expect(heard.map((one) => [one.id, one.result])).toEqual([
      [1, null],
      [2, null],
    ]);
    expect(rewritten.mock.calls).toEqual([["flowchart TD\n  A --> B"], [""]]);
  });

  it("are refused when they are not words, and with nobody to hear them", async () => {
    await met();
    asked(1, "block.changed", { source: "x" });
    await vi.waitFor(() => expect(heard).toHaveLength(1));
    expect(heard[0].error).toEqual(UNKNOWN);

    const rewritten = vi.fn();
    bridge.onChanged(rewritten);
    asked(2, "block.changed", { source: 3 });
    asked(3, "block.changed", null);
    asked(4, "block.changed", {});
    await vi.waitFor(() => expect(heard).toHaveLength(4));

    expect(heard.slice(1).map((one) => one.error)).toEqual([UNKNOWN, UNKNOWN, UNKNOWN]);
    expect(rewritten).not.toHaveBeenCalled();
  });

  it("go to the last one that listens", async () => {
    await met();
    const first = vi.fn();
    const last = vi.fn();
    bridge.onChanged(first);
    bridge.onChanged(last);

    asked(1, "block.changed", { source: "x" });
    await vi.waitFor(() => expect(heard).toHaveLength(1));

    expect(first).not.toHaveBeenCalled();
    expect(last).toHaveBeenCalledExactlyOnceWith("x");
  });
});

describe("the buttons of Tisty's header", () => {
  it("are handed on with where they stand, and answered with what the page answers", async () => {
    await met();
    const hear = vi.fn(async () => ({ back: true }));
    bridge.onCommand(hear);

    asked(1, "command.run", { command: "export", left: 12 });
    await vi.waitFor(() => expect(heard).toHaveLength(1));

    expect(hear).toHaveBeenCalledExactlyOnceWith({ command: "export", left: 12 });
    expect(heard[0]).toMatchObject({ id: 1, result: { back: true } });
  });

  it("are answered unknown with nobody to hear them", async () => {
    await met();

    asked(1, "command.run", { command: "save" });
    await vi.waitFor(() => expect(heard).toHaveLength(1));

    expect(heard[0].error).toEqual(UNKNOWN);
  });

  it("are answered unknown without a command, and failed when the page cannot do it", async () => {
    await met();
    const hear = vi.fn(() => Promise.reject(new Error("no")));
    bridge.onCommand(hear);

    asked(1, "command.run", {});
    asked(2, "command.run", { command: 3 });
    asked(3, "command.run", null);
    asked(4, "command.run", { command: "save" });
    await vi.waitFor(() => expect(heard).toHaveLength(4));

    const byId = [...heard].sort((one, other) => one.id - other.id);
    expect(byId.map((one) => one.error)).toEqual([UNKNOWN, UNKNOWN, UNKNOWN, FAILED]);
    expect(hear).toHaveBeenCalledTimes(1);
  });
});

describe("the largest message", () => {
  const LARGEST = 1_000_000;
  const lengthOf = (message: object) => JSON.stringify({ jsonrpc: "2.0", ...message }).length;

  it("goes at the cap, and is answered failed one character past it", async () => {
    await met();
    bridge.draws(async (wanted) => ({ svg: "x".repeat(wanted.width) }));
    const room = LARGEST - lengthOf({ id: 1, result: { svg: "" } });
    const wanted = { source: "flowchart TD", dark: false, language: "mermaid" };

    asked(1, "block.draw", { ...wanted, width: room + 1 });
    asked(2, "block.draw", { ...wanted, width: room });
    await vi.waitFor(() => expect(heard).toHaveLength(2));

    const byId = [...heard].sort((one, other) => one.id - other.id);
    expect(byId[0].error).toEqual(FAILED);
    expect(byId[0]).not.toHaveProperty("result");
    expect(posted.find((one) => one.length > 1_000)).toHaveLength(LARGEST);
  });

  const args = (size: number) => ({ kind: "svg" as const, text: "x".repeat(size) });
  const room = () => LARGEST - lengthOf({ id: 1, method: "ui.save", params: args(0) });

  it("refuses at once a call that passes it, and posts nothing", async () => {
    await met();

    await expect(bridge.call("ui.save", args(room() + 1))).rejects.toMatchObject({
      code: "too-big",
    });
    await new Promise((done) => setTimeout(done));

    expect(heard).toHaveLength(0);
  });

  it("sends a call that is right at the cap", async () => {
    await met();

    const save = bridge.call("ui.save", args(room()));
    await vi.waitFor(() => expect(heard).toHaveLength(1));
    answered(heard[0].id, { answer: "done" });

    expect(posted[0]).toHaveLength(LARGEST);
    await expect(save).resolves.toEqual({ answer: "done" });
  });
});
