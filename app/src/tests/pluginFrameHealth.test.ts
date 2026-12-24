import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../api/events", () => ({ onTold: vi.fn(async () => () => undefined) }));
vi.mock("../api/plugins", () => ({
  pluginsHear: vi.fn(async () => undefined),
  pluginWorked: vi.fn(async () => undefined),
  pluginFailed: vi.fn(async () => "again"),
  pluginsOpen: vi.fn(async () => []),
}));
vi.mock("../featureFlags", () => ({ PLUGINS: true }));

import { pluginFailed, pluginsHear } from "../api/plugins";
import { mountPlugin, type PluginFrame } from "../plugins/frame";
import { PING_EVERY_MS, PING_METHOD, PING_WITHIN_MS, stopAll } from "../plugins/health";

const mounted: PluginFrame[] = [];
const told = vi.mocked(pluginFailed);

beforeEach(() => {
  told.mockReset();
  told.mockResolvedValue("again");
  vi.mocked(pluginsHear).mockClear();
});

afterEach(() => {
  for (const one of mounted.splice(0)) one.stop();
  vi.useRealTimers();
  document.body.replaceChildren();
});

function frameOf(id: string, extra: { hears?: string[]; mostPerSecond?: number } = {}) {
  const into = document.createElement("div");
  document.body.append(into);
  const { hears, mostPerSecond } = extra;
  const one = mountPlugin(
    into,
    { id, page: "main", hears },
    { methods: {}, grants: new Map(), mostPerSecond },
  );
  mounted.push(one);
  const handed = vi.spyOn(one.frame.contentWindow as Window, "postMessage");
  one.frame.dispatchEvent(new Event("load"));
  const port = (handed.mock.calls[0] as unknown as [unknown, string, MessagePort[]])[2][0];
  return { one, port };
}

describe("a frame's faults, told to Rust", () => {
  it("tells navigated when the frame loads another page, and takes it down", () => {
    const { one } = frameOf("kanban-board");

    one.frame.dispatchEvent(new Event("load"));

    expect(told).toHaveBeenCalledTimes(1);
    expect(told).toHaveBeenCalledWith("kanban-board", "navigated");
    expect(one.bridge.stopped).toBe(true);
    expect(one.frame.isConnected).toBe(false);
  });

  it("tells flooded when the frame sends more than the bridge takes in a second", async () => {
    const { one, port } = frameOf("kanban-board", { mostPerSecond: 3 });

    for (let n = 0; n < 10; n++) port.postMessage('{"jsonrpc":"2.0","id":999,"result":null}');

    await vi.waitFor(() => expect(one.bridge.stopped).toBe(true));
    expect(told).toHaveBeenCalledWith("kanban-board", "flooded");
    expect(told).toHaveBeenCalledTimes(1);
  });

  it("tells unreadable when the frame sends something that is not JSON text", async () => {
    const { one, port } = frameOf("kanban-board");

    port.postMessage("hello");

    await vi.waitFor(() => expect(one.bridge.stopped).toBe(true));
    expect(told).toHaveBeenCalledWith("kanban-board", "unreadable");
    expect(told).toHaveBeenCalledTimes(1);
  });

  it("tells nothing when the window lets the frame go", () => {
    const { one } = frameOf("kanban-board");

    one.stop();

    expect(told).not.toHaveBeenCalled();
  });

  it("takes every frame of the plugin down when Rust stops it for one frame's fault", async () => {
    told.mockResolvedValue("stopped");
    const hidden = frameOf("kanban-board");
    const view = frameOf("kanban-board");
    const other = frameOf("calendar-view");

    view.one.frame.dispatchEvent(new Event("load"));

    await vi.waitFor(() => expect(hidden.one.bridge.stopped).toBe(true));
    expect(other.one.bridge.stopped).toBe(false);
  });
});

describe("a ping still waiting for its answer", () => {
  async function pinged(id: string) {
    vi.useFakeTimers();
    const { one, port } = frameOf(id);
    const asked: string[] = [];
    port.onmessage = (event) => asked.push(String(event.data));
    port.postMessage('{"jsonrpc":"2.0","id":999,"result":null}');
    await vi.waitFor(() => expect(one.bridge.heard).toBe(true));
    await vi.advanceTimersByTimeAsync(PING_EVERY_MS);
    await vi.waitFor(() =>
      expect(asked.some((text) => text.includes(`"method":"${PING_METHOD}"`))).toBe(true),
    );
    return one;
  }

  it("counts as silence when nothing comes back", async () => {
    await pinged("kanban-board");

    await vi.advanceTimersByTimeAsync(PING_WITHIN_MS);

    expect(told).toHaveBeenCalledWith("kanban-board", "silent");
  });

  it("counts nothing once the plugin is let go", async () => {
    const one = await pinged("kanban-board");

    stopAll("kanban-board");
    await vi.advanceTimersByTimeAsync(PING_WITHIN_MS);

    expect(one.bridge.stopped).toBe(true);
    expect(told).not.toHaveBeenCalled();
  });
});

describe("a frame joining the hall", () => {
  it("asks the core for the kinds its plugin was let hear and for nothing more", async () => {
    frameOf("kanban-board", { hears: ["tasks", "calendar"] });

    await vi.waitFor(() => expect(pluginsHear).toHaveBeenLastCalledWith(["tasks"]));
  });

  it("does not join for a plugin that hears nothing", async () => {
    frameOf("quiet-plugin", { hears: [] });
    frameOf("odd-plugin", { hears: ["calendar"] });
    frameOf("plain-plugin");

    await new Promise((resolve) => setTimeout(resolve, 30));

    expect(vi.mocked(pluginsHear).mock.calls.flat(2)).toEqual([]);
  });

  it("leaves the hall when the frame is let go", async () => {
    const { one } = frameOf("kanban-board", { hears: ["docs"] });
    await vi.waitFor(() => expect(pluginsHear).toHaveBeenLastCalledWith(["docs"]));

    one.stop();

    await vi.waitFor(() => expect(pluginsHear).toHaveBeenLastCalledWith([]));
  });
});
