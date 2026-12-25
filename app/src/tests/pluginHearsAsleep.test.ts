import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

const told = vi.hoisted(() => new Map<string, (said: { payload?: unknown }) => void>());

vi.mock("../api/events", () => ({
  onTold: vi.fn(async (word: string, then: (said: { payload?: unknown }) => void) => {
    told.set(word, then);
    return () => {
      told.delete(word);
    };
  }),
}));
vi.mock("../api/plugins", () => ({
  pluginsHear: vi.fn(async () => undefined),
  pluginWorked: vi.fn(async () => undefined),
  pluginFailed: vi.fn(async () => "again"),
  pluginsOpen: vi.fn(async () => []),
}));
vi.mock("../featureFlags", async (real) => ({
  ...(await real<typeof import("../featureFlags")>()),
  PLUGINS: true,
}));

import { pluginFailed, pluginsHear, pluginWorked } from "../api/plugins";
import { type Bridge, BridgeRefusal } from "../plugins/bridge";
import { EVENT_TIMEOUT_MS } from "../plugins/events";
import { hearsFor, theHall } from "../plugins/hearing";

const stops: (() => void)[] = [];
const settled = () => new Promise((done) => setTimeout(done, 0));

const hearing = (
  hears: string[],
  ask: Bridge["call"],
  page: () => Bridge | undefined = () => undefined,
) => {
  const stop = hearsFor({ id: "asleep", hears }, ask, page);
  stops.push(stop);
  return stop;
};

const answering = () => vi.fn<Bridge["call"]>(async () => null);
const refusing = (code: "stopped" | "timeout") =>
  vi.fn<Bridge["call"]>(() => Promise.reject(new BridgeRefusal(code)));

const open = (heard: boolean): Bridge => ({
  call: answering(),
  stop: () => {},
  stopped: false,
  heard,
  usedAt: Number.NEGATIVE_INFINITY,
});

const brain = async () => {
  await settled();
  told.get("brain")?.({});
  await settled();
};

beforeEach(() => {
  vi.mocked(pluginsHear).mockClear();
  vi.mocked(pluginWorked).mockClear();
  vi.mocked(pluginFailed).mockClear();
});
afterEach(async () => {
  for (const stop of stops.splice(0)) stop();
  await settled();
});

describe("hearing for a plugin whose page sleeps", () => {
  it("asks for an event of a kind it hears while no page is open, and keeps the core told", async () => {
    const ask = answering();
    hearing(["links"], ask);

    await brain();

    expect(ask).toHaveBeenCalledExactlyOnceWith(
      "events.changed",
      { kind: "links", items: [], more: true },
      EVENT_TIMEOUT_MS,
    );
    expect(pluginsHear).toHaveBeenLastCalledWith(["links"]);
  });

  it("delivers once more what came while the page had not answered", async () => {
    const answers: ((said: unknown) => void)[] = [];
    const ask = vi.fn<Bridge["call"]>(() => new Promise((done) => answers.push(done)));
    hearing(["links"], ask);

    await brain();
    await brain();
    await brain();
    expect(ask).toHaveBeenCalledTimes(1);
    answers[0]?.(null);
    await settled();
    expect(ask).toHaveBeenCalledTimes(2);
    expect(ask).toHaveBeenLastCalledWith(
      "events.changed",
      { kind: "links", items: [], more: true },
      EVENT_TIMEOUT_MS,
    );
    answers[1]?.(null);
    await settled();
    expect(ask).toHaveBeenCalledTimes(2);
  });

  it("never asks for a kind it was not let hear", async () => {
    const ask = answering();
    hearing(["docs", "weather"], ask);
    await settled();

    theHall().tell("links");
    theHall().tell("sync");
    await settled();

    expect(ask).not.toHaveBeenCalled();
    expect(pluginsHear).toHaveBeenLastCalledWith(["docs"]);
  });

  it("joins nothing for a plugin that hears nothing", async () => {
    const ask = answering();
    hearing([], ask);
    hearing(["weather"], ask);
    await settled();

    expect(theHall().listening).toBe(0);
    expect(pluginsHear).not.toHaveBeenCalled();
    expect(ask).not.toHaveBeenCalled();
  });

  it("stops hearing when told to", async () => {
    const ask = answering();
    const stop = hearing(["links"], ask);
    await settled();

    stop();
    theHall().tell("links");
    await settled();

    expect(ask).not.toHaveBeenCalled();
    expect(theHall().listening).toBe(0);
    expect(pluginsHear).toHaveBeenLastCalledWith([]);
  });

  it("counts nothing against a plugin when its page was let go", async () => {
    const ask = refusing("stopped");
    hearing(["links"], ask, () => open(true));

    await brain();

    expect(ask).toHaveBeenCalledOnce();
    expect(pluginFailed).not.toHaveBeenCalled();
    expect(pluginWorked).not.toHaveBeenCalled();
    expect(theHall().listening).toBe(1);
    expect(pluginsHear).toHaveBeenLastCalledWith(["links"]);
  });

  it.each([
    ["no page is open", undefined, 0],
    ["its page never spoke", false, 0],
    ["its page had spoken", true, 1],
  ] as const)("counts a silence only if the page had spoken: %s", async (_when, spoke, times) => {
    const page = spoke === undefined ? undefined : open(spoke);
    hearing(["links"], refusing("timeout"), () => page);

    await brain();

    expect(pluginFailed).toHaveBeenCalledTimes(times);
    if (times) expect(pluginFailed).toHaveBeenCalledWith("asleep", "silent");
  });
});
