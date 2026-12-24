import { beforeEach, describe, expect, it, vi } from "vitest";

const bridge = vi.hoisted(() => ({ hello: vi.fn(), hear: vi.fn(), addEntry: vi.fn() }));
vi.mock("../src/bridge", () => ({ ...bridge, Unkept: class Unkept extends Error {} }));

import { whyNot, wordsIn } from "../src/words";

let taken: (asked: { capture: string; text: string }) => Promise<unknown>;

beforeEach(async () => {
  vi.resetModules();
  for (const one of Object.values(bridge)) one.mockReset();
  bridge.hello.mockResolvedValue({ look: { language: "es" } });
  await import("../src/index");
  taken = bridge.hear.mock.calls[0]?.[1];
});

describe("the diary in the quick capture", () => {
  it("adds what was captured to today", async () => {
    bridge.addEntry.mockResolvedValue({ id: "today" });
    expect(await taken({ capture: "day", text: "Llovió" })).toBeNull();
    expect(bridge.hear.mock.calls[0]?.[0]).toBe("capture.keep");
    expect(bridge.addEntry).toHaveBeenCalledWith({ kind: "diary", text: "Llovió" });
  });

  it("says why it was not kept, in the person's language", async () => {
    bridge.addEntry.mockRejectedValue(new Error("locked"));
    const { Unkept } = await import("../src/bridge");
    const why = await taken({ capture: "day", text: "Llovió" }).catch((one: unknown) => one);
    expect(why).toBeInstanceOf(Unkept);
    expect((why as Error).message).toBe(wordsIn("es").reasons.locked);
  });
});

describe("the words", () => {
  it("falls back to English, and to a plain reason for one it does not know", () => {
    expect(wordsIn("pt-BR")).toBe(wordsIn("en"));
    expect(wordsIn("es-CL")).toBe(wordsIn("es"));
    expect(whyNot(wordsIn("en"), new Error("odd"))).toBe(wordsIn("en").lost);
    expect(whyNot(wordsIn("en"), "odd")).toBe(wordsIn("en").lost);
  });

  it("gives every language the same reasons, short enough for the quick capture", () => {
    const names = Object.keys(wordsIn("en").reasons).sort();
    for (const language of ["en", "es", "fr"]) {
      const { reasons, lost } = wordsIn(language);
      expect(Object.keys(reasons).sort()).toEqual(names);
      for (const one of [...Object.values(reasons), lost]) expect(one?.length).toBeLessThan(200);
    }
  });
});
