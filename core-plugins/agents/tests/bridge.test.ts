import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { look } from "./made";

const HELLO = { tisty: 1, kind: "hello", look: look({ language: "es" }) };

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

const greeted = (data: object, from: unknown = window.parent, ported = true) => {
  const line = new MessageChannel();
  window.dispatchEvent(
    new MessageEvent("message", {
      data,
      source: from as Window,
      ports: ported ? [line.port2] : [],
    }),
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
const asked = async (many = 1) => {
  await vi.waitFor(() => expect(said).toHaveLength(many));
  return said[many - 1];
};

beforeEach(async () => {
  vi.useRealTimers();
  vi.resetModules();
  said = [];
  bridge = await import("../src/bridge");
});

afterEach(() => {
  vi.useRealTimers();
  host?.close();
  host = undefined;
});

describe("the line of Agents to Tisty", () => {
  it("takes only the hello of its parent, with the right version, a port and a look", async () => {
    const come = vi.fn();
    void bridge.hello().then(come);

    greeted(HELLO, null).close();
    greeted({ ...HELLO, tisty: 2 }).close();
    greeted({ ...HELLO, kind: "bye" }).close();
    greeted({ ...HELLO, look: { language: "es" } }).close();
    greeted(HELLO, window.parent, false).close();
    await new Promise((done) => setTimeout(done, 20));
    expect(come).not.toHaveBeenCalled();

    await met();
    expect((await bridge.hello()).look.language).toBe("es");
  });

  it("gives each call the answer that carries its number", async () => {
    const port = await met();
    const first = bridge.call("agents.check", {});
    const second = bridge.call("agents.list", {});
    await asked(2);
    expect(said[0]).toMatchObject({ jsonrpc: "2.0", method: "agents.check", params: {} });

    port.postMessage("{");
    tell(port, { id: 99, result: "nobody" });
    tell(port, { id: said[1].id, result: "rows" });
    tell(port, { id: said[0].id, result: "state" });
    expect(await first).toBe("state");
    expect(await second).toBe("rows");
  });

  it("gives Tisty its turn and its time before giving up on a call, and waits for a yes as long as it takes", async () => {
    const port = await met();
    vi.useFakeTimers();
    const settled = vi.fn();
    const slow = vi.fn();
    const reading = bridge.call("agents.check", {});
    void reading.catch(slow);
    const lost = expect(reading).rejects.toThrow("timeout");
    const yes = bridge.callForYes("agents.addLead", {});
    void yes.then(settled, settled);
    await vi.advanceTimersByTimeAsync(34_999);
    expect(slow).not.toHaveBeenCalled();
    await vi.advanceTimersByTimeAsync(1);
    await lost;
    await vi.advanceTimersByTimeAsync(3_600_000);
    expect(settled).not.toHaveBeenCalled();

    vi.useRealTimers();
    await asked(2);
    tell(port, { id: said[1].id, result: "done" });
    expect(await yes).toBe("done");
  });

  it("carries the code of a refusal and Tisty's own sentence when sent", async () => {
    const port = await met();
    const refused = async (error: object | undefined) => {
      const answer = bridge.call("agents.check", {}).catch((why: unknown) => why);
      const { id } = await asked(said.length + 1);
      tell(port, { id, error });
      return (await answer) as InstanceType<typeof bridge.Refused>;
    };
    const plain = await refused({ code: 1, message: "locked" });
    expect(plain).toBeInstanceOf(bridge.Refused);
    expect([plain.message, plain.said]).toEqual(["locked", null]);
    const told = await refused({ code: 1, message: "agents-off", data: { said: "Turn it on" } });
    expect([told.message, told.said]).toEqual(["agents-off", "Turn it on"]);
    expect((await refused(undefined)).message).toBe("failed");
  });

  it("answers ping, and unknown for a method nobody hears", async () => {
    const port = await met();
    const looked = vi.fn();
    bridge.hear("look.changed", looked);
    bridge.hear("card.changed", () => {
      throw new Error("broken");
    });
    tell(port, { id: 1, method: "ping", params: {} });
    tell(port, { id: 2, method: "look.changed", params: { dark: true } });
    tell(port, { id: 3, method: "command.run", params: {} });
    tell(port, { id: 4, method: "card.changed", params: {} });
    await asked(4);

    expect(looked).toHaveBeenCalledWith({ dark: true });
    expect(Object.fromEntries(said.map(({ id, error }) => [id, error?.message]))).toEqual({
      1: undefined,
      2: undefined,
      3: "unknown",
      4: "failed",
    });
  });
});
