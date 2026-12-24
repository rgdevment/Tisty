import { act, renderHook } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { OpenPlugin } from "../api/pluginOpened";
import { BRAINSTY_PLUGIN } from "../officialPlugins";

vi.mock("../api/plugins", () => ({
  pluginFailed: vi.fn(),
  pluginWorked: vi.fn(async () => undefined),
  pluginsOpen: vi.fn(async () => []),
  officialsWent: vi.fn(async () => []),
}));

import { officialsWent, pluginFailed, pluginsOpen, pluginWorked } from "../api/plugins";
import { type Bridge, BridgeRefusal } from "../plugins/bridge";
import {
  counted,
  failed,
  faultOf,
  held,
  PING_METHOD,
  reopened,
  watched,
  worked,
} from "../plugins/health";
import { openPlugins, setOpen } from "../plugins/host";
import { useNativeBrain } from "../plugins/nativeBrain";
import { tellWent } from "../plugins/went";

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
  tellWent([]);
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
    vi.mocked(pluginsOpen).mockResolvedValueOnce([plugin("brainsty")]);
    const stop = vi.fn();
    held("brainsty", stop);

    await failed("brainsty", "silent");

    expect(stop).toHaveBeenCalledTimes(1);
    expect(openPlugins().map((one) => one.id)).toEqual(["brainsty"]);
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

describe("reopened", () => {
  it("asks for the list again, stops the frames of a plugin that left it and keeps the others", async () => {
    vi.mocked(pluginsOpen).mockResolvedValueOnce([plugin("calendar-view")]);
    const [gone, goneToo, stays] = [vi.fn(), vi.fn(), vi.fn()];
    const letGo = [
      held("kanban-board", gone),
      held("kanban-board", goneToo),
      held("calendar-view", stays),
    ];

    await reopened();

    expect(pluginsOpen).toHaveBeenCalled();
    expect(gone).toHaveBeenCalledTimes(1);
    expect(goneToo).toHaveBeenCalledTimes(1);
    expect(stays).not.toHaveBeenCalled();
    expect(openPlugins().map((one) => one.id)).toEqual(["calendar-view"]);
    for (const done of letGo) done();
  });

  it("hears with the list which officials the person turned off, and that they are back, with no restart", async () => {
    const { result } = renderHook(() => useNativeBrain());
    vi.mocked(officialsWent).mockResolvedValueOnce(["brainsty"]);
    await act(reopened);
    expect(result.current).toBe(false);

    await act(reopened);
    expect(result.current).toBe(BRAINSTY_PLUGIN);
  });

  it("keeps what it knew of them when Rust does not answer", async () => {
    tellWent(["brainsty"]);
    vi.mocked(officialsWent).mockRejectedValueOnce(new Error("no"));
    await reopened();
    expect(renderHook(() => useNativeBrain()).result.current).toBe(false);
  });

  it("stops nothing when every plugin with a frame is still listed", async () => {
    vi.mocked(pluginsOpen).mockResolvedValueOnce([plugin("kanban-board"), plugin("calendar-view")]);
    const stop = vi.fn();
    const letGo = held("kanban-board", stop);

    await reopened();

    expect(stop).not.toHaveBeenCalled();
    expect(openPlugins()).toHaveLength(2);
    letGo();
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
    const bridge: Bridge = {
      call,
      stop: vi.fn(),
      stopped: false,
      heard,
      usedAt: Number.NEGATIVE_INFINITY,
    };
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

describe("held", () => {
  it("lets a frame go without touching the others of its plugin", async () => {
    told.mockResolvedValue("stopped");
    const [first, second] = [vi.fn(), vi.fn()];
    const letGo = held("kanban-board", first);
    held("kanban-board", second);
    letGo();
    letGo();

    await failed("kanban-board", "silent");

    expect(first).not.toHaveBeenCalled();
    expect(second).toHaveBeenCalledTimes(1);
  });
});

describe("counted", () => {
  const talking = (stopped = false, heard = true): Bridge => ({
    call: vi.fn(),
    stop: vi.fn(),
    stopped,
    heard,
    usedAt: Number.NEGATIVE_INFINITY,
  });

  it("counts silence and garbage from a frame that talks", () => {
    expect(counted(talking(), new BridgeRefusal("timeout"), Date.now(), 500)).toBe("silent");
    expect(counted(talking(), new BridgeRefusal("invalid"), Date.now(), 500)).toBe("unreadable");
  });

  it("counts nothing Tisty refused or the plugin answered", () => {
    for (const code of ["denied", "unknown", "busy", "failed", "stopped"] as const) {
      expect(counted(talking(), new BridgeRefusal(code), Date.now(), 500), code).toBeUndefined();
    }
    expect(counted(talking(), new Error("boom"), Date.now(), 500)).toBeUndefined();
    expect(counted(talking(), null, Date.now(), 500)).toBeUndefined();
  });

  it("counts nothing from a frame that never talked or one the window let go", () => {
    expect(counted(talking(false, false), new BridgeRefusal("timeout"), Date.now(), 500)).toBe(
      undefined,
    );
    expect(counted(talking(true), new BridgeRefusal("timeout"), Date.now(), 500)).toBeUndefined();
  });

  it("does not count a wait far past its limit, and counts one only a little past it", () => {
    vi.useFakeTimers();
    const asked = Date.now();
    vi.setSystemTime(asked + 700);
    expect(counted(talking(), new BridgeRefusal("timeout"), asked, 500)).toBe("silent");
    vi.setSystemTime(asked + 1_001);
    expect(counted(talking(), new BridgeRefusal("timeout"), asked, 500)).toBeUndefined();
  });

  it("counts garbage even when the wait was long", () => {
    vi.useFakeTimers();
    const asked = Date.now();
    vi.setSystemTime(asked + 60_000);
    expect(counted(talking(), new BridgeRefusal("invalid"), asked, 500)).toBe("unreadable");
  });
});

describe("watched answered", () => {
  it("counts a ping answered with garbage as unreadable, and one answered well as nothing", async () => {
    vi.useFakeTimers();
    told.mockResolvedValue("again");
    const call = vi
      .fn()
      .mockRejectedValueOnce(new BridgeRefusal("invalid"))
      .mockResolvedValue(null);
    const bridge: Bridge = {
      call,
      stop: vi.fn(),
      stopped: false,
      heard: true,
      usedAt: Number.NEGATIVE_INFINITY,
    };
    const stop = watched("kanban-board", bridge, 1_000, 500);

    await vi.advanceTimersByTimeAsync(3_000);

    expect(told).toHaveBeenCalledTimes(1);
    expect(told).toHaveBeenCalledWith("kanban-board", "unreadable");
    expect(pluginWorked).not.toHaveBeenCalled();
    stop();
  });

  it("does not count a ping that finds the bridge already stopped", async () => {
    vi.useFakeTimers();
    const call = vi.fn().mockRejectedValue(new BridgeRefusal("stopped"));
    const bridge: Bridge = {
      call,
      stop: vi.fn(),
      stopped: true,
      heard: true,
      usedAt: Number.NEGATIVE_INFINITY,
    };
    const stop = watched("kanban-board", bridge, 1_000, 500);

    await vi.advanceTimersByTimeAsync(3_000);

    expect(call).not.toHaveBeenCalled();
    expect(told).not.toHaveBeenCalled();
    stop();
  });
});
