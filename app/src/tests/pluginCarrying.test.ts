import { beforeEach, describe, expect, it, vi } from "vitest";
import type { OpenPlugin } from "../api/pluginOpened";

const pluginCall = vi.hoisted(() => vi.fn());
vi.mock("../api/plugins", () => ({ pluginCall }));

import { openedWith } from "../plugins/carrying";

const brain = (granted: readonly string[] = ["store.own"]): readonly OpenPlugin[] => [
  {
    id: "brainsty",
    name: "Brain",
    contributes: { commands: [], views: [], bars: [], blocks: [] },
    granted: [...granted],
  },
];
const LEFT = {
  "tisty.brainstyTravellers": "off",
  "tisty.brainstySpin": "off",
  "tisty.brainstyAgents": "shown",
  "tisty.brainstyLegend": "open",
};
const left = (kept: Readonly<Record<string, string>>) => {
  for (const [key, value] of Object.entries(kept)) localStorage.setItem(key, value);
};
const written = () =>
  pluginCall.mock.calls.filter(([, method]) => method === "store.set").map(([, , args]) => args);

let kept: string[];
beforeEach(() => {
  localStorage.clear();
  kept = [];
  pluginCall.mockReset();
  pluginCall.mockImplementation(async (_id, method) =>
    method === "store.list" ? { items: kept, next: null } : null,
  );
});

const opens = (open: readonly OpenPlugin[]) => openedWith(async () => open);

describe("what the person had chosen in Tisty's own brain view", () => {
  it("is in the plugin before it opens, each choice as it was", async () => {
    left(LEFT);
    await opens(brain());
    expect(written()).toEqual(Object.entries(LEFT).map(([key, value]) => ({ key, value })));
    expect(pluginCall.mock.calls.every(([id]) => id === "brainsty")).toBe(true);
  });

  it("is copied once, so what they change in the plugin later is never undone", async () => {
    left(LEFT);
    await opens(brain());
    pluginCall.mockClear();
    await opens(brain());
    expect(pluginCall).not.toHaveBeenCalled();
  });

  it("is not looked for again when there was nothing to copy", async () => {
    await opens(brain());
    left(LEFT);
    await opens(brain());
    expect(pluginCall).not.toHaveBeenCalled();
  });

  it("never writes over what the plugin kept, nor copies a value that says nothing", async () => {
    left({ ...LEFT, "tisty.brainstyAgents": "odd" });
    kept = ["tisty.brainstySpin"];
    await opens(brain());
    expect(written().map((one) => one.key)).toEqual([
      "tisty.brainstyTravellers",
      "tisty.brainstyLegend",
    ]);
  });

  it("waits for the plugin to be there and to have where to keep it", async () => {
    left(LEFT);
    await opens([]);
    await opens(brain([]));
    expect(pluginCall).not.toHaveBeenCalled();
    await opens(brain());
    expect(written()).toHaveLength(4);
  });

  it("is copied by the next start when this one could not, and the plugin opens all the same", async () => {
    left(LEFT);
    pluginCall.mockRejectedValueOnce("failed");
    await expect(opens(brain())).resolves.toEqual(brain());
    expect(written()).toHaveLength(0);
    await opens(brain());
    expect(written()).toHaveLength(4);
  });

  it("is copied once when two ask at the same time", async () => {
    left(LEFT);
    await Promise.all([opens(brain()), opens(brain())]);
    expect(written()).toHaveLength(4);
  });

  it("ends before the list is known, which is asked for again as it may have changed", async () => {
    left(LEFT);
    const other = { ...brain()[0], id: "turned-off" };
    const load = vi
      .fn()
      .mockResolvedValueOnce([...brain(), other])
      .mockImplementation(async () => {
        expect(written()).toHaveLength(4);
        return brain();
      });
    expect(await openedWith(load)).toEqual(brain());
    expect(load).toHaveBeenCalledTimes(2);
    await openedWith(load);
    expect(load).toHaveBeenCalledTimes(3);
  });
});
