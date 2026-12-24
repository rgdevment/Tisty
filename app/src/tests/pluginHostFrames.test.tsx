import { act, cleanup, render, waitFor } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { OpenPlugin } from "../api/pluginOpened";

interface Made {
  id: string;
  page: string;
  grants: Map<string, unknown>;
  stop: ReturnType<typeof vi.fn>;
  call: ReturnType<typeof vi.fn>;
  bridge: { stopped: boolean };
}
const made = vi.hoisted(() => [] as Made[]);

vi.mock("../api/plugins", () => ({
  pluginItems: () => Promise.resolve([]),
  pluginItemsForget: () => Promise.resolve(),
  pluginRuns: vi.fn(async () => []),
  pluginCall: vi.fn().mockResolvedValue({}),
  pluginsOpen: vi.fn(),
  pluginWorked: vi.fn(async () => undefined),
  pluginFailed: vi.fn(async () => "again"),
}));
vi.mock("../plugins/frame", async (original) => {
  const real = await original<typeof import("../plugins/frame")>();
  return {
    ...real,
    mountPlugin: vi.fn(
      (
        into: HTMLElement,
        plugin: { id: string; page: string },
        wiring: { grants: Map<string, unknown> },
      ) => {
        const frame = document.createElement("iframe");
        into.append(frame);
        const call = vi.fn().mockResolvedValue("done");
        const stop = vi.fn();
        const bridge = { call, stop, stopped: false, heard: true };
        made.push({ id: plugin.id, page: plugin.page, grants: wiring.grants, stop, call, bridge });
        return { frame, bridge, stop };
      },
    ),
  };
});

import { runCommand, setOpen } from "../plugins/host";
import { inTheBack } from "../plugins/onDemand";
import PluginHost from "../plugins/PluginHost";

const plugin = (over: Partial<OpenPlugin> = {}): OpenPlugin => ({
  id: "with-commands",
  name: "Name",
  contributes: { commands: [{ id: "run", title: "Run" }], views: [], bars: [], blocks: [] },
  granted: ["ui.commands"],
  ...over,
});

const mounted = (id = "with-commands") => made.filter((one) => one.id === id);
const mountedNow = async (list: readonly OpenPlugin[]) => {
  render(<PluginHost load={() => Promise.resolve(list)} />);
  // They start one at a time, so the last one comes a moment after the first.
  await waitFor(() => expect(made).toHaveLength(list.filter(inTheBack).length));
  await act(async () => {});
};

beforeEach(() => {
  made.length = 0;
});
afterEach(() => {
  cleanup();
  setOpen(null);
});

describe("PluginHost frames follow the open list", () => {
  it("gives a frame to a plugin that comes into the list after the host mounted", async () => {
    await mountedNow([]);
    expect(made).toHaveLength(0);

    await act(async () => setOpen([plugin()]));

    expect(mounted()).toHaveLength(1);
    await expect(runCommand("with-commands", { command: "run" })).resolves.toBe("done");
    expect(mounted()[0].call).toHaveBeenCalledWith("command.run", { command: "run" });
  });

  it("mounts the frame it keeps out of sight as the main page", async () => {
    await mountedNow([plugin()]);
    expect(mounted()[0].page).toBe("main");
  });

  it("runs from the start the page of a plugin that only puts rows in the sidebar", async () => {
    const trees = [{ id: "agents", root: "agents" as const }];
    const rows = plugin({
      contributes: { commands: [], views: [], bars: [], blocks: [], trees },
      granted: ["ui.trees"],
    });
    expect(inTheBack({ ...rows, granted: [] })).toBe(false);
    await mountedNow([rows]);
    expect(mounted()[0].page).toBe("main");
  });

  it("stops the frame of a plugin that leaves the list and refuses its commands", async () => {
    await mountedNow([plugin(), plugin({ id: "other" })]);
    expect(made).toHaveLength(2);

    await act(async () => setOpen([plugin({ id: "other" })]));

    expect(mounted()[0].stop).toHaveBeenCalledTimes(1);
    expect(mounted("other")[0].stop).not.toHaveBeenCalled();
    await expect(runCommand("with-commands", { command: "run" })).rejects.toMatchObject({
      code: "stopped",
    });
    await expect(runCommand("other", { command: "run" })).resolves.toBe("done");
  });

  it("keeps the frame when the list is said again with new objects and other words", async () => {
    await mountedNow([plugin()]);

    await act(async () => setOpen([plugin({ name: "Otro nombre" })]));
    await act(async () => setOpen([plugin({ name: "Autre" })]));

    expect(made).toHaveLength(1);
    expect(made[0].stop).not.toHaveBeenCalled();
  });

  it("stops the old frame and makes another when what is granted changes", async () => {
    await mountedNow([plugin()]);
    expect([...made[0].grants.keys()]).toEqual(["ui.commands"]);

    await act(async () => setOpen([plugin({ granted: ["ui.commands", "docs.read"] })]));

    expect(made).toHaveLength(2);
    expect(made[0].stop).toHaveBeenCalledTimes(1);
    expect(made[1].stop).not.toHaveBeenCalled();
    expect([...made[1].grants.keys()]).toEqual(["ui.commands", "docs.read"]);
    await runCommand("with-commands", { command: "run" });
    expect(made[0].call).not.toHaveBeenCalled();
    expect(made[1].call).toHaveBeenCalledTimes(1);
  });

  it("stops the old frame and makes another when the package changes under the same permissions", async () => {
    await mountedNow([plugin({ print: "old" })]);
    const [before] = mounted();

    await act(async () => setOpen([plugin({ print: "new" })]));

    expect(before.stop).toHaveBeenCalledTimes(1);
    expect(mounted()).toHaveLength(2);
    expect(mounted()[1].stop).not.toHaveBeenCalled();
  });

  it("stops the old frame and makes another when the events it hears change", async () => {
    await mountedNow([plugin()]);

    await act(async () => setOpen([plugin({ hears: ["task.created"] })]));

    expect(made).toHaveLength(2);
    expect(made[0].stop).toHaveBeenCalledTimes(1);
  });

  it("makes a frame again when the list is said anew and the old one had stopped", async () => {
    await mountedNow([plugin()]);
    // Stopped for failing, and turned on again or restored: the same words, a dead frame.
    made[0].bridge.stopped = true;

    await act(async () => setOpen([plugin()]));

    expect(made).toHaveLength(2);
    expect(made[0].stop).toHaveBeenCalledTimes(1);
    await runCommand("with-commands", { command: "run" });
    expect(made[1].call).toHaveBeenCalledTimes(1);
  });

  it("makes no frame for a plugin with nothing to run out of sight", async () => {
    await mountedNow([plugin({ id: "quiet", granted: [] })]);

    expect(made).toHaveLength(0);
  });

  it("stops every frame when the host goes away", async () => {
    const { unmount } = render(
      <PluginHost load={() => Promise.resolve([plugin(), plugin({ id: "other" })])} />,
    );
    await waitFor(() => expect(made).toHaveLength(2));

    unmount();

    for (const one of made) expect(one.stop).toHaveBeenCalledTimes(1);
    await expect(runCommand("with-commands", { command: "run" })).rejects.toThrow();
  });
});
