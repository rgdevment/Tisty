import { act, cleanup, render, waitFor } from "@testing-library/react";
import type { OpenPlugin } from "tisty-api";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

interface Made {
  id: string;
  call: ReturnType<typeof vi.fn>;
  bridge: { stopped: boolean };
}
const made = vi.hoisted(() => [] as Made[]);
const heard = vi.hoisted(() => ({
  told: {} as Record<string, (event: { payload: unknown }) => void>,
}));

vi.mock("../api/plugins", () => ({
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
      const call = vi.fn().mockResolvedValue(null);
      const bridge = { call, stop: vi.fn(), stopped: false, heard: true };
      made.push({ id: plugin.id, call, bridge });
      return { frame, bridge, stop: bridge.stop };
    }),
  };
});

import { pluginCaptured, pluginFailed } from "../api/plugins";
import { BridgeRefusal } from "../plugins/bridge";
import { setOpen } from "../plugins/host";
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
  said.mockClear();
  vi.mocked(pluginFailed).mockClear();
});
afterEach(() => {
  cleanup();
  setOpen(null);
});

describe("a plugin that takes what is captured", () => {
  it("runs in the back when it has modes and the permission, and not without it", () => {
    expect(inTheBack(plugin("with"))).toBe(true);
    expect(inTheBack(plugin("without", { granted: [] }))).toBe(false);
    expect(inTheBack(plugin("other", { granted: ["ui.commands"] }))).toBe(false);
  });

  it("is given the words in a `capture` call, to it alone, and the quick capture is told they are kept", async () => {
    await hosting([plugin("notebook"), plugin("other")]);

    await handOver("notebook", "note", "hello there", "ticket-1");

    expect(framesOf("notebook")[0].call).toHaveBeenCalledWith("capture.keep", {
      mode: "note",
      text: "hello there",
    });
    expect(framesOf("other")[0].call).not.toHaveBeenCalled();
    expect(said).toHaveBeenCalledWith("ticket-1", { how: "kept" });
  });

  it("tells the capture it was refused, with the plugin's reason", async () => {
    await hosting([plugin("notebook")]);
    framesOf("notebook")[0].call.mockRejectedValue(unfit("The book is full"));

    await handOver("notebook", "note", "hi", "ticket-2");

    expect(said).toHaveBeenCalledWith("ticket-2", { how: "refused", said: "The book is full" });
  });

  it("tells the capture it failed when the plugin errors or answers a refusal with no reason", async () => {
    await hosting([plugin("notebook")]);
    const call = framesOf("notebook")[0].call;

    call.mockRejectedValueOnce(new Error("boom"));
    await handOver("notebook", "note", "hi", "ticket-3");
    call.mockRejectedValueOnce(unfit(3));
    await handOver("notebook", "note", "hi", "ticket-4");

    expect(said).toHaveBeenCalledWith("ticket-3", { how: "failed" });
    expect(said).toHaveBeenCalledWith("ticket-4", { how: "failed" });
  });

  it("says no answer came, never that it failed, when the plugin is cut off before it answers", async () => {
    await hosting([plugin("notebook")]);
    const call = framesOf("notebook")[0].call;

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
    expect(framesOf("notebook")[0].call).not.toHaveBeenCalled();
  });

  it("answers each ticket once, with its own ending", async () => {
    await hosting([plugin("notebook")]);
    const call = framesOf("notebook")[0].call;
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
    framesOf("notebook")[0].call.mockRejectedValue(unfit("no"));

    await handOver("notebook", "note", "hi", "ticket-7");

    expect(pluginFailed).not.toHaveBeenCalled();
  });
});
