import type { OpenPlugin } from "tisty-api";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../api/plugins", () => ({
  pluginFailed: vi.fn(),
  pluginWorked: vi.fn(async () => undefined),
  pluginsOpen: vi.fn(async () => []),
}));

import { pluginFailed, pluginsOpen, pluginWorked } from "../api/plugins";
import { type Bridge, BridgeRefusal } from "../plugins/bridge";
import { failed, faultOf, held, PING_METHOD, watched, worked } from "../plugins/health";
import { openPlugins, setOpen } from "../plugins/host";

const plugin = (id: string): OpenPlugin => ({
  id,
  name: id,
  contributes: { commands: [], views: [], bars: [], blocks: [] },
  granted: [],
});

const told = vi.mocked(pluginFailed);

beforeEach(() => {
  told.mockReset();
  vi.mocked(pluginWorked).mockClear();
  setOpen([plugin("kanban-board"), plugin("calendar-view")]);
});

afterEach(() => {
  setOpen(null);
  vi.useRealTimers();
});

describe("failed", () => {
  it("stops every frame of a plugin Rust stopped and takes it out of the window", async () => {
    told.mockResolvedValue("stopped");
    const [first, second, other] = [vi.fn(), vi.fn(), vi.fn()];
    held("kanban-board", first);
    held("kanban-board", second);
    held("calendar-view", other);

    await failed("kanban-board", "silent");

    expect(told).toHaveBeenCalledWith("kanban-board", "silent");
    expect(first).toHaveBeenCalledTimes(1);
    expect(second).toHaveBeenCalledTimes(1);
    expect(other).not.toHaveBeenCalled();
    expect(openPlugins().map((one) => one.id)).toEqual(["calendar-view"]);
  });

  it("keeps the plugin when Rust says to go on", async () => {
    told.mockResolvedValue("again");
    const stop = vi.fn();
    const letGo = held("kanban-board", stop);

    await failed("kanban-board", "unreadable");

    expect(stop).not.toHaveBeenCalled();
    expect(openPlugins()).toHaveLength(2);
    letGo();
  });

  it("opens a restored official again from what Rust lists", async () => {
    told.mockResolvedValue("restored");
    vi.mocked(pluginsOpen).mockResolvedValueOnce([plugin("cerebro")]);
    const stop = vi.fn();
    held("cerebro", stop);

    await failed("cerebro", "silent");

    expect(stop).toHaveBeenCalledTimes(1);
    expect(openPlugins().map((one) => one.id)).toEqual(["cerebro"]);
  });

  it("does not stop a frame that was let go", async () => {
    told.mockResolvedValue("stopped");
    const stop = vi.fn();
    held("kanban-board", stop)();

    await failed("kanban-board", "silent");

    expect(stop).not.toHaveBeenCalled();
  });

  it("leaves the window as it was when Rust cannot be told", async () => {
    told.mockRejectedValue("denied");

    await expect(failed("kanban-board", "flooded")).resolves.toBeUndefined();
    expect(openPlugins()).toHaveLength(2);
  });
});

describe("faultOf", () => {
  it("counts silence and garbage, and nothing a plugin answered or Tisty refused", () => {
    expect(faultOf(new BridgeRefusal("timeout"))).toBe("silent");
    expect(faultOf(new BridgeRefusal("invalid"))).toBe("unreadable");
    for (const code of ["failed", "denied", "unknown", "busy", "stopped"] as const) {
      expect(faultOf(new BridgeRefusal(code))).toBeUndefined();
    }
    expect(faultOf(null)).toBeUndefined();
    expect(faultOf("timeout")).toBeUndefined();
  });
});

describe("worked", () => {
  it("tells Rust, and an error there changes nothing", async () => {
    vi.mocked(pluginWorked).mockRejectedValueOnce("denied");
    worked("kanban-board");
    await Promise.resolve();
    expect(pluginWorked).toHaveBeenCalledWith("kanban-board");
  });
});

describe("watched", () => {
  function bridgeThat(answer: () => Promise<unknown>, heard = true) {
    const call = vi.fn(answer);
    const bridge: Bridge = { call, stop: vi.fn(), stopped: false, heard };
    return { bridge, call };
  }

  it("asks a frame that talks to Tisty, and counts it silent when nothing comes back", async () => {
    vi.useFakeTimers();
    told.mockResolvedValue("again");
    const { bridge, call } = bridgeThat(() => Promise.reject(new BridgeRefusal("timeout")));
    const stop = watched("kanban-board", bridge, 1_000, 500);

    await vi.advanceTimersByTimeAsync(1_000);

    expect(call).toHaveBeenCalledWith(PING_METHOD, null, 500);
    expect(told).toHaveBeenCalledWith("kanban-board", "silent");
    stop();
  });

  it("takes any answer, even a refusal, as the frame being there, and never as work done", async () => {
    vi.useFakeTimers();
    const { bridge } = bridgeThat(() => Promise.reject(new BridgeRefusal("failed")));
    const stop = watched("kanban-board", bridge, 1_000, 500);

    await vi.advanceTimersByTimeAsync(3_000);

    expect(told).not.toHaveBeenCalled();
    expect(pluginWorked).not.toHaveBeenCalled();
    stop();
  });

  it("does not count a ping whose wait the computer slept through", async () => {
    vi.useFakeTimers();
    const { bridge } = bridgeThat(
      () =>
        new Promise((_, refuse) => {
          vi.setSystemTime(Date.now() + 60_000);
          refuse(new BridgeRefusal("timeout"));
        }),
    );
    const stop = watched("kanban-board", bridge, 1_000, 500);

    await vi.advanceTimersByTimeAsync(1_000);

    expect(told).not.toHaveBeenCalled();
    stop();
  });

  it("never asks a frame that has not talked to Tisty", async () => {
    vi.useFakeTimers();
    const { bridge, call } = bridgeThat(() => Promise.resolve(null), false);
    const stop = watched("quiet-plugin", bridge, 1_000, 500);

    await vi.advanceTimersByTimeAsync(5_000);

    expect(call).not.toHaveBeenCalled();
    stop();
  });

  it("stops asking once let go", async () => {
    vi.useFakeTimers();
    const { bridge, call } = bridgeThat(() => Promise.resolve(null));
    watched("kanban-board", bridge, 1_000, 500)();

    await vi.advanceTimersByTimeAsync(5_000);

    expect(call).not.toHaveBeenCalled();
  });
});
