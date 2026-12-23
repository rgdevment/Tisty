import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

const LOOK = { theme: { ink: "#111" }, urgent: "#c00", dark: false, language: "es" };
const HELLO = { tisty: 1, kind: "hello", look: LOOK };

type Said = {
  jsonrpc: string;
  id: number;
  method: string;
  params?: unknown;
  result?: unknown;
  error?: { code: number; message: string };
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
  port.onmessage = ({ data }) => said.push(JSON.parse(data as string) as Said);
  host = port;
  await bridge.hello();
  return port;
};
const tell = (port: MessagePort, message: object) =>
  port.postMessage(JSON.stringify({ jsonrpc: "2.0", ...message }));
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
    expect(asked).toMatchObject({ jsonrpc: "2.0", method: "docs.addEntry" });
    expect(asked.params).toEqual({ type: "diary", text: "Llovió", note: true });

    tell(port, { id: asked.id, result: { id: "page" } });
    expect(await page).toEqual({ id: "page" });
  });

  it("says why Tisty refused, and that a refusal with no reason failed", async () => {
    const port = await met();
    const locked = bridge.addEntry({ type: "diary", text: "a" });
    tell(port, { id: (await heardOne()).id, error: { code: 1, message: "locked" } });
    await expect(locked).rejects.toThrow("locked");

    said = [];
    const broken = bridge.addEntry({ type: "diary", text: "b" });
    port.postMessage("{");
    tell(port, { id: (await heardOne()).id });
    await expect(broken).rejects.toThrow("failed");
  });

  it("refuses what is too long for Tisty to read, without sending it", async () => {
    await met();
    const long = bridge.addEntry({ type: "diary", text: "a".repeat(1_000_000) });
    await expect(long).rejects.toThrow("too-big");
    expect(said).toEqual([]);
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
      said.push(JSON.parse(data as string) as Said);
      tell(port, { id: said.at(-1)?.id, error: { code: 1, message: "denied" } });
    };
    await expect(bridge.resize({ height: 44 })).resolves.toBeUndefined();
    await expect(bridge.open({ doc: "page" })).resolves.toBeUndefined();
    expect(said.map(({ method }) => method)).toEqual(["sheet.resize", "ui.open"]);
  });

  it("answers what Tisty asks, and refuses what it does not know", async () => {
    const port = await met();
    const looked = vi.fn();
    bridge.hear("look", looked);
    tell(port, { id: 1, method: "ping", params: {} });
    tell(port, { id: 2, method: "look", params: LOOK });
    tell(port, { id: 3, method: "command", params: {} });
    bridge.hear("sheet.changed", () => {
      throw new Error("broken");
    });
    tell(port, { id: 4, method: "sheet.changed", params: {} });
    await vi.waitFor(() => expect(said).toHaveLength(4));

    expect(looked).toHaveBeenCalledWith(LOOK);
    expect(Object.fromEntries(said.map(({ id, error }) => [id, error?.message]))).toEqual({
      1: undefined,
      2: undefined,
      3: "unknown",
      4: "failed",
    });
  });
});
