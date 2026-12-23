import { act, renderHook } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { updateItem } from "../attention";
import type { Ready } from "../core";
import { adopt } from "../locales";
import { recover, skip, skippedHere } from "../skipped";
import { useOffered } from "../ui/useOffered";

const DAY = 86_400_000;
const NOW = new Date(2026, 5, 10, 9, 0, 0);

const named = (version: string): Ready => ({ version, route: "download", installs: true });
const unnamed: Ready = { version: "", route: "store", installs: false, coming: "queued" };

const offered = (ready: Ready | null) => renderHook(() => useOffered(ready)).result;

const putOff = (ready: Ready) => {
  const [item] = updateItem(ready);
  act(() => skip(item, item.exits?.[0] ?? "skip"));
  return item;
};

beforeEach(() => {
  adopt("es");
  vi.setSystemTime(NOW);
  skippedHere.put({});
});

afterEach(() => {
  vi.setSystemTime(NOW);
});

describe("the update announced outside its own page", () => {
  it("is what there is, or nothing", () => {
    const ready = named("1.61.0");
    expect(offered(ready).current).toBe(ready);
    expect(offered(null).current).toBeNull();
  });

  it("goes while its version is skipped and comes back on being asked", () => {
    const ready = named("1.61.0");
    const shown = offered(ready);

    const item = putOff(ready);
    expect(shown.current).toBeNull();

    act(() => recover(item));
    expect(shown.current).toBe(ready);
  });

  it("shows the next version", () => {
    putOff(named("1.61.0"));
    const next = named("1.62.0");
    expect(offered(next).current).toBe(next);
  });

  it("hides a Store update without a version for 30 days", () => {
    putOff(unnamed);
    expect(offered(unnamed).current).toBeNull();
    vi.setSystemTime(new Date(NOW.getTime() + 29 * DAY));
    expect(offered(unnamed).current).toBeNull();
    vi.setSystemTime(new Date(NOW.getTime() + 31 * DAY));
    expect(offered(unnamed).current).toBe(unnamed);
  });
});
