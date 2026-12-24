import { act, renderHook } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import type { RelayRow } from "../relaying";
import { RELAY_HEARD, useRelayWaiting } from "../ui/pickingUp";

vi.mock("../featureFlags", async (real) => ({
  ...(await real<typeof import("../featureFlags")>()),
  PICK_UP_AND_RELAY: true,
}));
const bus = vi.hoisted(() => ({ heard: new Map<string, () => void>() }));
vi.mock("@tauri-apps/api/event", () => ({
  listen: (named: string, fn: () => void) => {
    bus.heard.set(named, fn);
    return Promise.resolve(() => bus.heard.delete(named));
  },
}));

const core = vi.hoisted(() => ({
  rows: [] as unknown,
  fails: false,
  queue: [] as Promise<unknown>[],
  relayCard: vi.fn(),
}));
vi.mock("../relaying", async (real) => ({
  ...(await real<typeof import("../relaying")>()),
  relayCard: () => {
    core.relayCard();
    return (
      core.queue.shift() ??
      (core.fails
        ? Promise.reject(new Error("nope"))
        : Promise.resolve(Array.isArray(core.rows) ? { rows: core.rows, older: 0 } : core.rows))
    );
  },
}));

const row = (at: string, task = at): RelayRow => ({
  task,
  title: "Ship it",
  list: null,
  at,
  client: null,
  place: { kind: "here" },
  done: 0,
  all: 0,
  next: null,
  stale: false,
  git: null,
  pending: false,
  old: false,
  passed: false,
});

const OLD = "2026-06-10T08:00:00Z";
const NEW = "2026-06-10T09:00:00Z";

const settle = () => act(() => Promise.resolve());
const mount = async (open = false) => {
  const view = renderHook(({ open }) => useRelayWaiting(open), { initialProps: { open } });
  await settle();
  await settle();
  return view;
};
const heard = async (name = "stirred") => {
  await act(async () => bus.heard.get(name)?.());
  await settle();
};

beforeEach(() => {
  localStorage.clear();
  bus.heard.clear();
  core.rows = [];
  core.fails = false;
  core.queue = [];
  core.relayCard.mockClear();
});

describe("the number waiting in Pick up", () => {
  it("is zero with nothing left by any agent", async () => {
    const { result } = await mount();

    expect(result.current).toBe(0);
  });

  it("counts every row when Pick up was never opened", async () => {
    core.rows = [row(OLD, "1"), row(NEW, "2")];

    const { result } = await mount();

    expect(result.current).toBe(2);
  });

  it("counts only the rows newer than the last look", async () => {
    localStorage.setItem("tisty.relaySeen", OLD);
    core.rows = [row(OLD, "1"), row(NEW, "2")];

    const { result } = await mount();

    expect(result.current).toBe(1);
  });

  it("goes to zero while open, marks what it saw and stays zero after closing", async () => {
    core.rows = [row(OLD, "1"), row(OLD, "2")];
    const { result, rerender } = await mount();
    expect(result.current).toBe(2);

    rerender({ open: true });
    await settle();
    expect(result.current).toBe(0);
    expect(localStorage.getItem("tisty.relaySeen")).toBe(OLD);

    rerender({ open: false });
    await settle();
    expect(result.current).toBe(0);
  });

  it("counts again after closing once a newer row arrives", async () => {
    core.rows = [row(OLD, "1")];
    const { result, rerender } = await mount();
    rerender({ open: true });
    await settle();
    rerender({ open: false });
    await settle();
    expect(result.current).toBe(0);

    core.rows = [row(OLD, "1"), row(NEW, "2")];
    await heard("relayed");

    expect(result.current).toBe(1);
  });

  it("keeps counting as seen the rows that arrive while it is open", async () => {
    core.rows = [row(OLD, "1")];
    const { result, rerender } = await mount(true);
    expect(result.current).toBe(0);

    core.rows = [row(OLD, "1"), row(NEW, "2")];
    await heard("carried");
    expect(result.current).toBe(0);
    expect(localStorage.getItem("tisty.relaySeen")).toBe(NEW);

    rerender({ open: false });
    await settle();
    expect(result.current).toBe(0);
  });

  it("reads again on each event it listens for", async () => {
    await mount();

    for (const name of RELAY_HEARD) {
      const before = core.relayCard.mock.calls.length;
      expect(bus.heard.has(name), name).toBe(true);
      await heard(name);
      expect(core.relayCard.mock.calls.length, name).toBe(before + 1);
    }
  });

  it("counts the rows left under the old hidden mark as seen", async () => {
    localStorage.setItem("tisty.relayHidden", OLD);
    core.rows = [row(OLD, "1"), row(NEW, "2")];

    const { result } = await mount();

    expect(result.current).toBe(1);
  });

  it("does not draw again when a read brings the same rows, but does when they differ", async () => {
    core.rows = [row(OLD, "1")];
    let draws = 0;
    const view = renderHook(() => {
      draws += 1;
      return useRelayWaiting(false);
    });
    await settle();
    await settle();
    core.rows = [row(OLD, "1")];
    await heard();
    const settled = draws;

    core.rows = [row(OLD, "1")];
    await heard();
    await heard();
    expect(draws).toBe(settled);

    core.rows = [row(OLD, "1"), row(NEW, "2")];
    await heard();
    expect(view.result.current).toBe(2);
    expect(draws).toBeGreaterThan(settled);

    core.rows = [row(OLD, "1"), row(NEW, "3")];
    await heard();
    expect(draws).toBeGreaterThan(settled + 1);

    core.rows = [row(OLD, "9"), row(NEW, "3")];
    const before = draws;
    await heard();
    expect(draws).toBeGreaterThan(before);
  });

  it("counts nothing, and throws nothing, when the rows cannot be read", async () => {
    core.fails = true;

    const { result } = await mount();

    expect(result.current).toBe(0);
  });

  it("drops the count to zero when a later read fails", async () => {
    core.rows = [row(OLD)];
    const { result } = await mount();
    expect(result.current).toBe(1);

    core.fails = true;
    await heard();

    expect(result.current).toBe(0);
  });

  it("counts nothing when the answer is not a list", async () => {
    core.rows = null;

    const { result } = await mount();

    expect(result.current).toBe(0);
  });

  it("keeps the answer of the latest read when an older one arrives late", async () => {
    let older: (rows: unknown) => void = () => {};
    let newer: (rows: unknown) => void = () => {};
    const { result } = await mount();
    core.queue = [
      new Promise<unknown>((done) => (older = done)),
      new Promise<unknown>((done) => (newer = done)),
    ];

    await heard();
    await heard();
    await act(async () => newer({ rows: [row(OLD, "1"), row(NEW, "2")], older: 0 }));
    expect(result.current).toBe(2);
    await act(async () => older({ rows: [], older: 0 }));

    expect(result.current).toBe(2);
  });

  it("ignores an answer that arrives after leaving, and stops listening", async () => {
    const { result, unmount } = await mount();
    let late: (rows: unknown) => void = () => {};
    core.queue = [new Promise<unknown>((done) => (late = done))];
    await heard();

    unmount();
    await settle();
    await act(async () => late({ rows: [row(OLD)], older: 0 }));

    expect(result.current).toBe(0);
    expect(bus.heard.size).toBe(0);
  });
});

describe("what the sidebar number counts", () => {
  it("counts the rows of the card and not the older ones waiting behind the button", async () => {
    core.rows = { rows: [row(OLD, "1"), row(NEW, "2")], older: 7 };

    const { result } = await mount();

    expect(result.current).toBe(2);
  });

  it("asks for the recent card only", async () => {
    await mount();

    expect(core.relayCard).toHaveBeenCalledTimes(1);
  });

  it("counts nothing when the card has no rows", async () => {
    core.rows = { older: 2 };

    const { result } = await mount();

    expect(result.current).toBe(0);
  });
});

describe("looking again on its own", () => {
  it("reads the card every ten minutes and stops after unmounting", async () => {
    vi.useFakeTimers();
    try {
      const view = renderHook(() => useRelayWaiting(false));
      await act(async () => {});
      const first = core.relayCard.mock.calls.length;

      await act(async () => {
        vi.advanceTimersByTime(10 * 60_000);
      });
      expect(core.relayCard.mock.calls.length).toBe(first + 1);

      view.unmount();
      await act(async () => {
        vi.advanceTimersByTime(30 * 60_000);
      });
      expect(core.relayCard.mock.calls.length).toBe(first + 1);
    } finally {
      vi.useRealTimers();
    }
  });
});
