import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

const LOOK = { theme: { ink: "#111" }, urgent: "#c00", dark: false, language: "es" };
const HELLO = { tisty: 1, kind: "hello", look: LOOK };

type Said = {
  kind: string;
  id: number;
  method: string;
  args: string;
  ok?: boolean;
  value?: string;
};

let host: MessagePort | undefined;
let said: Said[];
let bridge: typeof import("../src/bridge");

const greeted = (data: object, from: unknown = window.parent) => {
  const line = new MessageChannel();
  window.dispatchEvent(
    new MessageEvent("message", { data, source: from as Window, ports: [line.port2] }),
  );
  return line.port1;
};
const met = async () => {
  const port = greeted(HELLO);
  port.onmessage = ({ data }) => said.push(data as Said);
  host = port;
  await bridge.hello();
  return port;
};
const heardOne = async () => {
  await vi.waitFor(() => expect(said).toHaveLength(1));
  return said[0];
};

beforeEach(async () => {
  vi.resetModules();
  said = [];
  bridge = await import("../src/bridge");
});

afterEach(() => {
  vi.useRealTimers();
  host?.close();
  host = undefined;
});

describe("the diary's line to Tisty", () => {
  it("takes the hello of the window that holds it, and no other", async () => {
    const come = vi.fn();
    void bridge.hello().then(come);

    greeted(HELLO, null).close();
    greeted({ ...HELLO, tisty: 2 }).close();
    greeted({ ...HELLO, kind: "bye" }).close();
    await new Promise((done) => setTimeout(done));
    expect(come).not.toHaveBeenCalled();

    await met();
    expect((await bridge.hello()).look.language).toBe("es");
  });

  it("asks for an entry of the diary, and gives back the page it is on", async () => {
    const port = await met();
    const page = bridge.addEntry({ type: "diary", text: "Llovió", note: true });
    const asked = await heardOne();
    expect(asked).toMatchObject({ kind: "call", method: "docs.addEntry" });
    expect(JSON.parse(asked.args)).toEqual({ type: "diary", text: "Llovió", note: true });

    port.postMessage({ kind: "reply", id: asked.id, ok: true, value: '{"id":"page"}' });
    expect(await page).toEqual({ id: "page" });
  });

  it("says why Tisty refused, and that an answer it cannot read is none", async () => {
    const port = await met();
    const locked = bridge.addEntry({ type: "diary", text: "a" });
    port.postMessage({ kind: "reply", id: (await heardOne()).id, ok: false, error: "locked" });
    await expect(locked).rejects.toThrow("locked");

    said = [];
    const broken = bridge.addEntry({ type: "diary", text: "b" });
    port.postMessage({ kind: "reply", id: (await heardOne()).id, ok: true, value: "{" });
    await expect(broken).rejects.toThrow("unreadable");
  });

  it("gives up on a call that nobody answers", async () => {
    await met();
    vi.useFakeTimers();
    const lost = expect(bridge.addEntry({ type: "diary", text: "a" })).rejects.toThrow("timeout");
    await vi.advanceTimersByTimeAsync(10_000);
    await lost;
  });

  it("asks for its height and to open a page without minding a refusal", async () => {
    const port = await met();
    port.onmessage = ({ data }) => {
      said.push(data as Said);
      port.postMessage({ kind: "reply", id: (data as Said).id, ok: false, error: "denied" });
    };
    await expect(bridge.resize({ height: 44 })).resolves.toBeUndefined();
    await expect(bridge.open({ doc: "page" })).resolves.toBeUndefined();
    expect(said.map(({ method }) => method)).toEqual(["sheet.resize", "ui.open"]);
  });

  it("answers what Tisty asks, and refuses what it does not know", async () => {
    const port = await met();
    const looked = vi.fn();
    bridge.hear("look", looked);
    port.postMessage({ kind: "call", id: 1, method: "ping", args: "null" });
    port.postMessage({ kind: "call", id: 2, method: "look", args: JSON.stringify(LOOK) });
    port.postMessage({ kind: "call", id: 3, method: "command", args: "{}" });
    await vi.waitFor(() => expect(said).toHaveLength(3));

    expect(looked).toHaveBeenCalledWith(LOOK);
    expect(Object.fromEntries(said.map(({ id, ok }) => [id, ok]))).toEqual({
      1: true,
      2: true,
      3: false,
    });
  });
});
