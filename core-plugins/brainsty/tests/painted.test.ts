import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { painted } from "../src/ui/painted.ts";

beforeEach(() => vi.useFakeTimers());
afterEach(() => {
  vi.useRealTimers();
  vi.unstubAllGlobals();
});

const settled = (one: Promise<void>) => {
  const seen = { done: false };
  void one.then(() => {
    seen.done = true;
  });
  return seen;
};

describe("waiting for the page to be painted", () => {
  it("ends after the frame is on screen, not before it is drawn", async () => {
    const frames: (() => void)[] = [];
    vi.stubGlobal("requestAnimationFrame", (frame: () => void) => frames.push(frame));
    const seen = settled(painted());
    await vi.advanceTimersByTimeAsync(20);
    expect(seen.done).toBe(false);

    frames[0]();
    expect(seen.done).toBe(false);
    await vi.advanceTimersByTimeAsync(0);

    expect(seen.done).toBe(true);
  });

  it("does not wait for a page the system leaves unpainted", async () => {
    vi.stubGlobal("requestAnimationFrame", () => 0);
    const seen = settled(painted());

    await vi.advanceTimersByTimeAsync(100);

    expect(seen.done).toBe(true);
  });
});
