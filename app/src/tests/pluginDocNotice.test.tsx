import { act, cleanup, render, renderHook } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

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
}));
vi.mock("../api/events", async (original) => ({
  ...(await original<typeof import("../api/events")>()),
  onTold: (name: string, fn: (event: { payload: unknown }) => void) => {
    heard.told[name] = fn;
    return Promise.resolve(() => {});
  },
}));

import PluginHost from "../plugins/PluginHost";
import { dismissed, useWrote } from "../plugins/wrote";

function noticed() {
  const shown = renderHook(() => useWrote());
  const all = shown.result.current;
  shown.unmount();
  return all;
}

const clear = () => {
  for (const one of noticed()) dismissed(one.plugin);
};

beforeEach(clear);
afterEach(() => {
  cleanup();
  clear();
});

describe("PluginHost hears of what a plugin wrote", () => {
  it("shows the notice for the plugin and the document Rust names", async () => {
    render(<PluginHost load={() => Promise.resolve([])} />);
    await act(async () => {});

    act(() => heard.told.pluginDoc?.({ payload: { plugin: "notebook", doc: "D1" } }));

    expect(noticed()).toMatchObject([{ plugin: "notebook", docs: ["D1"], tasks: [] }]);
  });

  it("shows the notice for the plugin and the task Rust names", async () => {
    render(<PluginHost load={() => Promise.resolve([])} />);
    await act(async () => {});

    act(() => heard.told.pluginTask?.({ payload: { plugin: "kanban", task: "T1" } }));

    expect(noticed()).toMatchObject([{ plugin: "kanban", docs: [], tasks: ["T1"] }]);
  });
});
