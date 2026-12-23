import { act, cleanup, fireEvent, render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import type { OpenPlugin } from "tisty-api";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { AGENTS_ICON, AGENTS_NAME } from "../agentsSync";
import type { Filed, Folded, Papers } from "../core";

const made = vi.hoisted(() => [] as { stop: ReturnType<typeof vi.fn> }[]);

vi.mock("@tauri-apps/api/core", () => ({
  invoke: () => Promise.reject(new Error("no core")),
}));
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
}));
vi.mock("../plugins/frame", async (original) => {
  const real = await original<typeof import("../plugins/frame")>();
  return {
    ...real,
    mountPlugin: vi.fn((into: HTMLElement) => {
      const frame = document.createElement("iframe");
      into.append(frame);
      const bridge = { heard: true, stopped: false, stop: vi.fn(), call: vi.fn(async () => null) };
      made.push({ stop: bridge.stop });
      return { frame, bridge, stop: bridge.stop, loaded: true };
    }),
  };
});

import { nearCard } from "../plugins/cards";
import { setOpen } from "../plugins/host";
import { IDLE_MS, setWaker } from "../plugins/onDemand";
import PluginHost from "../plugins/PluginHost";
import Folder from "../ui/Folder";
import Tree from "../ui/Tree";

const folder = (id: string, name: string, over: Partial<Folded> = {}): Folded => ({
  id,
  name,
  parent: null,
  icon: null,
  color: null,
  holds: 1,
  archived: false,
  away: false,
  ...over,
});
const folders = [
  folder("agents", AGENTS_NAME, { icon: AGENTS_ICON }),
  folder("inner", "house", { parent: "agents" }),
  folder("work", "work"),
];
const doc = (id: string, title: string, where: string | null): Filed => ({
  id,
  file: `a3f1-${id}`,
  title,
  folder: where,
  archived: false,
  away: false,
});
const docs = [
  doc("0001", "Ruled", "agents"),
  doc("0002", "Nested", "inner"),
  doc("0003", "Outside", "work"),
  doc("0004", "Unfiled", null),
];
const papers: Papers = { folders, docs };

const plugin = (id: string, over: Partial<OpenPlugin> = {}): OpenPlugin => ({
  id,
  name: `Name of ${id}`,
  contributes: {
    commands: [{ id: "run", title: "Run" }],
    views: [],
    bars: [],
    blocks: [],
    cards: [{ id: "card" }],
  } as unknown as OpenPlugin["contributes"],
  granted: ["ui.commands", "ui.cards"],
  sleeps: true,
  ...over,
});

const woken = vi.fn();

const spying = (list: readonly OpenPlugin[] = [plugin("cards")]) => {
  setOpen(list);
  setWaker(woken);
};

beforeEach(() => {
  made.length = 0;
  woken.mockClear();
});
afterEach(() => {
  cleanup();
  setWaker(null);
  setOpen(null);
});

describe("reaching for a document", () => {
  it.each([
    ["in the Agents folder", "agents"],
    ["in a folder inside it", "inner"],
  ])("wakes each plugin that brings cards, for one %s", (_where, where) => {
    spying([plugin("cards"), plugin("more")]);

    nearCard({ folder: where }, folders);

    expect(woken.mock.calls).toEqual([["cards"], ["more"]]);
  });

  it.each([
    ["in another folder", "work"],
    ["in no folder", null],
  ])("wakes nobody for one %s", (_where, where) => {
    spying();

    nearCard({ folder: where }, folders);

    expect(woken).not.toHaveBeenCalled();
  });

  it.each([
    ["declares none", { contributes: { commands: [], views: [], bars: [], blocks: [] } }],
    ["was not let show its own", { granted: ["ui.commands"] }],
  ])("does not wake a plugin that %s", (_why, over) => {
    spying([plugin("plain", over)]);

    nearCard({ folder: "agents" }, folders);

    expect(woken).not.toHaveBeenCalled();
  });
});

const unfoldAll = () => {
  for (let round = 0; round < 4; round += 1) {
    const shut = screen.queryAllByRole("button", { name: /^Open / });
    if (shut.length === 0) return;
    for (const one of shut) fireEvent.click(one);
  }
};
const treeRow = (title: string) => screen.getByRole("button", { name: title });

const inTree = () => {
  spying();
  render(<Tree papers={papers} onOpen={vi.fn()} onFile={vi.fn()} onHere={vi.fn()} />);
  unfoldAll();
  woken.mockClear();
};
const inFolder = (which: string) => {
  spying();
  render(
    <Folder
      folder={folders.find((one) => one.id === which) as Folded}
      folders={folders}
      docs={docs}
      onOpen={vi.fn()}
      onHere={vi.fn()}
      onMenu={vi.fn()}
      onDocMenu={vi.fn()}
    />,
  );
  woken.mockClear();
};
const folderRow = (title: string) => screen.getByRole("button", { name: new RegExp(title) });

const pointed = (row: HTMLElement) => userEvent.setup().hover(row);
const tabbedTo = async (row: HTMLElement) => {
  const user = userEvent.setup();
  for (let step = 0; step < 40 && document.activeElement !== row; step += 1) await user.tab();
  expect(document.activeElement).toBe(row);
};
const arrowedTo = async (row: HTMLElement) => {
  const user = userEvent.setup();
  act(() => document.querySelector<HTMLElement>('[data-row][tabindex="0"]')?.focus());
  for (let step = 0; step < 20 && document.activeElement !== row; step += 1)
    await user.keyboard("{ArrowDown}");
  expect(document.activeElement).toBe(row);
};

describe("a document row of the sidebar", () => {
  it.each([
    ["the pointer comes over it", pointed],
    ["the keyboard reaches it", arrowedTo],
  ])("wakes the plugin with cards once %s", async (_how, reach) => {
    inTree();

    await reach(treeRow("Nested"));

    expect(woken).toHaveBeenCalledWith("cards");
  });

  it("wakes nobody for a document outside the Agents folder", async () => {
    inTree();

    await pointed(treeRow("Outside"));
    act(() => treeRow("Outside").focus());

    expect(woken).not.toHaveBeenCalled();
  });
});

describe("a document row of a folder page", () => {
  it.each([
    ["the pointer comes over it", pointed],
    ["the keyboard reaches it", tabbedTo],
  ])("wakes the plugin with cards once %s", async (_how, reach) => {
    inFolder("inner");

    await reach(folderRow("Nested"));

    expect(woken).toHaveBeenCalledWith("cards");
  });

  it("wakes nobody for a document outside the Agents folder", async () => {
    inFolder("work");

    await pointed(folderRow("Outside"));
    await tabbedTo(folderRow("Outside"));

    expect(woken).not.toHaveBeenCalled();
  });
});

describe("a sleeping page with a card to draw", () => {
  const passed = (ms: number) => act(() => vi.advanceTimersByTimeAsync(ms));

  beforeEach(() => {
    vi.useFakeTimers();
  });
  afterEach(() => {
    cleanup();
    vi.useRealTimers();
  });

  it("opens as a document of the Agents folder is reached for, and closes a minute after", async () => {
    render(<PluginHost load={() => Promise.resolve([plugin("cards")])} />);
    await passed(100);
    expect(made).toHaveLength(0);

    act(() => nearCard({ folder: "agents" }, folders));
    await passed(0);

    expect(made).toHaveLength(1);
    await passed(IDLE_MS - 1);
    expect(made[0]?.stop).not.toHaveBeenCalled();
    await passed(1);
    expect(made[0]?.stop).toHaveBeenCalledOnce();
  });
});
