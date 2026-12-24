import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

const call = vi.hoisted(() => vi.fn());
vi.mock("../sdk/bridge.ts", () => ({ call }));

import { keep, kept, recalled } from "../src/api/choices.ts";

const TRAVEL = "tisty.brainstyTravellers";
const SPIN = "tisty.brainstySpin";
const AGENTS = "tisty.brainstyAgents";
const LEGEND = "tisty.brainstyLegend";
const all = () => [kept("travellers"), kept("turning"), kept("agents"), kept("legend")] as const;
const AS_NEW = [true, true, false, false];
const listed = (...items: string[]) => ({ items, next: null });
const warned = vi.spyOn(console, "warn");

beforeEach(() => {
  call.mockReset();
  warned.mockReset();
});
afterEach(() => expect(warned).not.toHaveBeenCalledWith(undefined));

describe("what the view remembers", () => {
  it("starts as the person left it, and as new where nothing was kept", async () => {
    call.mockImplementation((method: string, { key }: { key: string }) => {
      if (method === "store.list") return Promise.resolve(listed("odd", SPIN, LEGEND));
      return Promise.resolve({ value: key === SPIN ? "off" : 7 });
    });

    await recalled();

    expect(all()).toEqual([true, false, false, false]);
    expect(call.mock.calls.map(([method, args]) => [method, args.key])).toEqual([
      ["store.list", undefined],
      ["store.get", SPIN],
      ["store.get", LEGEND],
    ]);
  });

  it("asks for nothing more once a read fails, so the view is not kept waiting, and says it", async () => {
    call.mockRejectedValue(new Error("timeout"));
    await recalled();
    expect(call.mock.calls.map(([method]) => method)).toEqual(["store.list"]);
    expect(all()).toEqual(AS_NEW);

    call.mockReset();
    call.mockImplementation(async (method: string, { key }: { key: string }) => {
      if (method === "store.list") return listed(TRAVEL, AGENTS, LEGEND);
      if (key === TRAVEL) return { value: "off" };
      throw new Error("timeout");
    });
    await recalled();

    expect(call).toHaveBeenCalledTimes(3);
    expect(all()).toEqual([false, true, false, false]);
    expect(warned).toHaveBeenCalledTimes(2);
  });

  it("never asks for two at once, so the network read meanwhile is not turned away", async () => {
    let running = 0;
    let most = 0;
    call.mockImplementation(async (method: string, { key }: { key: string }) => {
      running += 1;
      most = Math.max(most, running);
      await Promise.resolve();
      running -= 1;
      if (method === "store.list") return listed(TRAVEL, SPIN, AGENTS, LEGEND);
      return { value: { [AGENTS]: "shown", [LEGEND]: "open" }[key] ?? "off" };
    });

    await recalled();

    expect(most).toBe(1);
    expect(all()).toEqual([false, false, true, true]);
  });

  it("writes each change back, and takes away what returns to how it starts", async () => {
    call.mockResolvedValue(null);
    keep("agents", true);
    expect(kept("agents")).toBe(true);
    keep("agents", false);
    keep("turning", false);
    keep("turning", true);

    expect(all()).toEqual([false, true, false, true]);
    expect(call.mock.calls).toEqual([
      ["store.set", { key: AGENTS, value: "shown" }],
      ["store.delete", { key: AGENTS }],
      ["store.set", { key: SPIN, value: "off" }],
      ["store.delete", { key: SPIN }],
    ]);
  });

  it("holds a choice Tisty could not keep, and says it in the console", async () => {
    call.mockRejectedValue(new Error("full"));
    keep("legend", true);
    await vi.waitFor(() => expect(warned).toHaveBeenCalledOnce());

    expect(kept("legend")).toBe(true);
  });
});
