import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

const LOOK = { theme: { ink: "#111" }, urgent: "#c00", dark: false, language: "es" };
const HELLO = { tisty: 1, kind: "hello", look: LOOK };

type Said = {
  jsonrpc: string;
  id: number;
  method: string;
  params?: unknown;
  result?: unknown;
  error?: { code: number; message: string; data?: unknown };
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

describe("the line of Ideas to Tisty", () => {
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

  it("asks for one more idea, and gives back the sheet it is on", async () => {
    const port = await met();
    const page = bridge.addEntry({ type: "ideas", text: "Llovió", title: "Ideas" });
    const asked = await heardOne();
    expect(asked).toMatchObject({ jsonrpc: "2.0", method: "docs.addEntry" });
    expect(asked.params).toEqual({ type: "ideas", text: "Llovió", title: "Ideas" });

    tell(port, { id: asked.id, result: { id: "page" } });
    expect(await page).toEqual({ id: "page" });
  });

  it("says why Tisty refused, and that a refusal with no reason failed", async () => {
    const port = await met();
    const locked = bridge.addEntry({ type: "ideas", text: "a" });
    tell(port, { id: (await heardOne()).id, error: { code: 1, message: "locked" } });
    await expect(locked).rejects.toThrow("locked");

    said = [];
    const broken = bridge.addEntry({ type: "ideas", text: "b" });
    port.postMessage("{");
    tell(port, { id: (await heardOne()).id });
    await expect(broken).rejects.toThrow("failed");
  });

  it("tells a permission the person has not given from a thing out of reach", async () => {
    const port = await met();
    const refused = async (data?: object) => {
      said = [];
      const why = bridge.call("tasks.get", { id: "t" }).catch((one: unknown) => one);
      tell(port, { id: (await heardOne()).id, error: { code: 1, message: "denied", data } });
      return why;
    };
    expect(await refused({ lacks: { permission: "tasks.read" } })).toMatchObject({ lacks: true });
    expect(await refused()).toMatchObject({ message: "denied", lacks: false });
  });

  it("gives up on a call that nobody answers", async () => {
    await met();
    vi.useFakeTimers();
    const lost = expect(bridge.addEntry({ type: "ideas", text: "a" })).rejects.toThrow("timeout");
    await vi.advanceTimersByTimeAsync(10_000);
    await lost;
  });

  it("asks to open a page without minding a refusal", async () => {
    const port = await met();
    port.onmessage = ({ data }) => {
      said.push(JSON.parse(data as string) as Said);
      tell(port, { id: said.at(-1)?.id, error: { code: 1, message: "denied" } });
    };
    await expect(bridge.open({ doc: "page" })).resolves.toBeUndefined();
    expect(said.map(({ method }) => method)).toEqual(["ui.open"]);
  });

  it("says why what was captured was not kept, and only null when it was", async () => {
    const port = await met();
    bridge.hear("capture.keep", async ({ text }) => {
      if (text === "a") return null;
      throw new bridge.Unkept("The sheet is locked");
    });
    tell(port, { id: 1, method: "capture.keep", params: { mode: "idea", text: "a" } });
    tell(port, { id: 2, method: "capture.keep", params: { mode: "idea", text: "b" } });
    await vi.waitFor(() => expect(said).toHaveLength(2));
    expect(said.find(({ id }) => id === 1)).toEqual({ jsonrpc: "2.0", id: 1, result: null });
    expect(said.find(({ id }) => id === 2)?.error).toEqual({
      code: 10,
      message: "unfit",
      data: { reason: "The sheet is locked" },
    });
  });

  it("answers what Tisty asks, and refuses what it does not know", async () => {
    const port = await met();
    const looked = vi.fn();
    bridge.hear("look.changed", looked);
    tell(port, { id: 1, method: "ping", params: {} });
    tell(port, { id: 2, method: "look.changed", params: LOOK });
    tell(port, { id: 3, method: "command.run", params: {} });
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
