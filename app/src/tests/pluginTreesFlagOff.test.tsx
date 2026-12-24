import { act, cleanup, renderHook } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import type { OpenPlugin } from "../api/pluginOpened";

const ipc = vi.hoisted(() => ({ calls: [] as string[] }));

vi.mock("@tauri-apps/api/core", () => ({
  invoke: (cmd: string) => {
    ipc.calls.push(cmd);
    return Promise.resolve([
      { plugin: "agents", tree: "agents", root: "agents", rows: [], unsure: [] },
    ]);
  },
}));
vi.mock("../featureFlags", async (real) => ({
  ...(await real<typeof import("../featureFlags")>()),
  PICK_UP_AND_RELAY: false,
  PHONE_JOINING: false,
  PLUGINS: false,
}));

import { setOpen } from "../plugins/host";
import { readTrees, useTree } from "../plugins/trees";

const agents: OpenPlugin = {
  id: "agents",
  name: "Agents",
  contributes: {
    commands: [],
    views: [],
    bars: [],
    blocks: [],
    trees: [{ id: "agents", root: "agents" }],
  },
  granted: ["ui.trees"],
};

afterEach(() => {
  cleanup();
  setOpen(null);
});

describe("the rows of the sidebar with the plugins flag off", () => {
  it("are Tisty's own, and Rust is never asked for others", async () => {
    setOpen([agents]);
    const { result, rerender } = renderHook(({ papers }) => useTree("agents", papers), {
      initialProps: { papers: {} },
    });
    await act(() => readTrees());
    rerender({ papers: {} });
    expect(result.current).toBeNull();
    expect(ipc.calls).toEqual([]);
  });
});
