import { beforeEach, describe, expect, it, vi } from "vitest";

const call = vi.hoisted(() => vi.fn());
vi.mock("../sdk/bridge.ts", () => ({ call }));

import { lacksPicture, pictureOf as serve } from "../src/api/pictures.ts";

beforeEach(() => {
  call.mockReset();
});

describe("the pictures asked of Tisty", () => {
  it("asks for each picture once and hands the same one to everyone", async () => {
    call.mockResolvedValue({ image: "data:one" });

    expect(await Promise.all([serve("one.png"), serve("one.png")])).toEqual([
      "data:one",
      "data:one",
    ]);
    expect(call.mock.calls).toEqual([["links.getPreview", { id: "one.png" }]]);
  });

  it("asks for one at a time, and for the latest first as each one comes", async () => {
    const coming = new Map<string, (said: { image: string }) => void>();
    call.mockImplementation(
      (_: string, { id }: { id: string }) => new Promise((done) => coming.set(id, done)),
    );
    const shown = ["a.png", "b.png", "c.png", "d.png"].map(serve);
    expect([...coming.keys()]).toEqual(["a.png"]);

    for (const [at, id] of ["a", "d", "c", "b"].entries()) {
      await vi.waitFor(() => expect(coming.size).toBe(at + 1));
      expect([...coming.keys()].at(-1)).toBe(`${id}.png`);
      coming.get(`${id}.png`)?.({ image: `data:${id}` });
    }

    expect(await Promise.all(shown)).toEqual(["data:a", "data:b", "data:c", "data:d"]);
  });

  it("goes on with the next picture when one is refused", async () => {
    call.mockRejectedValueOnce(new Error("refused")).mockResolvedValue({ image: "data:next" });

    const shown = await Promise.allSettled(["e.png", "f.png", "g.png"].map(serve));

    expect(shown.map((one) => one.status)).toEqual(["rejected", "fulfilled", "fulfilled"]);
  });

  it("asks again after a refusal, and forgets the lack once the picture comes", async () => {
    call.mockRejectedValueOnce(new Error("refused")).mockResolvedValue({ image: "data:two" });

    await expect(serve("two.png")).rejects.toThrow("refused");

    expect(lacksPicture("two.png")).toBe(true);
    await expect(serve("two.png")).resolves.toBe("data:two");
    expect(lacksPicture("two.png")).toBe(false);
  });

  it("says which file got no picture, so its node keeps its icon", async () => {
    call.mockResolvedValueOnce(null).mockResolvedValue({ image: "data:has" });

    await expect(serve("none.svg")).rejects.toThrow("no picture");
    await serve("has.svg");

    expect([lacksPicture("none.svg"), lacksPicture("has.svg")]).toEqual([true, false]);
  });

  it("refuses an answer that is no picture, and does not keep it", async () => {
    call.mockResolvedValueOnce(null).mockResolvedValue({ image: "data:three" });

    await expect(serve("three.png")).rejects.toThrow("no picture");

    await expect(serve("three.png")).resolves.toBe("data:three");
  });
});
