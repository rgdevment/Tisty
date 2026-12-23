import { act, cleanup, render, screen } from "@testing-library/react";
import type { PluginBarItem } from "tisty-api";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { Contributes, OpenPlugin } from "../api/pluginOpened";
import type { ItemNow, Seen } from "../api/plugins";
import { setOpen, setRunner } from "../plugins/host";
import { countSaid, forgetItems, readItems, shownViewsOf } from "../plugins/items";
import {
  barChoices,
  dropWaiting,
  SEEN_WITHIN_MS,
  viewChoices,
  withBars,
} from "../plugins/pluginChoices";
import SidePluginViews from "../plugins/SidePluginViews";
import type { Choice } from "../ui/Menu";

const rust = vi.hoisted(() => ({
  items: (): Promise<unknown> => Promise.resolve([]),
  forgot: [] as unknown[],
  sees: (_at: unknown, _id: unknown): Promise<unknown> => Promise.resolve(null),
}));

vi.mock("@tauri-apps/api/core", () => ({
  invoke: (cmd: string, args?: { at?: string; id?: string }) => {
    if (cmd === "plugin_items") return rust.items();
    if (cmd === "plugin_items_forget") rust.forgot.push(args?.id);
    if (cmd === "plugin_sees") return rust.sees(args?.at, args?.id);
    return Promise.resolve(null);
  },
}));

const bar = (id: string, more: Partial<PluginBarItem> = {}): PluginBarItem => ({
  id,
  title: `Title ${id}`,
  where: "doc",
  command: "run",
  ...more,
});

const plugin = (id: string, more: Partial<Contributes> = {}): OpenPlugin => ({
  id,
  name: `Name ${id}`,
  contributes: {
    commands: [{ id: "run", title: "Run" }],
    views: [],
    bars: [],
    blocks: [],
    ...more,
  },
  granted: ["ui.commands", "ui.bars", "ui.views"],
});

const BOARD = { id: "main", title: "Board", icon: "kanban", entry: "board.html" };

const seen = (by: Seen["by"], more: Partial<Seen> = {}): Seen => ({
  locked: false,
  archived: false,
  by,
  ...more,
});

const said = (id: string, more: Partial<ItemNow>, kind: ItemNow["kind"] = "bar"): ItemNow => ({
  plugin: "alpha",
  kind,
  id,
  hidden: false,
  disabled: false,
  active: false,
  count: 0,
  ...more,
});

const say = (...items: ItemNow[]) => {
  rust.items = () => Promise.resolve(items);
  return act(() => readItems());
};

const failWith = vi.fn();
const runner = vi.fn(() => Promise.resolve(null));
const ids = (all: Choice[]) => all.map((one) => one.key.split(":")[2]);
const onDoc = (now: Seen) => barChoices("doc", now, { doc: "f-1" }, failWith);

beforeEach(async () => {
  failWith.mockReset();
  runner.mockClear();
  setRunner(runner);
  await say();
});

afterEach(() => {
  cleanup();
  setOpen(null);
  setRunner(null);
});

describe("the options of a plugin in a menu", () => {
  it("go under the name of their plugin with their own icon, or a puzzle piece", () => {
    setOpen([plugin("alpha", { bars: [bar("send", { icon: "network" }), bar("plain")] })]);
    const all = onDoc(seen({ alpha: "doc" }));
    expect(all.map((one) => [one.label, one.glyph, one.group])).toEqual([
      ["Title send", "network", "Name alpha"],
      ["Title plain", "puzzle", "Name alpha"],
    ]);
  });

  it("show only where the plugin may read what the menu opened on", () => {
    setOpen([plugin("alpha", { bars: [bar("a")] }), plugin("beta", { bars: [bar("b")] })]);
    expect(ids(onDoc(seen({ beta: "doc" })))).toEqual(["b"]);
    expect(onDoc(seen({}))).toEqual([]);
  });

  it("wait for the type, the lock and the archive they name", () => {
    setOpen([
      plugin("alpha", {
        bars: [
          bar("cards", { when: { types: ["alpha/card", "ideas"] } }),
          bar("open", { when: { locked: false } }),
          bar("shut", { when: { locked: true } }),
          bar("kept", { when: { archived: true } }),
          bar("both", { when: { types: ["doc"], archived: false } }),
          bar("always"),
        ],
      }),
    ]);
    expect(ids(onDoc(seen({ alpha: "doc" })))).toEqual(["open", "both", "always"]);
    expect(ids(onDoc(seen({ alpha: "alpha/card" })))).toEqual(["cards", "open", "always"]);
    expect(ids(onDoc(seen({ alpha: "doc" }, { locked: true, archived: true })))).toEqual([
      "shut",
      "kept",
      "always",
    ]);
  });

  it("wear what the plugin changed of them while it runs", async () => {
    setOpen([
      plugin("alpha", {
        bars: [bar("off", { reason: "No board is open" }), bar("gone"), bar("lit")],
      }),
    ]);
    await say(
      said("off", { disabled: true }),
      said("gone", { hidden: true }),
      said("lit", { active: true, count: 1200 }),
    );
    const [off, lit] = onDoc(seen({ alpha: "doc" }));
    expect(off).toMatchObject({ label: "Title off", hint: "No board is open" });
    off.onPick?.();
    expect(failWith).toHaveBeenCalledWith("No board is open");
    expect(runner).not.toHaveBeenCalled();
    expect(lit).toMatchObject({ label: "Title lit", on: true, mark: "999+" });
    lit.onPick?.();
    expect(runner).toHaveBeenCalledWith("alpha", { doc: "f-1", command: "run" });
  });

  it("on its own entry are those of that plugin alone, told which entry", () => {
    const mine = { views: [BOARD], bars: [bar("tidy", { where: "view" as const })] };
    setOpen([plugin("alpha", mine), plugin("beta", mine)]);
    const all = viewChoices("alpha", "main", failWith);
    expect(all.map((one) => one.key)).toEqual(["plugin:alpha:tidy"]);
    all[0].onPick?.();
    expect(runner).toHaveBeenCalledWith("alpha", { view: "main", command: "run" });
  });
});

describe("opening a menu plugins add to", () => {
  const open = vi.fn();
  beforeEach(() => open.mockReset());

  it("asks Rust nothing and opens at once when no plugin adds to it", () => {
    rust.sees = vi.fn();
    setOpen([plugin("alpha", { bars: [bar("a")] })]);
    withBars("folder", "F1", { folder: "F1" }, failWith, open);
    expect(open).toHaveBeenCalledWith([]);
    expect(rust.sees).not.toHaveBeenCalled();
  });

  it("opens with theirs once Rust says who may read it", async () => {
    rust.sees = vi.fn(() => Promise.resolve(seen({ alpha: null })));
    setOpen([plugin("alpha", { bars: [bar("a", { where: "folder" })] })]);
    withBars("folder", "F1", { folder: "F1" }, failWith, open);
    await vi.waitFor(() => expect(open).toHaveBeenCalledTimes(1));
    expect(rust.sees).toHaveBeenCalledWith("folder", "F1");
    expect(ids(open.mock.calls[0][0])).toEqual(["a"]);
  });

  it("still opens, without theirs, when Rust does not answer for it", async () => {
    rust.sees = () => Promise.reject(new Error("gone"));
    setOpen([plugin("alpha", { bars: [bar("a")] })]);
    withBars("doc", "f-1", { doc: "f-1" }, failWith, open);
    await vi.waitFor(() => expect(open).toHaveBeenCalledWith([]));
  });

  it("opens without theirs when Rust is busy, and never twice", async () => {
    vi.useFakeTimers();
    try {
      let answer: (now: Seen) => void = () => {};
      rust.sees = () => new Promise((ready) => (answer = ready as (now: Seen) => void));
      setOpen([plugin("alpha", { bars: [bar("a")] })]);
      withBars("doc", "f-1", { doc: "f-1" }, failWith, open);
      await vi.advanceTimersByTimeAsync(SEEN_WITHIN_MS - 1);
      expect(open).not.toHaveBeenCalled();
      await vi.advanceTimersByTimeAsync(1);
      expect(open).toHaveBeenCalledWith([]);
      answer(seen({ alpha: "doc" }));
      await vi.runAllTimersAsync();
      expect(open).toHaveBeenCalledTimes(1);
    } finally {
      vi.useRealTimers();
    }
  });

  it("opens only the last one asked for", async () => {
    const answers: ((now: Seen) => void)[] = [];
    rust.sees = () => new Promise((ready) => answers.push(ready as (now: Seen) => void));
    setOpen([plugin("alpha", { bars: [bar("a")] })]);
    const first = vi.fn();
    withBars("doc", "f-1", { doc: "f-1" }, failWith, first);
    withBars("doc", "f-2", { doc: "f-2" }, failWith, open);
    answers[1](seen({ alpha: "doc" }));
    answers[0](seen({ alpha: "doc" }));
    await vi.waitFor(() => expect(open).toHaveBeenCalledTimes(1));
    expect(first).not.toHaveBeenCalled();
  });
});

describe("a menu opened while another waits", () => {
  it("is not replaced by the one that waited", async () => {
    setOpen([plugin("alpha", { bars: [bar("send")] })]);
    let answer = (_now: Seen) => {};
    rust.sees = () => new Promise<Seen>((ready) => (answer = ready));
    const open = vi.fn();
    withBars("doc", "f-1", { doc: "f-1" }, failWith, open);
    dropWaiting();
    await act(async () => answer(seen({ alpha: "doc" })));
    expect(open).not.toHaveBeenCalled();
  });
});

describe("the entry of a plugin in the sidebar", () => {
  it("shows its count and goes out of sight when the plugin says so", async () => {
    setOpen([plugin("alpha", { views: [BOARD] })]);
    render(<SidePluginViews chosen={{ named: "tasks" }} onChoose={() => {}} />);
    await say(said("main", { count: 3 }, "view"));
    expect(screen.getByRole("button").textContent?.trim()).toBe("Board3");
    expect(screen.getByTitle("Board · Name alpha · 3")).toBeTruthy();
    await say(said("main", { hidden: true }, "view"));
    expect(screen.queryByRole("button")).toBeNull();
  });

  it("leaves the palette with it", async () => {
    const all = [plugin("alpha", { views: [BOARD] })];
    expect(shownViewsOf(all)).toHaveLength(1);
    await say(said("main", { hidden: true }, "view"));
    expect(shownViewsOf(all)).toEqual([]);
  });

  it("keeps what it knew when Rust does not answer, and the last answer when two cross", async () => {
    await say(said("main", { hidden: true }, "view"));
    const all = [plugin("alpha", { views: [BOARD] })];
    rust.items = () => Promise.reject(new Error("gone"));
    await readItems();
    expect(shownViewsOf(all)).toEqual([]);

    let late: (items: ItemNow[]) => void = () => {};
    rust.items = () => new Promise((ready) => (late = ready));
    const old = readItems();
    rust.items = () => Promise.resolve([]);
    await readItems();
    late([said("main", { hidden: true }, "view")]);
    await old;
    expect(shownViewsOf(all)).toHaveLength(1);
  });
});

describe("a page that starts again", () => {
  it("leaves its entries as declared, in Rust and here", async () => {
    await say(said("main", { hidden: true }, "view"));
    rust.items = () => Promise.resolve([]);
    await forgetItems("alpha");
    expect(rust.forgot).toEqual(["alpha"]);
    expect(shownViewsOf([plugin("alpha", { views: [BOARD] })])).toHaveLength(1);
  });
});

describe("countSaid", () => {
  it("says nothing for none and stops at 999", () => {
    expect([undefined, 0, 1, 999, 1000].map(countSaid)).toEqual([
      undefined,
      undefined,
      "1",
      "999",
      "999+",
    ]);
  });
});
