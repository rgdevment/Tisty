import { afterEach, describe, expect, it, vi } from "vitest";

const MAC = "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7)";
const WINDOWS = "Mozilla/5.0 (Windows NT 10.0; Win64; x64)";
const OTHER = "Mozilla/5.0 (X11; Linux x86_64)";

const loadedOn = async (told: string) => {
  vi.resetModules();
  vi.spyOn(navigator, "userAgent", "get").mockReturnValue(told);
  return import("../src");
};

afterEach(() => {
  vi.restoreAllMocks();
  vi.unstubAllGlobals();
});

describe("which system the window runs on", () => {
  it.each([
    [MAC, "macos", true, false],
    [WINDOWS, "windows", false, true],
    [OTHER, "linux", false, false],
  ])("is read from %s", async (told, name, mac, win) => {
    const loaded = await loadedOn(told);
    expect(loaded.platform.name).toBe(name);
    expect(loaded.onMac).toBe(mac);
    expect(loaded.onWindows).toBe(win);
  });

  it("is Linux's when there is no browser to ask", async () => {
    vi.resetModules();
    vi.stubGlobal("navigator", undefined);
    const loaded = await import("../src");
    expect(loaded.platform.name).toBe("linux");
  });
});
