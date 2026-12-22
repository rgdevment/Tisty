import { beforeEach, describe, expect, it, vi } from "vitest";

const call = vi.hoisted(() => vi.fn());
vi.mock("../src/bridge", () => ({ call }));

import { keep, kept, recalled } from "../src/keeping";

beforeEach(() => {
  call.mockReset();
});

describe("what the view remembers", () => {
  it("starts as the person left it, and as new where nothing was kept", async () => {
    call.mockImplementation((method: string, { key }: { key: string }) => {
      if (method === "store.keys") return Promise.resolve(["odd", "spin", "other"]);
      return Promise.resolve(key === "spin" ? "off" : 7);
    });

    await recalled(["spin", "travel", "odd"]);

    expect([kept("spin"), kept("travel"), kept("odd")]).toEqual(["off", null, null]);
    expect(call.mock.calls.map(([method, args]) => [method, args.key])).toEqual([
      ["store.keys", undefined],
      ["store.get", "spin"],
      ["store.get", "odd"],
    ]);
  });

  it("asks for nothing more once a read fails, so the view is not kept waiting", async () => {
    call.mockRejectedValue(new Error("timeout"));
    await recalled(["legend", "agents"]);
    expect(call.mock.calls.map(([method]) => method)).toEqual(["store.keys"]);

    call.mockReset();
    call.mockImplementation(async (method: string, { key }: { key: string }) => {
      if (method === "store.keys") return ["zones", "legend", "agents"];
      if (key === "zones") return "on";
      throw new Error("timeout");
    });
    await recalled(["zones", "legend", "agents"]);

    expect(call).toHaveBeenCalledTimes(3);
    expect([kept("zones"), kept("legend"), kept("agents")]).toEqual(["on", null, null]);
  });

  it("never asks for two at once, so the network read meanwhile is not turned away", async () => {
    let running = 0;
    let most = 0;
    call.mockImplementation(async (method: string) => {
      running += 1;
      most = Math.max(most, running);
      await Promise.resolve();
      running -= 1;
      return method === "store.keys" ? ["a", "b", "c", "d"] : "on";
    });

    await recalled(["a", "b", "c", "d"]);

    expect([most, kept("d")]).toEqual([1, "on"]);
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
