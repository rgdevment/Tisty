import { act, cleanup, render } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { OpenPlugin } from "../api/pluginOpened";

const made = vi.hoisted(() => [] as { stop: ReturnType<typeof vi.fn> }[]);
const use = vi.hoisted(() => ({ pending: false, last: Number.NEGATIVE_INFINITY }));
const drawn = vi.hoisted(() => ({ next: undefined as (() => void) | undefined }));

vi.mock("../api/plugins", () => ({
  pluginItems: () => Promise.resolve([]),
  pluginItemsForget: vi.fn(async () => undefined),
  pluginRuns: vi.fn(async () => []),
  pluginCall: vi.fn().mockResolvedValue({}),
  pluginsOpen: vi.fn(),
  pluginsHear: vi.fn(async () => undefined),
  pluginWorked: vi.fn(async () => undefined),
  pluginFailed: vi.fn(async () => "again"),
}));
vi.mock("../plugins/PluginRunning", async () => {
  const { useLayoutEffect } = await import("react");
  return {
    default: function Drawn() {
      useLayoutEffect(() => {
        const next = drawn.next;
        drawn.next = undefined;
        next?.();
      });
      return null;
    },
  };
});
vi.mock("../plugins/frame", async (original) => {
  const real = await original<typeof import("../plugins/frame")>();
  return {
    ...real,
    mountPlugin: vi.fn((into: HTMLElement) => {
      const frame = document.createElement("iframe");
      into.append(frame);
      const bridge = {
        heard: true,
        stopped: false,
        stop: vi.fn(() => {
          bridge.stopped = true;
        }),
        call: vi.fn(async () => null),
        get usedAt() {
          return use.pending ? performance.now() : use.last;
        },
      };
      made.push({ stop: bridge.stop });
      return { frame, bridge, stop: bridge.stop, loaded: true };
    }),
  };
});

import { setOpen } from "../plugins/host";
import { IDLE_MS, wake } from "../plugins/onDemand";
import PluginHost from "../plugins/PluginHost";
import { writing } from "../plugins/writing";

const plugin: OpenPlugin = {
  id: "one",
  name: "Name of one",
  contributes: { commands: [{ id: "run", title: "Run" }], views: [], bars: [], blocks: [] },
  granted: ["ui.commands"],
  sleeps: true,
};

const lands: (() => void)[] = [];
const inLine = () => {
  let land = () => {};
  const work = new Promise<void>((done) => {
    land = done;
  });
  writing("one", "doc.write", { id: "d1" }, work);
  lands.push(land);
  return land;
};

const passed = (ms: number) => act(() => vi.advanceTimersByTimeAsync(ms));
const hosting = async () => {
  render(<PluginHost load={() => Promise.resolve([plugin])} />);
  for (let at = 0; at < 200; at += 50) await passed(50);
};
const opened = async () => {
  await hosting();
  act(() => wake("one"));
  await passed(0);
  expect(made).toHaveLength(1);
};
const answered = () => {
  use.pending = false;
  use.last = performance.now();
};

beforeEach(() => {
  vi.useFakeTimers({
    toFake: ["setTimeout", "clearTimeout", "setInterval", "clearInterval", "performance", "Date"],
  });
  made.length = 0;
  use.pending = false;
  use.last = Number.NEGATIVE_INFINITY;
  drawn.next = undefined;
});
afterEach(async () => {
  cleanup();
  setOpen(null);
  for (const land of lands.splice(0)) land();
  await vi.advanceTimersByTimeAsync(0);
  vi.useRealTimers();
});

describe("the page of a plugin that sleeps and still has something pending", () => {
  it("never closes under an unanswered call, and closes a while after the answer", async () => {
    await opened();
    use.pending = true;

    await passed(IDLE_MS * 3 + 10_000);
    expect(made[0].stop).not.toHaveBeenCalled();
    answered();
    await passed(IDLE_MS - 1);
    expect(made[0].stop).not.toHaveBeenCalled();
    await passed(1);

    expect(made[0].stop).toHaveBeenCalledOnce();
  });

  it("never closes under a write in line from another page, and closes once it landed", async () => {
    await opened();
    const land = inLine();

    await passed(IDLE_MS * 3 + 10_000);
    expect(made[0].stop).not.toHaveBeenCalled();
    land();
    await passed(IDLE_MS);

    expect(made[0].stop).toHaveBeenCalledOnce();
  });

  it("is kept when a call starts once the window drew that it left", async () => {
    await opened();
    await passed(IDLE_MS - 1);
    const starts = vi.fn(() => {
      use.pending = true;
    });

    act(() => {
      drawn.next = starts;
      vi.advanceTimersByTime(1);
    });
    await passed(0);

    expect(starts).toHaveBeenCalledOnce();
    expect(made).toHaveLength(1);
    expect(made[0].stop).not.toHaveBeenCalled();
    await passed(5_000);
    answered();
    await passed(IDLE_MS - 1);
    expect(made[0].stop).not.toHaveBeenCalled();
    await passed(1);
    expect(made[0].stop).toHaveBeenCalledOnce();
  });

  it("is not opened by writes in line once closed", async () => {
    await opened();
    await passed(IDLE_MS);
    expect(made[0].stop).toHaveBeenCalledOnce();

    inLine();
    await act(async () => setOpen([{ ...plugin }]));
    await passed(IDLE_MS * 2);

    expect(made).toHaveLength(1);
  });
});
