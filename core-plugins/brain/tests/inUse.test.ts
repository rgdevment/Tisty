import { beforeEach, describe, expect, it, vi } from "vitest";

const call = vi.hoisted(() => vi.fn());
vi.mock("../src/bridge", () => ({ call }));

import { serve } from "../src/inUse";

beforeEach(() => call.mockReset());

describe("the pictures asked of Tisty", () => {
  it("asks for each picture once and hands the same one to everyone", async () => {
    call.mockResolvedValue({ image: "data:one" });

    expect(await Promise.all([serve("one.png"), serve("one.png")])).toEqual([
      "data:one",
      "data:one",
    ]);
    expect(call.mock.calls).toEqual([["links.getPreview", { id: "one.png" }]]);
  });

  it("asks again after a refusal", async () => {
    call.mockRejectedValueOnce(new Error("refused")).mockResolvedValue({ image: "data:two" });

    await expect(serve("two.png")).rejects.toThrow("refused");

    await expect(serve("two.png")).resolves.toBe("data:two");
  });

  it("refuses an answer that is no picture, and does not keep it", async () => {
    call.mockResolvedValueOnce(null).mockResolvedValue({ image: "data:three" });

    await expect(serve("three.png")).rejects.toThrow("no picture");

    await expect(serve("three.png")).resolves.toBe("data:three");
  });
});
