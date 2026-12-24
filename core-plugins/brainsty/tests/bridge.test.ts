import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { t } from "../src/locales";
import { saidPlainly } from "../src/refusal";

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
  error?: { code: number; message: string; data?: unknown };
};

let host: MessagePort;
let heard: Said[];
let bridge: typeof import("../src/bridge");

const greeted = (data: object, from: unknown = window.parent) => {
  const line = new MessageChannel();
  window.dispatchEvent(
    new MessageEvent("message", { data, source: from as Window, ports: [line.port2] }),
  );
  return line.port1;
};
const HELLO = { tisty: 1, kind: "hello", look: LOOK, near: "task-1" };

beforeEach(async () => {
  vi.resetModules();
  heard = [];
  bridge = await import("../src/bridge");
});

afterEach(() => host?.close());

const met = async () => {
  host = greeted(HELLO);
  host.onmessage = (event) => heard.push(JSON.parse(event.data));
  await bridge.hello();
};
const say = (message: object) => host.postMessage(JSON.stringify({ jsonrpc: "2.0", ...message }));
const answered = (id: number, result: unknown) => say({ id, result });
const refused = (id: number, message: string) => say({ id, error: { code: 1, message } });

describe("the line to Tisty", () => {
  it("takes the hello of the window that holds the frame, and no other", async () => {
    const said = vi.fn();
    void bridge.hello().then(said);

    greeted(HELLO, null).close();
    greeted({ ...HELLO, tisty: 2 }).close();
    greeted({ ...HELLO, look: {} }).close();
    await new Promise((done) => setTimeout(done));
    expect(said).not.toHaveBeenCalled();

    await met();
    expect((await bridge.hello()).near).toBe("task-1");
  });

  it("says a refusal in the words Tisty gave, and in its own when it gave none", async () => {
    await met();
    const asked = ["a", "b"].map((id) => bridge.call("links.getCard", { id }));
    const caught = Promise.all(asked.map((one) => one.catch((e: unknown) => e)));
    await vi.waitFor(() => expect(heard).toHaveLength(2));
    const said = "Your computers do not run the same version of Tisty.";
    say({ id: heard[0].id, error: { code: 13, message: "behind", data: { said } } });
    refused(heard[1].id, "failed");

    const [told, untold] = await caught;
    expect(told).toMatchObject({ message: "behind", said });
    expect(saidPlainly(told)).toBe(said);
    for (const one of [untold, new Error("timeout"), null, "failed"])
      expect(saidPlainly(one)).toBe(t("brainstyFailed"));
  });

  it("gives each call the answer that names it", async () => {
    await met();
    const network = bridge.call("links.getNetwork", { near: "task-1" });
    const card = bridge.call("links.getCard", { id: "task-2" });
    await vi.waitFor(() => expect(heard).toHaveLength(2));

    expect(heard.map((one) => [one.jsonrpc, one.method, one.params])).toEqual([
      ["2.0", "links.getNetwork", { near: "task-1" }],
      ["2.0", "links.getCard", { id: "task-2" }],
    ]);
    refused(heard[1].id, "denied");
    answered(heard[0].id, { nodes: [], edges: [] });
    await expect(card).rejects.toThrow("denied");
    await expect(network).resolves.toEqual({ nodes: [], edges: [] });
  });

  it("asks again while Tisty is busy, and hands on the answer it gets then", async () => {
    await met();
    const card = bridge.call("links.getCard", { id: "a" });
    await vi.waitFor(() => expect(heard).toHaveLength(1));
    refused(heard[0].id, "busy");
    await vi.waitFor(() => expect(heard).toHaveLength(2));

    expect(heard[1]).toMatchObject({ method: "links.getCard", params: heard[0].params });
    answered(heard[1].id, null);
    await expect(card).resolves.toBeNull();
  });

  it("gives up on a Tisty that stays busy", async () => {
    vi.useFakeTimers({ toFake: ["setTimeout", "clearTimeout"] });
    try {
      host = greeted(HELLO);
      host.onmessage = ({ data }) => {
        const said: Said = JSON.parse(data);
        heard.push(said);
        refused(said.id, "busy");
      };
      const last = bridge.call("links.getCard", { id: "a" }).catch((why: unknown) => why);
      let why: unknown;
      void last.then((said) => {
        why = said;
      });
      while (!why) {
        await new Promise((done) => setImmediate(done));
        vi.advanceTimersByTime(200);
      }
      expect(why).toEqual(new Error("busy"));
      expect(heard).toHaveLength(31);
    } finally {
      vi.useRealTimers();
    }
  });

  it("gives Tisty its turn and its time before giving up, and never gives up on what it writes", async () => {
    await met();
    vi.useFakeTimers({ toFake: ["setTimeout", "clearTimeout"] });
    try {
      const gaveUp = vi.fn();
      const read = bridge.call("links.getCard", { id: "a" });
      void read.catch(gaveUp);
      const lost = expect(read).rejects.toThrow("timeout");
      const kept = bridge.call("store.set", { key: "a", value: 1 });
      await new Promise((done) => setImmediate(done));
      await vi.advanceTimersByTimeAsync(34_999);
      expect(gaveUp).not.toHaveBeenCalled();
      await vi.advanceTimersByTimeAsync(1);
      await lost;
      await vi.advanceTimersByTimeAsync(600_000);
      vi.useRealTimers();
      await vi.waitFor(() => expect(heard).toHaveLength(2));
      answered(heard[1].id, null);
      await expect(kept).resolves.toBeNull();
    } finally {
      vi.useRealTimers();
    }
  });

  it("answers that it lives, and hands on each new look until told to stop", async () => {
    await met();
    const worn = vi.fn();
    const stop = bridge.onLook(worn);
    const dark = { ...LOOK, dark: true };

    say({ id: 7, method: "ping", params: {} });
    say({ id: 8, method: "look.changed", params: dark });
    say({ id: 9, method: "other", params: {} });
    await vi.waitFor(() => expect(heard).toHaveLength(3));
    expect(heard).toEqual([
      { jsonrpc: "2.0", id: 7, result: null },
      { jsonrpc: "2.0", id: 8, result: null },
      { jsonrpc: "2.0", id: 9, error: { code: -32601, message: "unknown" } },
    ]);
    expect(worn).toHaveBeenCalledExactlyOnceWith(dark);

    stop();
    say({ id: 10, method: "look.changed", params: LOOK });
    await vi.waitFor(() => expect(heard).toHaveLength(4));
    expect(worn).toHaveBeenCalledTimes(1);
  });

  it("refuses a look that is none, and hears on after a message it cannot read", async () => {
    await met();
    const worn = vi.fn();
    bridge.onLook(worn);

    host.postMessage("{nope");
    say({ id: 1, method: "look.changed", params: { dark: true } });
    say({ id: 2, method: "ping", params: {} });
    await vi.waitFor(() => expect(heard).toHaveLength(2));
    expect(heard.map((one) => [one.id, "error" in one])).toEqual([
      [1, true],
      [2, false],
    ]);
    expect(worn).not.toHaveBeenCalled();
  });

  it("asks the window for its hands without failing when it refuses", async () => {
    await met();
    const opened = bridge.ask("ui.open", { kind: "doc", id: "doc-1" });
    await vi.waitFor(() => expect(heard).toHaveLength(1));
    refused(heard[0].id, "denied");
    await expect(opened).resolves.toBeUndefined();
  });

  it("says a file was not opened when Tisty refuses, and nothing when it opened", async () => {
    await met();
    const shut = bridge.open({ kind: "file", id: "attachments/map.png" });
    const shown = bridge.open({ kind: "file", id: "attachments/map.png", inFolder: true });
    await vi.waitFor(() => expect(heard).toHaveLength(2));
    expect(heard.map((one) => one.method)).toEqual(["ui.open", "ui.open"]);
    refused(heard[0].id, "denied");
    answered(heard[1].id, null);
    await expect(shut).rejects.toThrow("denied");
    await expect(shown).resolves.toBeUndefined();
  });
});
