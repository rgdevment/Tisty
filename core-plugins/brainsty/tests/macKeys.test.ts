import { afterEach, describe, expect, it, vi } from "vitest";

const keysOn = async (agent: string) => {
  vi.resetModules();
  vi.spyOn(navigator, "userAgent", "get").mockReturnValue(agent);
  return import("../src/ui/macKeys");
};

const held = { key: "m", code: "KeyM", ctrlKey: true, metaKey: false };

afterEach(() => {
  vi.restoreAllMocks();
});

describe("the keys each computer uses", () => {
  it("takes Command on a Mac and leaves Control to the text", async () => {
    const { modKey } = await keysOn("Mozilla/5.0 (Macintosh)");

    expect(modKey(held)).toBe(false);
    expect(modKey({ ...held, ctrlKey: false, metaKey: true })).toBe(true);
  });

  it("takes Control elsewhere", async () => {
    const { modKey } = await keysOn("Mozilla/5.0 (Windows NT 10.0)");

    expect(modKey(held)).toBe(true);
    expect(modKey({ ...held, ctrlKey: false, metaKey: true })).toBe(false);
  });

  it("reads a letter from the key, or from its place when the key writes none", async () => {
    const { letterOf } = await keysOn("Mozilla/5.0");

    expect(letterOf({ ...held, key: "A" })).toBe("a");
    expect(letterOf({ ...held, key: "Ь" })).toBe("m");
    expect(letterOf({ ...held, key: "1", code: "Digit1" })).toBe("");
  });
});
