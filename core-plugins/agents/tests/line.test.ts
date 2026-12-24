import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

const bridge = vi.hoisted(() => ({ call: vi.fn(), callForYes: vi.fn() }));
vi.mock("../src/bridge", () => ({ ...bridge, Refused: class Refused extends Error {} }));

const MOST_IN_TISTY = 4;
const TAKES_MS = 50;

let line: typeof import("../src/line");
let Refused: new (code: string) => Error;
let inTisty: number;
let most: number;

const work = async (method: string) => {
  if (inTisty >= MOST_IN_TISTY) throw new Refused("busy");
  inTisty += 1;
  most = Math.max(most, inTisty);
  await new Promise((done) => setTimeout(done, TAKES_MS));
  inTisty -= 1;
  return method;
};
const refused = (code: string) => () => Promise.reject(new Refused(code));
const ended = <T>(asked: Promise<T>) =>
  asked.then(
    (said) => said,
    (why: Error) => why.message,
  );
const rest = (ms: number) => vi.advanceTimersByTimeAsync(ms);

beforeEach(async () => {
  vi.useFakeTimers();
  vi.resetModules();
  line = await import("../src/line");
  Refused = (await import("../src/bridge")).Refused as unknown as typeof Refused;
  inTisty = 0;
  most = 0;
  bridge.call.mockReset().mockImplementation(work);
  bridge.callForYes.mockReset().mockImplementation(work);
});
afterEach(() => vi.useRealTimers());

describe("the calls of a page of Agents", () => {
  it("go two at a time and in order, so none of many is refused", async () => {
    const names = Array.from({ length: 12 }, (_, at) => `read ${at}`);
    const all = Promise.all(names.map((one) => line.callInLine(one, {})));
    await rest(TAKES_MS * 6);

    expect(await all).toEqual(names);
    expect(most).toBe(2);
    expect(bridge.call.mock.calls.map(([one]) => one)).toEqual(names);
  });

  it("wait for the other page when Tisty is full, and are answered then", async () => {
    inTisty = MOST_IN_TISTY;
    const read = ended(line.callInLine("agents.get", {}));
    const yes = ended(line.askInTime("agents.setHook", {}));
    await rest(350);
    expect(bridge.call.mock.calls.length).toBeGreaterThan(1);
    inTisty = 0;
    await rest(200);

    expect(await read).toBe("agents.get");
    expect(await yes).toBe("agents.setHook");
  });

  it("ask the person at once, whatever is being read", async () => {
    for (let at = 0; at < 6; at += 1) void line.callInLine(`read ${at}`, {});
    void line.askInTime("agents.setHook", {});
    await rest(0);
    expect(bridge.callForYes).toHaveBeenCalledOnce();
    await rest(1_000);
  });

  it("say it is busy when it goes on, soon enough for what a click asked", async () => {
    bridge.call.mockImplementation(refused("busy"));
    bridge.callForYes.mockImplementation(refused("busy"));
    const said: string[] = [];
    void ended(line.askInTime("agents.setHook", {})).then((one) => said.push(`asked ${one}`));
    void ended(line.callInLine("agents.get", {})).then((one) => said.push(`read ${one}`));
    await rest(900);
    expect(said).toEqual(["asked busy"]);
    await rest(6_000);
    expect(said).toEqual(["asked busy", "read busy"]);
  });

  it("are not made again for any other refusal, and leave their place to the next", async () => {
    bridge.call
      .mockImplementationOnce(refused("denied"))
      .mockImplementationOnce(refused("agents-off"));
    const all = ["a", "b", "c", "d"].map((one) => ended(line.callInLine(one, {})));
    await rest(TAKES_MS * 2);
    expect(await Promise.all(all)).toEqual(["denied", "agents-off", "c", "d"]);
    expect(bridge.call).toHaveBeenCalledTimes(4);
  });
});
