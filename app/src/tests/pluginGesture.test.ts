import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { GESTURE_MS, oneGesture } from "../plugins/gesture";

beforeEach(() => vi.useFakeTimers({ toFake: ["performance"] }));
afterEach(() => vi.useRealTimers());

describe("a gesture of the person", () => {
  it("is worth nothing until there is one", () => {
    expect(oneGesture().spent()).toBe(false);
  });

  it("is spent once, and the next one is worth another", () => {
    const gesture = oneGesture();
    gesture.made();
    expect([gesture.spent(), gesture.spent()]).toEqual([true, false]);
    gesture.made();
    expect(gesture.spent()).toBe(true);
  });

  it("does not add up", () => {
    const gesture = oneGesture();
    gesture.made();
    gesture.made();
    expect([gesture.spent(), gesture.spent()]).toEqual([true, false]);
  });

  it("runs out", () => {
    const gesture = oneGesture();
    gesture.made();
    vi.advanceTimersByTime(GESTURE_MS - 1);
    expect(gesture.spent()).toBe(true);
    gesture.made();
    vi.advanceTimersByTime(GESTURE_MS);
    expect(gesture.spent()).toBe(false);
  });
});
