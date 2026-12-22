import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { GESTURE_MS, ON_ITS_WAY_MS, oneGesture } from "../plugins/gesture";

beforeEach(() => vi.useFakeTimers());
afterEach(() => vi.useRealTimers());

const answer = async (asked: Promise<boolean>) => {
  await vi.advanceTimersByTimeAsync(ON_ITS_WAY_MS);
  return asked;
};

describe("a gesture of the person", () => {
  it("is worth nothing until there is one", async () => {
    expect(await answer(oneGesture().spent())).toBe(false);
  });

  it("is spent once, and the next one is worth another", async () => {
    const gesture = oneGesture();
    gesture.made();
    expect(await gesture.spent()).toBe(true);
    expect(await answer(gesture.spent())).toBe(false);
    gesture.made();
    expect(await gesture.spent()).toBe(true);
  });

  it("does not add up", async () => {
    const gesture = oneGesture();
    gesture.made();
    gesture.made();
    expect(await gesture.spent()).toBe(true);
    expect(await answer(gesture.spent())).toBe(false);
  });

  it("runs out", async () => {
    const gesture = oneGesture();
    gesture.made();
    vi.advanceTimersByTime(GESTURE_MS - 1);
    expect(await gesture.spent()).toBe(true);
    gesture.made();
    vi.advanceTimersByTime(GESTURE_MS);
    expect(await answer(gesture.spent())).toBe(false);
  });

  it("counts when it is heard just after the call it allows, for one call alone", async () => {
    const gesture = oneGesture();
    const asked = [gesture.spent(), gesture.spent()];
    vi.advanceTimersByTime(ON_ITS_WAY_MS - 1);
    gesture.made();
    expect(await Promise.all(asked)).toEqual([true, false]);
  });

  it("does not count when it comes later than that", async () => {
    const gesture = oneGesture();
    expect(await answer(gesture.spent())).toBe(false);
    gesture.made();
    expect(await gesture.spent()).toBe(true);
  });

  it("lasts as long as a command does", async () => {
    const gesture = oneGesture(Number.POSITIVE_INFINITY);
    gesture.made();
    vi.advanceTimersByTime(60_000);
    expect(await gesture.spent()).toBe(true);
    expect(await answer(gesture.spent())).toBe(false);
  });
});
