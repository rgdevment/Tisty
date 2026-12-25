import { render } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";
import type { Snapshot } from "../core";
import { type Desk, type DeskActs, deskOf, useDeskActsHeld } from "../desk";

const invoke = vi.hoisted(() => vi.fn((..._: unknown[]) => Promise.resolve(null)));
vi.mock("@tauri-apps/api/core", () => ({ invoke }));

const stand = (given: Record<string, unknown> = {}) => {
  const base: Record<string, unknown> = {
    tight: false,
    error: null,
    selected: undefined,
    mode: "side",
    found: null,
    docRoom: 1272,
    afoot: false,
    showing: null,
    held: undefined,
    greet: false,
    leaving: false,
    torn: false,
    asked: false,
    asking: false,
    marking: false,
    chosen: { named: "docs" },
    carries: { current: null },
    papers: { folders: [], docs: [] },
    board: null,
    acted: { current: null },
    parcels: { asking: false },
    ...given,
  };
  const spies = new Map<string, ReturnType<typeof vi.fn>>();
  return new Proxy(base, {
    get: (target, key: string) => {
      if (key in target) return target[key];
      if (!spies.has(key)) spies.set(key, vi.fn());
      return spies.get(key);
    },
  }) as unknown as Parameters<typeof deskOf>[0];
};

const data = (more: Record<string, unknown> = {}) =>
  ({
    tasks: [],
    wholes: { a: 1 },
    standings: {},
    paces: {},
    held_up: {},
    ...more,
  }) as unknown as Snapshot;

describe("going to the brain by its plugin's entry", () => {
  const brain = { named: "plugin", plugin: "brainsty", view: "brainsty" } as const;
  const gone = (given: Record<string, unknown>) => {
    const setChosen = vi.fn();
    deskOf(stand({ setChosen, ...given }), data()).choose(brain);
    return setChosen.mock.calls;
  };

  it("opens beside the document in front, and knows where to go back", () => {
    const chosen = { named: "docs", doc: "notes" };
    expect(gone({ chosen })).toEqual([
      [{ named: "brainsty", near: "notes", besideTask: undefined, before: chosen }],
    ]);
  });

  it("opens beside the task that is open, before the document", () => {
    const chosen = { named: "docs", doc: "notes" };
    expect(gone({ chosen, selected: "T1" })).toEqual([
      [{ named: "brainsty", near: "T1", besideTask: "T1", before: chosen }],
    ]);
  });

  it("stays where it is when the brain is already open", () => {
    expect(gone({ chosen: { named: "brainsty" } })).toEqual([]);
  });

  it("opens any other plugin's view beside the same, and knows where to go back", () => {
    const setChosen = vi.fn();
    const setCameFrom = vi.fn();
    const other = { named: "plugin", plugin: "board", view: "main" } as const;
    const chosen = { named: "docs", doc: "notes" };
    deskOf(stand({ setChosen, setCameFrom, chosen, selected: "T1" }), data()).choose(other);
    expect(setChosen.mock.calls).toEqual([
      [{ ...other, near: "T1", besideTask: "T1", before: chosen }],
    ]);
    expect(setCameFrom).not.toHaveBeenCalled();
  });

  it("keeps the way back of each view when one is opened over another", () => {
    const setChosen = vi.fn();
    const document = { named: "docs", doc: "notes" } as const;
    const first = { named: "plugin", plugin: "board", view: "main", before: document } as const;
    const next = { named: "plugin", plugin: "gantt", view: "main" } as const;
    deskOf(stand({ setChosen, chosen: first }), data()).choose(next);
    expect(setChosen.mock.lastCall?.[0].before).toEqual(first);
  });

  it("stays where it is when that view is already open, and goes to another one of its plugin", () => {
    const setChosen = vi.fn();
    const chosen = { named: "plugin", plugin: "board", view: "main", near: "notes" } as const;
    const desk = deskOf(stand({ setChosen, chosen }), data());
    desk.choose({ named: "plugin", plugin: "board", view: "main" });
    expect(setChosen).not.toHaveBeenCalled();
    desk.choose({ named: "plugin", plugin: "board", view: "week" });
    expect(setChosen).toHaveBeenCalledTimes(1);
  });
});

describe("the maps the desk gives back", () => {
  it("gives the same wholes for the same answers", () => {
    const answer = data();

    const first = deskOf(stand(), answer);
    const second = deskOf(stand(), answer);

    expect(second.wholes).toBe(first.wholes);
    expect(second.standings).toBe(first.standings);
    expect(second.paces).toBe(first.paces);
    expect(second.heldUp).toBe(first.heldUp);
  });

  it("gives a new map once the answer is another one", () => {
    const first = deskOf(stand(), data());
    const second = deskOf(stand(), data());

    expect(second.wholes).not.toBe(first.wholes);
    expect(second.wholes).toEqual(first.wholes);
  });

  it("merges the found answer over the held one, and gives it back for the same pair", () => {
    const answer = data();
    const found = { tasks: [], wholes: { b: 2 } };

    const first = deskOf(stand({ found }), answer);
    const second = deskOf(stand({ found }), answer);

    expect(first.wholes).toEqual({ a: 1, b: 2 });
    expect(second.wholes).toBe(first.wholes);
  });
});

const Probe = ({
  desk,
  state,
  out,
}: {
  desk: Desk | null;
  state: Parameters<typeof useDeskActsHeld>[0];
  out: DeskActs[];
}) => {
  out.push(useDeskActsHeld(state, desk));
  return null;
};

describe("the desk's hands", () => {
  it("is the same object across renders", () => {
    const state = stand();
    const out: DeskActs[] = [];
    const { rerender } = render(<Probe desk={deskOf(state, data())} state={state} out={out} />);

    rerender(<Probe desk={deskOf(state, data())} state={state} out={out} />);

    expect(out[1]).toBe(out[0]);
  });

  it("reaches the latest desk's functions on every call", () => {
    const state = stand();
    const out: DeskActs[] = [];
    const first = { act: vi.fn() } as unknown as Desk;
    const second = { act: vi.fn() } as unknown as Desk;
    const { rerender } = render(<Probe desk={first} state={state} out={out} />);

    rerender(<Probe desk={second} state={state} out={out} />);
    (out[0].act as (...args: unknown[]) => void)("x", 2);

    expect(first.act).not.toHaveBeenCalled();
    expect(second.act).toHaveBeenCalledWith("x", 2);
  });

  it("does nothing, without failing, while there is no desk", () => {
    const out: DeskActs[] = [];
    render(<Probe desk={null} state={stand()} out={out} />);

    expect(() => (out[0].setMenu as (...args: unknown[]) => void)(null)).not.toThrow();
  });
});

describe("the menu of what a plugin put in the sidebar", () => {
  it("opens the window of that plugin, or hides the entry", () => {
    const state = stand();
    const desk = deskOf(state, data());

    desk.pluginViewMenu(
      { plugin: { id: "acme.tidy", name: "Tidy" }, item: { id: "board", title: "Board" } } as never,
      { x: 1, y: 2 },
    );

    const { choices } = vi.mocked(state.setMenu).mock.calls[0][0] as {
      choices: { key: string; onPick: () => void }[];
    };
    expect(choices.map((one) => one.key)).toEqual(["configure", "hide"]);
    choices[0].onPick();
    expect(invoke).toHaveBeenCalledWith("plugin_configure", { id: "acme.tidy" });
  });
});
