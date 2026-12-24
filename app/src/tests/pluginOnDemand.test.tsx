import { act, cleanup, renderHook } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { IDLE_MS, type UsedAt, useOnDemand } from "../plugins/onDemand";

const passed = (ms: number) => act(() => vi.advanceTimersByTime(ms));

const holding = (usedAt?: UsedAt) => {
  const hook = renderHook(() => useOnDemand(usedAt));
  const hold = (plugin = "one") => {
    let release = () => {};
    act(() => {
      release = hook.result.current.hold(plugin);
    });
    return release;
  };
  const wanted = (plugin = "one") => hook.result.current.wanted.has(plugin);
  const stays = (plugin = "one") => hook.result.current.stays(plugin);
  return { ...hook, hold, wanted, stays };
};

beforeEach(() => {
  vi.useFakeTimers({ toFake: ["setTimeout", "clearTimeout", "performance"] });
});
afterEach(() => {
  cleanup();
  vi.useRealTimers();
});

describe("a page held on demand", () => {
  it("is wanted, and leaves a while after its release and not before", () => {
    const page = holding();

    const release = page.hold();
    expect(page.wanted()).toBe(true);
    passed(IDLE_MS * 3);
    expect(page.wanted()).toBe(true);
    act(release);
    passed(IDLE_MS - 1);
    expect(page.wanted()).toBe(true);
    passed(1);
    expect(page.wanted()).toBe(false);
  });

  it("needs as many releases as holds", () => {
    const page = holding();

    const first = page.hold();
    const second = page.hold();
    act(first);
    passed(IDLE_MS * 2);
    expect(page.wanted()).toBe(true);
    act(second);
    passed(IDLE_MS);
    expect(page.wanted()).toBe(false);
  });

  it("never leaves while something is pending, and leaves a while after it last was", () => {
    let settled: number | undefined;
    const page = holding(() => settled ?? performance.now());

    act(page.hold());
    passed(IDLE_MS * 3 + 10_000);
    expect(page.wanted()).toBe(true);
    expect(page.stays()).toBe(true);
    settled = performance.now();
    passed(IDLE_MS - 1);
    expect(page.wanted()).toBe(true);
    passed(1);
    expect(page.wanted()).toBe(false);
    expect(page.stays()).toBe(false);
  });

  it("stays while held and while it waits to leave, and not once it left", () => {
    const page = holding();
    expect(page.stays()).toBe(false);

    const release = page.hold();
    expect(page.stays()).toBe(true);
    act(release);
    passed(IDLE_MS - 1);
    expect(page.stays()).toBe(true);
    passed(1);
    expect(page.stays()).toBe(false);
  });

  it("is kept when reached for as it leaves, before the window has drawn that it left", () => {
    const page = holding();
    act(page.hold());
    passed(IDLE_MS - 1);

    act(() => {
      vi.advanceTimersByTime(1);
      expect(page.stays()).toBe(false);
      expect(page.wanted()).toBe(true);
      page.result.current.hold("one");
    });

    expect(page.wanted()).toBe(true);
    expect(page.stays()).toBe(true);
    passed(IDLE_MS * 2);
    expect(page.wanted()).toBe(true);
  });

  it.each([
    ["waiting to leave", undefined, IDLE_MS / 2],
    ["put off because something is pending", () => performance.now(), IDLE_MS * 2],
  ] as const)("leaves no timer behind when unmounted while %s", (_when, usedAt, after) => {
    const page = holding(usedAt);
    act(page.hold());
    passed(after);
    expect(vi.getTimerCount()).toBe(1);

    page.unmount();

    expect(vi.getTimerCount()).toBe(0);
  });
});
