import { beforeEach, describe, expect, it, vi } from "vitest";

const call = vi.hoisted(() => vi.fn());
vi.mock("../src/bridge", () => ({ call }));

import { keep, kept, recalled } from "../src/keeping";

beforeEach(() => {
  call.mockReset();
});

describe("what the view remembers", () => {
  it("starts as the person left it, and as new where nothing was kept or could be read", async () => {
    call.mockImplementation((_method: string, { key }: { key: string }) => {
      if (key === "spin") return Promise.resolve({ value: "off" });
      return key === "broken"
        ? Promise.reject(new Error("refused"))
        : Promise.resolve({ value: null });
    });

    await recalled(["spin", "travel", "broken"]);

    expect([kept("spin"), kept("travel"), kept("broken")]).toEqual(["off", null, null]);
  });

  it("writes each change back, and takes away what returns to how it starts", () => {
    call.mockResolvedValue(null);

    keep("agents", "shown");
    expect(kept("agents")).toBe("shown");
    keep("agents", null);
    expect(kept("agents")).toBeNull();
    expect(call.mock.calls).toEqual([
      ["store.set", { key: "agents", value: "shown" }],
      ["store.delete", { key: "agents" }],
    ]);
  });
});
