import { act, cleanup, render } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { OpenPlugin } from "../api/pluginOpened";

interface Made {
  id: string;
  call: ReturnType<typeof vi.fn>;
  bridge: { stop: ReturnType<typeof vi.fn>; stopped: boolean };
}
const made = vi.hoisted(() => [] as Made[]);
const page = vi.hoisted(() => ({ heard: true }));
const told = vi.hoisted(() => new Map<string, Set<(said: { payload: unknown }) => void>>());
const drawn = vi.hoisted(() => ({ next: undefined as (() => void) | undefined }));

vi.mock("../featureFlags", async (original) => ({
  ...(await original<typeof import("../featureFlags")>()),
  PLUGINS: true,
}));
vi.mock("../api/plugins", () => ({
  pluginItems: () => Promise.resolve([]),
  pluginItemsForget: vi.fn(async () => undefined),
  pluginRuns: vi.fn(async () => []),
  pluginCall: vi.fn().mockResolvedValue({}),
  pluginsOpen: vi.fn(),
  pluginsHear: vi.fn(async () => undefined),
  pluginWorked: vi.fn(async () => undefined),
  pluginFailed: vi.fn(async () => "again"),
  pluginSees: vi.fn(async () => ({ locked: false, archived: false, by: {} })),
}));
vi.mock("../api/events", async (original) => ({
  ...(await original<typeof import("../api/events")>()),
  onTold: (name: string, then: (said: { payload: unknown }) => void) => {
    const all = told.get(name) ?? new Set();
    told.set(name, all.add(then));
    return Promise.resolve(() => {
      all.delete(then);
    });
  },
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
  const { BridgeRefusal } = await import("../plugins/bridge");
  return {
    ...real,
    mountPlugin: vi.fn((into: HTMLElement, plugin: { id: string }) => {
      const frame = document.createElement("iframe");
      into.append(frame);
      const bridge = {
        heard: page.heard,
        stopped: false,
        stop: vi.fn(() => {
          bridge.stopped = true;
        }),
        call: vi.fn(async () => {
          if (bridge.stopped) throw new BridgeRefusal("stopped");
          return "done";
        }),
      };
      made.push({ id: plugin.id, call: bridge.call, bridge });
      return { frame, bridge, stop: bridge.stop, loaded: true };
    }),
  };
});

import { pluginsHear } from "../api/plugins";
import { adopt, tongueNow } from "../locales";
import { CALL_TIMEOUT_MS } from "../plugins/bridge";
import { EVENT_TIMEOUT_MS } from "../plugins/events";
import { mountPlugin } from "../plugins/frame";
import { theHall } from "../plugins/hearing";
import { runCommand, setOpen } from "../plugins/host";
import { tellsChange } from "../plugins/lacking";
import { IDLE_MS, OPENING_MS } from "../plugins/onDemand";
import PluginHost from "../plugins/PluginHost";

const plugin = (id: string, over: Partial<OpenPlugin> = {}): OpenPlugin => ({
  id,
  name: `Name of ${id}`,
  contributes: { commands: [{ id: "run", title: "Run" }], views: [], bars: [], blocks: [] },
  granted: ["ui.commands"],
  sleeps: true,
  ...over,
});
const hearer = (id = "one", over: Partial<OpenPlugin> = {}) =>
  plugin(id, { hears: ["docs"], ...over });
const planter = (id = "tree", over: Partial<OpenPlugin> = {}) =>
  plugin(id, {
    contributes: {
      commands: [],
      views: [],
      bars: [],
      blocks: [],
      trees: [{ id: "t", root: "agents" }],
    } as unknown as OpenPlugin["contributes"],
    granted: ["ui.trees"],
    ...over,
  });

const passed = (ms: number) => act(() => vi.advanceTimersByTimeAsync(ms));
const hosting = async (list: readonly OpenPlugin[], ms = 500) => {
  const view = render(<PluginHost load={() => Promise.resolve(list)} />);
  for (let at = 0; at < ms; at += 50) await passed(50);
  return view;
};
const asleep = async (list: readonly OpenPlugin[]) => {
  const view = await hosting(list, 2_000);
  await passed(IDLE_MS);
  made.length = 0;
  return view;
};
const savedFor = (...docs: string[]) => {
  for (const one of told.get("saved") ?? []) one({ payload: { kinds: ["docs"], tasks: {}, docs } });
};
const saved = () => savedFor("one", "second");
const relisted = async (list: readonly OpenPlugin[]) => {
  await act(async () => setOpen(list));
  await passed(0);
};
const events = () =>
  made.flatMap((one) =>
    one.call.mock.calls.filter(([method]) => method === "events.changed").map(() => one),
  );
const changed = { kind: "docs", items: [], more: true };

beforeEach(() => {
  vi.useFakeTimers();
  made.length = 0;
  page.heard = true;
  drawn.next = undefined;
  vi.mocked(mountPlugin).mockClear();
});
afterEach(async () => {
  cleanup();
  setOpen(null);
  await vi.advanceTimersByTimeAsync(IDLE_MS);
  vi.useRealTimers();
});

describe("a page that sleeps and has something to hear or to say", () => {
  it.each([
    ["one that hears", hearer()],
    ["one with rows in the sidebar", planter()],
  ])("opens once as Tisty starts and closes a while after: %s", async (_who, one) => {
    await hosting([one, plugin("quiet")]);

    expect(made.map((each) => each.id)).toEqual([one.id]);
    await passed(IDLE_MS - 600);
    expect(made[0].bridge.stop).not.toHaveBeenCalled();
    await passed(600);
    expect(made[0].bridge.stop).toHaveBeenCalledOnce();
    await passed(IDLE_MS * 2);
    expect(made).toHaveLength(1);
  });

  it.each([
    ["had spoken", true, EVENT_TIMEOUT_MS],
    ["had not spoken yet", false, OPENING_MS],
  ])("opens for an event and asks the new page once, which %s", async (_how, heard, within) => {
    await asleep([hearer()]);
    page.heard = heard;

    act(saved);
    await passed(0);

    expect(made).toHaveLength(1);
    expect(made[0].call.mock.calls).toEqual([["events.changed", changed, within]]);
  });

  it("stays asleep when what was saved is out of its reach", async () => {
    await asleep([hearer()]);

    act(() => savedFor("another"));
    await passed(0);

    expect(made).toHaveLength(0);
  });

  const moments = [
    [
      "before the window drew that it left",
      (reach: () => void) => {
        vi.advanceTimersByTime(1);
        reach();
      },
    ],
    [
      "once the window drew that it left and before its page was closed",
      (reach: () => void) => {
        drawn.next = reach;
        vi.advanceTimersByTime(1);
      },
    ],
  ] as const;

  it.each(moments)("does not lose an event that comes %s", async (_when, leaving) => {
    await asleep([hearer()]);
    act(saved);
    await passed(0);
    const first = made[0];
    first.call.mockClear();
    await passed(IDLE_MS - 1);
    expect(first.bridge.stop).not.toHaveBeenCalled();
    const reach = vi.fn(saved);

    act(() => leaving(reach));
    await passed(0);

    expect(reach).toHaveBeenCalledOnce();
    expect(events()).toHaveLength(1);
    expect(events()[0].bridge.stop).not.toHaveBeenCalled();
  });

  it.each(moments)("answers a command run %s", async (_when, leaving) => {
    await asleep([plugin("one")]);
    act(() => void runCommand("one", { command: "run" }));
    await passed(0);
    await passed(IDLE_MS - 1);
    expect(made[0].bridge.stop).not.toHaveBeenCalled();
    let said: Promise<unknown> = Promise.resolve();
    const reach = vi.fn(() => {
      said = runCommand("one", { command: "run" });
      said.catch(() => undefined);
    });

    act(() => leaving(reach));
    await passed(0);

    expect(reach).toHaveBeenCalledOnce();
    await expect(said).resolves.toBe("done");
    expect(made[made.length - 1]?.bridge.stop).not.toHaveBeenCalled();
  });

  it("is told an event once while its page is open, by the window and not by the frame", async () => {
    await hosting([hearer(), hearer("awake", { sleeps: false })]);

    act(saved);
    await passed(0);

    const asked = vi.mocked(mountPlugin).mock.calls.map(([, one]) => [one.id, one.hears]);
    expect(asked).toEqual([
      ["one", undefined],
      ["awake", ["docs"]],
    ]);
    expect(events().map((one) => one.id)).toEqual(["one"]);
  });

  it("is told what came before its turn at start once its page opens", async () => {
    page.heard = false;
    await hosting([hearer("first"), hearer("second")], 100);
    expect(made.map((one) => one.id)).toEqual(["first"]);

    act(saved);
    await passed(3_000);

    expect(made.map((one) => one.id)).toEqual(["first", "second"]);
    expect(made[1].call.mock.calls).toEqual([["events.changed", changed, OPENING_MS]]);
  });

  it.each([
    ["one that hears", hearer(), 1],
    ["one with rows in the sidebar", planter(), 1],
    ["one with commands alone", plugin("plain"), 0],
  ])("wakes for another language, without ceasing to hear: %s", async (_who, one, opens) => {
    const before = tongueNow().split("|")[1];
    await asleep([one]);
    const listening = theHall().listening;
    vi.mocked(pluginsHear).mockClear();

    try {
      await act(async () => adopt("fr"));
      await passed(0);

      expect(made).toHaveLength(opens);
      expect(theHall().listening).toBe(listening);
      expect(pluginsHear).not.toHaveBeenCalled();
    } finally {
      await act(async () => adopt(before));
    }
  });

  it.each([
    ["another grant", { granted: ["ui.commands", "ui.views"] }],
    ["another version", { print: "two" }],
  ])("opens again with %s while it sleeps", async (_what, over) => {
    await asleep([hearer()]);

    await relisted([hearer("one", over)]);

    expect(made).toHaveLength(1);
  });

  it("stays asleep when the very same list is set anew", async () => {
    await asleep([hearer(), planter()]);

    await relisted([hearer(), planter()]);

    expect(made).toHaveLength(0);
  });

  it("opens again once turned off and on", async () => {
    await asleep([planter()]);

    await relisted([]);
    await relisted([planter()]);

    expect(made).toHaveLength(1);
  });

  it("stops being heard for once it leaves the list", async () => {
    await asleep([hearer()]);
    expect(theHall().listening).toBe(1);

    await relisted([]);
    act(saved);
    await passed(CALL_TIMEOUT_MS);

    expect(theHall().listening).toBe(0);
    expect(made).toHaveLength(0);
  });

  it("stops being heard for once the window is taken away", async () => {
    const view = await asleep([hearer()]);
    expect(theHall().listening).toBe(1);

    view.unmount();

    expect(theHall().listening).toBe(0);
  });
});

const settled = (id: string) => {
  for (const one of told.get("pluginSettings") ?? []) one({ payload: id });
};
const owning = ["ui.commands", "settings.own"];
const owners = () => [hearer("one", { granted: owning }), hearer("two", { granted: owning })];
const tellings = [
  ["a change of its settings", settled],
  ["a permission of the system coming back", tellsChange],
] as const;

describe.each(tellings)("a sleeping page and %s", (_what, tell) => {
  it.each([
    ["one that hears", owners(), "two"],
    [
      "one with rows in the sidebar",
      [planter("tree", { granted: ["ui.trees", "settings.own"] })],
      "tree",
    ],
  ])("wakes the closed page of that plugin alone: %s", async (_who, list, id) => {
    await asleep(list);

    act(() => tell(id));
    await passed(0);

    expect(made.map((one) => one.id)).toEqual([id]);
  });

  it("wakes nothing for one with commands alone", async () => {
    await asleep([plugin("one", { granted: owning })]);

    act(() => tell("one"));
    await passed(0);

    expect(made).toHaveLength(0);
  });

  it.each([
    ["it left the list", () => relisted([])],
    ["the window was taken away", (view: { unmount: () => void }) => view.unmount()],
  ])("wakes nothing once %s, and no listener is left", async (_when, leave) => {
    const view = await asleep(owners());

    await leave(view);
    await passed(0);
    act(() => tell("one"));
    await passed(0);

    expect(made).toHaveLength(0);
    expect(told.get("pluginSettings")?.size ?? 0).toBe(0);
  });

  it("only keeps an open page longer", async () => {
    await hosting([hearer("one", { granted: owning })]);
    await passed(IDLE_MS - 1_000);

    act(() => tell("one"));
    await passed(IDLE_MS - 1);

    expect(made).toHaveLength(1);
    expect(made[0].bridge.stop).not.toHaveBeenCalled();
    await passed(1);
    expect(made[0].bridge.stop).toHaveBeenCalledOnce();
  });
});

describe("a change of settings for a plugin not let have its own", () => {
  it("wakes nothing", async () => {
    await asleep([hearer()]);

    act(() => settled("one"));
    await passed(0);

    expect(made).toHaveLength(0);
    expect(told.get("pluginSettings")?.size ?? 0).toBe(0);
  });
});
