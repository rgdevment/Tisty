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

type Said = { kind: string; id: number; method: string; args: string };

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
  host.onmessage = (event) => heard.push(event.data as Said);
  await bridge.hello();
};
const answered = (id: number, ok: boolean, value?: unknown) =>
  host.postMessage({ kind: "reply", id, ok, value: ok ? JSON.stringify(value) : undefined });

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

  it("gives each call the answer that names it", async () => {
    await met();
    const network = bridge.call("links.network", { near: "task-1" });
    const card = bridge.call("links.card", { id: "task-2" });
    await vi.waitFor(() => expect(heard).toHaveLength(2));

    expect(heard.map((one) => [one.method, JSON.parse(one.args)])).toEqual([
      ["links.network", { near: "task-1" }],
      ["links.card", { id: "task-2" }],
    ]);
    answered(heard[1].id, false);
    answered(heard[0].id, true, { nodes: [], edges: [] });
    await expect(card).rejects.toThrow("refused");
    await expect(network).resolves.toEqual({ nodes: [], edges: [] });
  });

  it("says a refusal in the words Tisty gave, and in its own when it gave none", async () => {
    await met();
    const asked = [bridge.call("links.card", { id: "a" }), bridge.call("links.card", { id: "b" })];
    const caught = Promise.all(asked.map((one) => one.catch((e: unknown) => e)));
    await vi.waitFor(() => expect(heard).toHaveLength(2));
    const said = "Your computers do not run the same version of Tisty.";
    host.postMessage({ kind: "reply", id: heard[0].id, ok: false, error: "behind", said });
    host.postMessage({ kind: "reply", id: heard[1].id, ok: false, error: "failed" });

    const [told, untold] = await caught;
    expect(told).toMatchObject({ code: "behind", said });
    expect(saidPlainly(told)).toBe(said);
    for (const one of [untold, new Error("timeout"), null, "failed"])
      expect(saidPlainly(one)).toBe(t("brainstyFailed"));
  });

  it("asks again while Tisty is busy, and hands on the answer it gets then", async () => {
    await met();
    const card = bridge.call("links.card", { id: "a" });
    await vi.waitFor(() => expect(heard).toHaveLength(1));
    host.postMessage({ kind: "reply", id: heard[0].id, ok: false, error: "busy" });
    await vi.waitFor(() => expect(heard).toHaveLength(2));

    expect(heard[1]).toMatchObject({ method: "links.card", args: heard[0].args });
    answered(heard[1].id, true, null);
    await expect(card).resolves.toBeNull();
  });

  it("gives up on a Tisty that stays busy", async () => {
    vi.useFakeTimers({ toFake: ["setTimeout", "clearTimeout"] });
    try {
      host = greeted(HELLO);
      host.onmessage = ({ data }) => {
        heard.push(data as Said);
        host.postMessage({ kind: "reply", id: (data as Said).id, ok: false, error: "busy" });
      };
      const refused = bridge.call("links.card", { id: "a" }).catch((why: unknown) => why);
      let why: unknown;
      void refused.then((said) => {
        why = said;
      });
      while (!why) {
        await new Promise((done) => setImmediate(done));
        vi.advanceTimersByTime(200);
      }
      expect(why).toMatchObject({ code: "busy" });
      expect(heard).toHaveLength(31);
    } finally {
      vi.useRealTimers();
    }
  });

  it("answers that it lives, and hands on each new look until told to stop", async () => {
    await met();
    const worn = vi.fn();
    const stop = bridge.onLook(worn);
    const dark = { ...LOOK, dark: true };

    host.postMessage({ kind: "call", id: 7, method: "ping", args: "null" });
    host.postMessage({ kind: "call", id: 8, method: "look", args: JSON.stringify(dark) });
    host.postMessage({ kind: "call", id: 9, method: "other", args: "null" });
    await vi.waitFor(() => expect(heard).toHaveLength(3));
    expect(heard.map((one) => [one.id, (one as unknown as { ok: boolean }).ok])).toEqual([
      [7, true],
      [8, true],
      [9, false],
    ]);
    expect(worn).toHaveBeenCalledExactlyOnceWith(dark);

    stop();
    host.postMessage({ kind: "call", id: 10, method: "look", args: JSON.stringify(LOOK) });
    await vi.waitFor(() => expect(heard).toHaveLength(4));
    expect(worn).toHaveBeenCalledTimes(1);
  });

  it("asks the window for its hands without failing when it refuses", async () => {
    await met();
    const opened = bridge.ask("ui.open", { doc: "doc-1" });
    await vi.waitFor(() => expect(heard).toHaveLength(1));
    answered(heard[0].id, false);
    await expect(opened).resolves.toBeUndefined();
  });
});
