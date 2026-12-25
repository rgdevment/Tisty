import { act, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import App from "../App";
import type { Found, Snapshot, Task } from "../core";

Object.defineProperty(window, "innerWidth", { configurable: true, value: 1440 });

const ipc = vi.hoisted(() => ({
  search: (): Promise<unknown> => Promise.resolve(null),
  searches: 0,
}));
const bus = vi.hoisted(() => ({
  heard: new Map<string, Set<(said: { payload: unknown }) => void>>(),
}));

vi.mock("@tauri-apps/api/core", async () => ({
  invoke: (await import("./opened")).opening((cmd: string) => {
    switch (cmd) {
      case "settle_in":
        return Promise.resolve({ ran: false, brought: false, agrees: true });
      case "docs":
        return Promise.resolve({ folders: [], docs: [] });
      case "sync_state":
        return Promise.resolve({ asked: true });
      case "snapshot":
        return Promise.resolve(shot());
      case "plugins_open":
      case "officials_went":
      case "plugin_captures":
      case "plugin_runs":
        return Promise.resolve([]);
      case "search":
        ipc.searches += 1;
        return ipc.search();
      default:
        return Promise.resolve(null);
    }
  }),
}));
vi.mock("@tauri-apps/api/event", () => ({
  listen: (named: string, fn: (said: { payload: unknown }) => void) => {
    const all = bus.heard.get(named) ?? new Set();
    bus.heard.set(named, all.add(fn));
    return Promise.resolve(() => all.delete(fn));
  },
  emit: () => Promise.resolve(),
}));
vi.mock("@tauri-apps/api/webview", () => ({
  getCurrentWebview: () => ({ onDragDropEvent: () => Promise.resolve(() => {}) }),
}));
vi.mock("@tauri-apps/api/window", () => ({
  getCurrentWindow: () => ({
    minimize: () => Promise.resolve(),
    toggleMaximize: () => Promise.resolve(),
    close: () => Promise.resolve(),
  }),
}));

const task = (id: string, title: string): Task => ({
  id,
  title,
  status: "open",
  priority: "unset",
  order: id,
  steps: [],
  log: [],
  volume: {},
});

const shot = (): Snapshot => ({
  tasks: [task("01Z", "something else")],
  total: 1,
  soonest: {},
  ahead: [],
  routines: [],
  lists: [],
  tags: [],
  counts: {},
  locale: "en",
  agents: {},
});

const answer = (titles: string[], paper = "Watering"): Found => ({
  tasks: titles.map((title, at) => task(`01T${at}`, title)),
  papers: [{ id: "mac0-0002", title: paper, line: "the hose", archived: false }],
  total: titles.length,
});

const held = () => {
  let land: (found: Found) => void = () => {};
  const waiting = new Promise<Found>((done) => {
    land = done;
  });
  return { waiting, land: (found: Found) => act(async () => land(found)) };
};

const pass = (ms: number) => act(() => vi.advanceTimersByTimeAsync(ms));
const told = (named = "stirred") =>
  act(async () => {
    for (const fn of bus.heard.get(named) ?? []) fn({ payload: null });
  });
const field = () => screen.getByRole<HTMLInputElement>("textbox", { name: /search tasks/i });

const searching = async (words: string) => {
  render(<App />);
  await pass(1000);
  field().focus();
  fireEvent.change(field(), { target: { value: words } });
  await pass(500);
  ipc.searches = 0;
};

beforeEach(() => {
  vi.useFakeTimers({ shouldAdvanceTime: false });
  localStorage.clear();
  bus.heard.clear();
  ipc.search = () => Promise.resolve(answer(["water the garden"]));
});

afterEach(() => {
  vi.useRealTimers();
});

describe("an open search when something changes outside the window", () => {
  it.each(["stirred", "carried", "jotted", "captured"])(
    "shows the new title of a task and of a document once the window hears %s",
    async (word) => {
      await searching("hose");
      expect(screen.getByText("water the garden")).toBeTruthy();

      ipc.search = () => Promise.resolve(answer(["mend the garden"], "Hoses"));
      await told(word);
      await pass(500);

      expect(screen.getByText("mend the garden")).toBeTruthy();
      expect(screen.getByText("Hoses")).toBeTruthy();
      expect(screen.queryByText("water the garden")).toBeNull();
    },
  );

  it("keeps the rows, the words and the focus while it asks again", async () => {
    await searching("hose");
    const again = held();
    ipc.search = () => again.waiting;

    await told();
    await pass(500);

    expect(ipc.searches).toBe(1);
    expect(screen.getByText("water the garden")).toBeTruthy();
    await again.land(answer(["mend the garden"]));
    expect(screen.getByText("mend the garden")).toBeTruthy();
    expect(field().value).toBe("hose");
    expect(document.activeElement).toBe(field());
  });

  it("never lets an older answer cover a newer one", async () => {
    await searching("hose");
    const [older, newer] = [held(), held()];
    ipc.search = () => older.waiting;
    await told();
    await pass(500);
    ipc.search = () => newer.waiting;
    await told();
    await pass(500);

    await newer.land(answer(["the newest"]));
    await older.land(answer(["the oldest"]));

    expect(screen.getByText("the newest")).toBeTruthy();
    expect(screen.queryByText("the oldest")).toBeNull();
  });

  it("asks once for many changes in one breath", async () => {
    await searching("hose");

    for (let at = 0; at < 5; at += 1) await told();
    await pass(1000);

    expect(ipc.searches).toBe(1);
  });

  it("asks nothing without words", async () => {
    await searching("hose");
    fireEvent.change(field(), { target: { value: "" } });
    await pass(500);

    await told();
    await pass(1000);

    expect(ipc.searches).toBe(0);
  });

  it.each([
    ["after it", false],
    ["while it asks again", true],
  ])("does not bring an archive search back over a layer chosen %s", async (_when, asking) => {
    render(<App />);
    await pass(1000);
    fireEvent.click(screen.getByRole("button", { name: /^archive/i }));
    await pass(500);
    const archive = screen.getByRole("textbox", { name: /archive/i });
    fireEvent.change(archive, { target: { value: "hose" } });
    await pass(500);
    expect(screen.getByText("water the garden")).toBeTruthy();

    const layers = screen.getByRole("group", { name: /^reading$/i });
    if (asking) {
      await told();
      await pass(250);
    }
    fireEvent.click(layers.querySelectorAll("button")[1]);
    if (!asking) await told();
    await pass(1000);

    expect(screen.queryByText("water the garden")).toBeNull();
  });

  it("keeps the palette on the chosen task when another lands above it", async () => {
    ipc.search = () => Promise.resolve(answer(["water the garden", "mend the fence"]));
    render(<App />);
    await pass(1000);
    fireEvent.keyDown(window, { key: "p", ctrlKey: true });
    await pass(100);
    const words = screen.getByRole("combobox");
    fireEvent.change(words, { target: { value: "hose" } });
    await pass(500);
    fireEvent.keyDown(words, { key: "ArrowDown" });
    const chosen = () => screen.getByRole("option", { selected: true }).textContent;
    expect(chosen()).toContain("mend the fence");

    const now = answer(["water the garden", "mend the old fence"]);
    now.tasks.unshift(task("01N", "a new one"));
    ipc.search = () => Promise.resolve(now);
    await told();
    await pass(1000);

    expect(screen.getByText("a new one")).toBeTruthy();
    expect(chosen()).toContain("mend the old fence");
  });
});
