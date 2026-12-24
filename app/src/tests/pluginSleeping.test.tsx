import { act, cleanup, render } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { OpenPlugin } from "../api/pluginOpened";

interface Made {
  id: string;
  call: ReturnType<typeof vi.fn>;
  bridge: { stop: ReturnType<typeof vi.fn>; stopped: boolean };
}
const made = vi.hoisted(() => [] as Made[]);
const page = vi.hoisted(() => ({
  heard: true,
  says: (): Promise<unknown> => Promise.resolve("done"),
}));

vi.mock("../api/plugins", () => ({
  pluginItems: () => Promise.resolve([]),
  pluginItemsForget: vi.fn(async () => undefined),
  pluginRuns: vi.fn(async () => []),
  pluginCall: vi.fn().mockResolvedValue({}),
  pluginsOpen: vi.fn(),
  pluginWorked: vi.fn(async () => undefined),
  pluginFailed: vi.fn(async () => "again"),
  pluginSees: vi.fn(async () => ({ locked: false, archived: false, by: {} })),
}));
vi.mock("../plugins/frame", async (original) => {
  const real = await original<typeof import("../plugins/frame")>();
  return {
    ...real,
    mountPlugin: vi.fn((into: HTMLElement, plugin: { id: string }) => {
      const frame = document.createElement("iframe");
      into.append(frame);
      const call = vi.fn(() => page.says());
      const bridge = { call, stop: vi.fn(), stopped: false, heard: page.heard };
      made.push({ id: plugin.id, call, bridge });
      return { frame, bridge, stop: bridge.stop, loaded: true };
    }),
  };
});

import { pluginItemsForget } from "../api/plugins";
import { runCommand, setOpen } from "../plugins/host";
import { IDLE_MS, OPENING_MS, opensFirst, sleeps, wake, wakeCommands } from "../plugins/onDemand";
import PluginHost from "../plugins/PluginHost";
import { withBars } from "../plugins/pluginChoices";

const plugin = (id: string, over: Partial<OpenPlugin> = {}): OpenPlugin => ({
  id,
  name: `Name of ${id}`,
  contributes: { commands: [{ id: "run", title: "Run" }], views: [], bars: [], blocks: [] },
  granted: ["ui.commands"],
  provenance: "reviewedToChangeTisty",
  sleeps: true,
  ...over,
});

const hosting = async (list: readonly OpenPlugin[]) => {
  render(<PluginHost load={() => Promise.resolve(list)} />);
  await act(() => vi.advanceTimersByTimeAsync(100));
};
const passed = (ms: number) => act(() => vi.advanceTimersByTimeAsync(ms));

beforeEach(() => {
  vi.useFakeTimers();
  made.length = 0;
  page.heard = true;
  page.says = () => Promise.resolve("done");
  vi.mocked(pluginItemsForget).mockClear();
});
afterEach(() => {
  cleanup();
  setOpen(null);
  vi.useRealTimers();
});

describe("the page of a plugin that says it sleeps", () => {
  it("opens nothing when Tisty starts", async () => {
    await hosting([plugin("ours")]);

    expect(made).toHaveLength(0);
  });

  it("wakes for a command, answers it and closes a while after", async () => {
    await hosting([plugin("ours")]);

    const said = runCommand("ours", { command: "run", doc: "d1" });
    await passed(0);

    await expect(said).resolves.toBe("done");
    expect(made).toHaveLength(1);
    expect(made[0].call).toHaveBeenCalledWith("command.run", { command: "run", doc: "d1" });
    await passed(IDLE_MS - 1);
    expect(made[0].bridge.stop).not.toHaveBeenCalled();
    await passed(1);
    expect(made[0].bridge.stop).toHaveBeenCalledOnce();
  });

  it("gives a page that has not spoken yet the time to open", async () => {
    page.heard = false;
    await hosting([plugin("ours")]);

    void runCommand("ours", { command: "run" });
    await passed(0);

    expect(made[0].call).toHaveBeenCalledWith("command.run", { command: "run" }, OPENING_MS);
  });

  it("never closes under a command that still waits for the person", async () => {
    let answer: (said: unknown) => void = () => {};
    page.says = () =>
      new Promise((done) => {
        answer = done;
      });
    await hosting([plugin("ours")]);
    const said = runCommand("ours", { command: "run" });
    await passed(IDLE_MS * 3);

    expect(made).toHaveLength(1);
    expect(made[0].bridge.stop).not.toHaveBeenCalled();
    answer("late");
    await expect(said).resolves.toBe("late");
  });

  it("answers two commands sent while it wakes from one page", async () => {
    await hosting([plugin("ours")]);

    const both = [1, 2].map((n) => runCommand("ours", { command: "run", doc: `d${n}` }));
    await passed(0);

    await expect(Promise.all(both)).resolves.toEqual(["done", "done"]);
    expect(made).toHaveLength(1);
  });

  it("is ready before the command when the palette opens, and stays while it is reached for", async () => {
    await hosting([plugin("ours"), plugin("quiet", { granted: [] })]);

    act(() => wakeCommands());
    expect(made.map((one) => one.id)).toEqual(["ours"]);
    await passed(IDLE_MS - 1);
    act(() => wake("ours"));
    await passed(IDLE_MS - 1);

    expect(made).toHaveLength(1);
    expect(made[0].bridge.stop).not.toHaveBeenCalled();
  });

  it("opens as a menu with something of its own does", async () => {
    const contributes: OpenPlugin["contributes"] = {
      commands: [{ id: "run", title: "Run" }],
      views: [],
      bars: [{ id: "b", title: "Bar", where: "task", command: "run" }],
      blocks: [],
    };
    const granted = ["ui.commands", "ui.bars"];
    await hosting([plugin("ours", { contributes, granted }), plugin("other")]);

    act(() =>
      withBars(
        "task",
        "t1",
        {},
        () => {},
        () => {},
      ),
    );

    expect(made.map((one) => one.id)).toEqual(["ours"]);
  });

  it("finds its entries as it left them, and as declared once it is another version", async () => {
    await hosting([plugin("ours", { print: "one" })]);
    act(() => wake("ours"));
    expect(pluginItemsForget).toHaveBeenCalledTimes(1);
    await passed(IDLE_MS);

    act(() => wake("ours"));
    expect(made).toHaveLength(2);
    expect(pluginItemsForget).toHaveBeenCalledTimes(1);
    await passed(IDLE_MS);

    await act(async () => setOpen([plugin("ours", { print: "two" })]));
    act(() => wake("ours"));
    expect(made).toHaveLength(3);
    expect(pluginItemsForget).toHaveBeenCalledTimes(2);
  });

  it("refuses a command of one that left while it was waking", async () => {
    await hosting([plugin("ours")]);

    const said = runCommand("ours", { command: "run" });
    const refused = expect(said).rejects.toMatchObject({ code: "stopped" });
    act(() => setOpen([]));
    await passed(0);

    await refused;
  });

  it("wakes nobody that is not open or does not sleep", async () => {
    await hosting([plugin("theirs", { sleeps: false })]);
    const before = made.length;

    act(() => wake("theirs"));
    act(() => wake("gone"));

    expect(before).toBe(1);
    expect(made).toHaveLength(1);
    await passed(IDLE_MS * 2);
    expect(made[0].bridge.stop).not.toHaveBeenCalled();
  });
});

describe("a plugin the person turned off, so no longer in the open list", () => {
  it.each([
    ["one that is always open", false],
    ["one that sleeps, while awake", true],
  ])("leaves no page behind and none opens for it again: %s", async (_which, asleep) => {
    const [off, on] = [plugin("off", { sleeps: asleep }), plugin("on", { sleeps: false })];
    await hosting([off, on]);
    void runCommand("off", { command: "run" });
    await passed(3_000);
    const pages = () => made.filter((one) => one.id === "off");
    expect(pages()).toHaveLength(1);

    act(() => setOpen([on]));
    expect(pages()[0].bridge.stop).toHaveBeenCalledOnce();
    act(() => wakeCommands());
    act(() => wake("off"));
    await expect(runCommand("off", { command: "run" })).rejects.toBeTruthy();
    await passed(IDLE_MS * 3);

    expect(pages()).toHaveLength(1);
    expect(made.find((one) => one.id === "on")?.bridge.stop).not.toHaveBeenCalled();
  });
});

describe("who sleeps", () => {
  it.each([
    ["one that says so and has commands", {}, true],
    ["a reviewed one that says so", { provenance: "reviewed" }, true],
    ["a loose one that says so", { provenance: "loose" }, true],
    ["one that says so whose origin is not said", { provenance: undefined }, true],
    ["one of Tisty's own that does not say so", { sleeps: undefined }, false],
    ["one of Tisty's own that says it does not", { sleeps: false }, false],
    ["one with nothing to run out of sight", { granted: [] }, false],
    ["one that hears what happens in Tisty and says so", { hears: ["docs"] }, true],
  ] as const)("%s", (_who, over, yes) => {
    expect(sleeps(plugin("one", over as Partial<OpenPlugin>))).toBe(yes);
  });
});

const rows = {
  commands: [{ id: "run", title: "Run" }],
  views: [],
  bars: [],
  blocks: [],
  trees: [{ id: "t" }],
};

describe("who opens with Tisty although it sleeps", () => {
  it.each([
    ["one that sleeps and hears a kind", { hears: ["docs"] }, true],
    ["one that sleeps and hears nothing", {}, false],
    ["one that sleeps and hears only a word that is no kind", { hears: ["weather"] }, false],
    ["one that hears a kind and does not sleep", { sleeps: false, hears: ["docs"] }, false],
    [
      "one with rows in the sidebar it was let show",
      { contributes: rows, granted: ["ui.trees"] },
      true,
    ],
    ["one with rows in the sidebar it was not let show", { contributes: rows }, false],
  ] as const)("%s", (_who, over, yes) => {
    expect(opensFirst(plugin("one", over as Partial<OpenPlugin>))).toBe(yes);
  });
});

describe("a plugin that stays awake", () => {
  it("has its page open all along, with nothing to run out of sight", async () => {
    const captures = [{ id: "note", title: "Note" }];
    const quiet = { commands: [], views: [], bars: [], blocks: [], captures } as unknown;
    await hosting([
      plugin("awake", { sleeps: false, contributes: quiet as OpenPlugin["contributes"] }),
      plugin("sleepy", { contributes: quiet as OpenPlugin["contributes"] }),
    ]);

    expect(made.map((one) => one.id)).toEqual(["awake"]);
    await passed(IDLE_MS * 2);
    expect(made[0].bridge.stop).not.toHaveBeenCalled();
  });
});
