import { act, cleanup, render, waitFor } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { OpenPlugin } from "../api/pluginOpened";

interface Made {
  id: string;
  call: ReturnType<typeof vi.fn>;
  bridge: { stopped: boolean; stop: ReturnType<typeof vi.fn> };
}
const made = vi.hoisted(() => [] as Made[]);
const page = vi.hoisted(() => ({ heard: true }));
const calls = vi.hoisted(() => new Map<string, ReturnType<typeof vi.fn>>());
const heard = vi.hoisted(() => ({
  told: {} as Record<string, (event: { payload: unknown }) => void>,
}));

vi.mock("../api/plugins", () => ({
  pluginItems: () => Promise.resolve([]),
  pluginItemsForget: () => Promise.resolve(),
  pluginRuns: vi.fn(async () => []),
  pluginCall: vi.fn().mockResolvedValue({}),
  pluginsOpen: vi.fn(),
  pluginWorked: vi.fn(async () => undefined),
  pluginFailed: vi.fn(async () => "again"),
  pluginCaptured: vi.fn(async () => undefined),
}));
vi.mock("../api/events", async (original) => ({
  ...(await original<typeof import("../api/events")>()),
  onTold: (name: string, fn: (event: { payload: unknown }) => void) => {
    heard.told[name] = fn;
    return Promise.resolve(() => {});
  },
}));
vi.mock("../plugins/frame", async (original) => {
  const real = await original<typeof import("../plugins/frame")>();
  return {
    ...real,
    mountPlugin: vi.fn((into: HTMLElement, plugin: { id: string }) => {
      const frame = document.createElement("iframe");
      into.append(frame);
      const call = calls.get(plugin.id) ?? vi.fn().mockResolvedValue(null);
      calls.set(plugin.id, call);
      const bridge = { call, stop: vi.fn(), stopped: false, heard: page.heard };
      made.push({ id: plugin.id, call, bridge });
      return { frame, bridge, stop: bridge.stop };
    }),
  };
});

import { pluginCaptured, pluginFailed } from "../api/plugins";
import { BridgeRefusal, CALL_TIMEOUT_MS } from "../plugins/bridge";
import { setOpen } from "../plugins/host";
import { IDLE_MS, OPENING_MS } from "../plugins/onDemand";
import PluginHost, { inTheBack } from "../plugins/PluginHost";

const note = { id: "note", title: "Note", icon: "pencil", hint: "Say it", to: "the notebook" };

const plugin = (id: string, over: Partial<OpenPlugin> = {}): OpenPlugin => ({
  id,
  name: `Name of ${id}`,
  contributes: { commands: [], views: [], bars: [], blocks: [], captures: [note] },
  granted: ["ui.capture"],
  ...over,
});

const unfit = (reason: unknown) =>
  new BridgeRefusal("failed", { theirs: { message: "unfit", data: { reason } } });

const handed = (id: string, mode = "note", text = "hello", ticket = "t1") => ({
  payload: { ticket, plugin: id, mode, text },
});

const said = vi.mocked(pluginCaptured);
const framesOf = (id: string) => made.filter((one) => one.id === id);
const callOf = (id: string) => {
  const call = calls.get(id) ?? vi.fn().mockResolvedValue(null);
  calls.set(id, call);
  return call;
};

async function hosting(list: readonly OpenPlugin[]) {
  render(<PluginHost load={() => Promise.resolve(list)} />);
  await waitFor(() => expect(made).toHaveLength(list.filter(inTheBack).length));
  await act(async () => {});
}

async function handOver(id: string, mode?: string, text?: string, ticket?: string) {
  await act(async () => heard.told.pluginCapture?.(handed(id, mode, text, ticket)));
  // The plugin's page may still be starting, and it is waited for.
  await waitFor(() => expect(said.mock.calls.some((one) => one[0] === ticket)).toBe(true));
}

beforeEach(() => {
  made.length = 0;
  page.heard = true;
  calls.clear();
  said.mockClear();
  vi.mocked(pluginFailed).mockClear();
});
afterEach(() => {
  cleanup();
  setOpen(null);
});

describe("a plugin that takes what is captured", () => {
  it("opens no page of its own when Tisty starts, as nothing was captured yet", async () => {
    expect(inTheBack(plugin("notebook"))).toBe(false);
    await hosting([plugin("notebook")]);

    expect(made).toHaveLength(0);
  });

  it("opens its page for the first words, keeps it for the next and closes it once idle", async () => {
    await hosting([plugin("notebook")]);
    vi.useFakeTimers();
    try {
      const hand = (ticket: string) =>
        act(async () => heard.told.pluginCapture?.(handed("notebook", "note", "hi", ticket)));
      await hand("first");
      await act(() => vi.advanceTimersByTimeAsync(IDLE_MS - 1));
      await hand("second");
      await act(() => vi.advanceTimersByTimeAsync(IDLE_MS - 1));
      expect(framesOf("notebook")).toHaveLength(1);
      expect(made[0].bridge.stop).not.toHaveBeenCalled();

      await act(() => vi.advanceTimersByTimeAsync(1));
      expect(made[0].bridge.stop).toHaveBeenCalledOnce();

      await hand("third");
      expect(framesOf("notebook")).toHaveLength(2);
      expect(said.mock.calls.map(([ticket]) => ticket)).toEqual(["first", "second", "third"]);
    } finally {
      vi.useRealTimers();
    }
  });

  it("opens its page as soon as its mode is chosen, so the first words find it ready", async () => {
    await hosting([plugin("notebook"), plugin("other")]);

    await act(async () => heard.told.capturing?.({ payload: "notebook" }));
    expect(made.map(({ id }) => id)).toEqual(["notebook"]);

    await handOver("notebook", "note", "hi", "ticket-12");
    expect(made).toHaveLength(1);
    expect(said).toHaveBeenCalledWith("ticket-12", { how: "kept" });
  });

  it("gives a page that has not talked yet the time to open besides the time to answer", async () => {
    page.heard = false;
    await hosting([plugin("notebook")]);

    await handOver("notebook", "note", "hi", "ticket-13");

    expect(callOf("notebook")).toHaveBeenCalledWith("capture.keep", expect.anything(), OPENING_MS);
    expect(OPENING_MS).toBeGreaterThan(CALL_TIMEOUT_MS);
  });

  it("closes the page of a mode that was chosen and left with nothing written", async () => {
    await hosting([plugin("notebook")]);
    vi.useFakeTimers();
    try {
      await act(async () => heard.told.capturing?.({ payload: "notebook" }));
      await act(() => vi.advanceTimersByTimeAsync(IDLE_MS));
      expect(made[0].bridge.stop).toHaveBeenCalledOnce();
    } finally {
      vi.useRealTimers();
    }
  });

  it("stays open while the plugin has not answered, however long it takes", async () => {
    await hosting([plugin("notebook")]);
    let answer: (said: null) => void = () => {};
    callOf("notebook").mockReturnValueOnce(new Promise((done) => (answer = done)));
    vi.useFakeTimers();
    try {
      await act(async () => heard.told.pluginCapture?.(handed("notebook", "note", "hi", "slow")));
      await act(() => vi.advanceTimersByTimeAsync(IDLE_MS * 2));
      expect(made[0].bridge.stop).not.toHaveBeenCalled();

      await act(async () => answer(null));
      await act(() => vi.advanceTimersByTimeAsync(IDLE_MS));
      expect(made[0].bridge.stop).toHaveBeenCalledOnce();
    } finally {
      vi.useRealTimers();
    }
  });

  it("goes on running for good when it also answers commands", async () => {
    const commands = [{ id: "go", title: "Go" }];
    await hosting([
      plugin("both", {
        contributes: { commands, views: [], bars: [], blocks: [], captures: [note] },
        granted: ["ui.capture", "ui.commands"],
      }),
    ]);

    expect(framesOf("both")).toHaveLength(1);
  });

  it("tells the capture it is off when the person took the permission away", async () => {
    await hosting([plugin("notebook", { granted: [] })]);

    await handOver("notebook", "note", "hi", "ticket-11");

    expect(said).toHaveBeenCalledWith("ticket-11", { how: "off" });
    expect(made).toHaveLength(0);
  });

  it("is given the words in a `capture` call, to it alone, and the quick capture is told they are kept", async () => {
    await hosting([plugin("notebook"), plugin("other")]);

    await handOver("notebook", "note", "hello there", "ticket-1");

    expect(callOf("notebook")).toHaveBeenCalledWith(
      "capture.keep",
      {
        capture: "note",
        text: "hello there",
      },
      CALL_TIMEOUT_MS,
    );
    expect(framesOf("other")).toHaveLength(0);
    expect(said).toHaveBeenCalledWith("ticket-1", { how: "kept" });
  });

  it("tells the capture it was refused, with the plugin's reason", async () => {
    await hosting([plugin("notebook")]);
    callOf("notebook").mockRejectedValue(unfit("The book is full"));

    await handOver("notebook", "note", "hi", "ticket-2");

    expect(said).toHaveBeenCalledWith("ticket-2", { how: "refused", said: "The book is full" });
  });

  it("tells the capture it failed when the plugin errors or answers a refusal with no reason", async () => {
    await hosting([plugin("notebook")]);
    const call = callOf("notebook");

    call.mockRejectedValueOnce(new Error("boom"));
    await handOver("notebook", "note", "hi", "ticket-3");
    call.mockRejectedValueOnce(unfit(3));
    await handOver("notebook", "note", "hi", "ticket-4");

    expect(said).toHaveBeenCalledWith("ticket-3", { how: "failed" });
    expect(said).toHaveBeenCalledWith("ticket-4", { how: "failed" });
  });

  it("says no answer came, never that it failed, when the plugin is cut off before it answers", async () => {
    await hosting([plugin("notebook")]);
    const call = callOf("notebook");

    call.mockRejectedValueOnce(new BridgeRefusal("timeout"));
    await handOver("notebook", "note", "hi", "ticket-8");
    call.mockRejectedValueOnce(new BridgeRefusal("stopped"));
    await handOver("notebook", "note", "hi", "ticket-9");

    expect(said).toHaveBeenCalledWith("ticket-8", { how: "slow" });
    expect(said).toHaveBeenCalledWith("ticket-9", { how: "slow" });
  });

  it("needs no timer once the frame runs, as a hidden window holds its timers back", async () => {
    await hosting([plugin("notebook")]);
    vi.useFakeTimers();
    try {
      await act(async () =>
        heard.told.pluginCapture?.(handed("notebook", "note", "hi", "ticket-10")),
      );
      expect(said).toHaveBeenCalledWith("ticket-10", { how: "kept" });
    } finally {
      vi.useRealTimers();
    }
  });

  it("tells the capture it is off when the plugin is not open", async () => {
    await hosting([plugin("notebook")]);

    await handOver("stranger", "note", "hi", "ticket-5");

    expect(said).toHaveBeenCalledWith("ticket-5", { how: "off" });
    expect(callOf("notebook")).not.toHaveBeenCalled();
  });

  it("answers each ticket once, with its own ending", async () => {
    await hosting([plugin("notebook")]);
    const call = callOf("notebook");
    call.mockResolvedValueOnce(null).mockRejectedValueOnce(unfit("no"));

    await handOver("notebook", "note", "one", "a");
    await handOver("notebook", "note", "two", "b");

    expect(said.mock.calls).toEqual([
      ["a", { how: "kept" }],
      ["b", { how: "refused", said: "no" }],
    ]);
  });

  it("is not taken for a plugin that failed when it only refuses the words", async () => {
    await hosting([plugin("notebook")]);
    callOf("notebook").mockRejectedValue(unfit("no"));

    await handOver("notebook", "note", "hi", "ticket-7");

    expect(pluginFailed).not.toHaveBeenCalled();
  });
});
