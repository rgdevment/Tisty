import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { Bridge } from "../plugins/bridge";
import { usedAtOf } from "../plugins/onDemand";
import { writesOf, writing } from "../plugins/writing";

const lands: (() => void)[] = [];
const inLine = (plugin: string) => {
  let land = () => {};
  let fail = () => {};
  const work = new Promise<void>((done, refuse) => {
    land = done;
    fail = () => refuse(new Error("refused"));
  });
  writing(plugin, "doc.write", { id: "d1" }, work);
  lands.push(land);
  return { land, fail };
};
const settled = () => new Promise((done) => setTimeout(done, 0));
const page = (stopped = false): Bridge => ({
  call: async () => null,
  stop: () => {},
  stopped,
  heard: true,
  usedAt: 1_000,
});

beforeEach(() => {
  vi.spyOn(performance, "now").mockReturnValue(5_000);
});
afterEach(async () => {
  for (const land of lands.splice(0)) land();
  await settled();
  vi.mocked(performance.now).mockRestore();
});

describe("the writes of a plugin", () => {
  it.each(["land", "fail"] as const)(
    "are its own while pending, and gone once they %s",
    async (how) => {
      const write = inLine("one");

      expect(writesOf("one")).toBe(true);
      expect(writesOf("two")).toBe(false);
      write[how]();
      await settled();

      expect(writesOf("one")).toBe(false);
    },
  );
});

describe("when the page of a plugin was last used", () => {
  it("is never without a page, or with a stopped one, even while a write is in line", () => {
    inLine("one");

    expect(usedAtOf("one", undefined)).toBe(Number.NEGATIVE_INFINITY);
    expect(usedAtOf("one", page(true))).toBe(Number.NEGATIVE_INFINITY);
  });

  it("is now while a write of the plugin is in line, whichever page sent it", async () => {
    const write = inLine("one");

    expect(usedAtOf("one", page())).toBe(5_000);
    write.land();
    await settled();

    expect(usedAtOf("one", page())).toBe(1_000);
  });

  it("is what its own page says when only another plugin writes", () => {
    inLine("two");

    expect(usedAtOf("one", page())).toBe(1_000);
  });
});
