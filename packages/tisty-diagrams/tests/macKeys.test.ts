import { afterEach, describe, expect, it, vi } from "vitest";

const MAC = "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7)";
const WINDOWS = "Mozilla/5.0 (Windows NT 10.0; Win64; x64)";

const on = (agent: string) => {
  vi.resetModules();
  vi.spyOn(navigator, "userAgent", "get").mockReturnValue(agent);
};

afterEach(() => vi.restoreAllMocks());

const typed = (key: string, code: string, altKey = false) => ({ key, code, altKey });

describe("the letter a shortcut means", () => {
  it("is the key pressed when the layout writes no Latin letter, and none for a key that holds none", async () => {
    const { letterOf } = await import("../src/macKeys");
    expect(letterOf(typed("ภ", "Digit4"))).toBe("");
    expect(letterOf(typed("़", "BracketRight"))).toBe("");
    expect(letterOf(typed("ว", "Semicolon"))).toBe("");
    expect(letterOf(typed("ф", "KeyA"))).toBe("a");
    expect(letterOf(typed("ิ", "KeyB"))).toBe("b");
  });

  it("is the letter written on a Latin layout, wherever its key sits", async () => {
    const { letterOf } = await import("../src/macKeys");
    expect(letterOf(typed("a", "KeyQ"))).toBe("a");
    expect(letterOf(typed("Z", "KeyW"))).toBe("z");
    expect(letterOf(typed("ğ", "KeyE"))).toBe("");
    expect(letterOf(typed("Delete", "Delete"))).toBe("");
  });

  it("is only the letter written with Option or AltGr, which write other letters on a Latin layout", async () => {
    const { letterOf } = await import("../src/macKeys");
    expect(letterOf(typed("Ω", "KeyZ", true))).toBe("");
    expect(letterOf(typed("π", "KeyP", true))).toBe("");
    expect(letterOf(typed("z", "KeyZ", true))).toBe("z");
  });
});

describe("the key a shortcut means", () => {
  it("is the letter by the key pressed, and any other key as written", async () => {
    const { keyOf } = await import("../src/macKeys");
    expect(keyOf(typed("ц", "KeyW"))).toBe("w");
    expect(keyOf(typed("F", "KeyF"))).toBe("f");
    expect(keyOf(typed("0", "Digit0"))).toBe("0");
    expect(keyOf(typed("\\", "Backslash"))).toBe("\\");
    expect(keyOf(typed("Escape", "Escape"))).toBe("escape");
  });

  it("is the digit of a key that writes a letter there, as AZERTY and Thai do", async () => {
    const { keyOf } = await import("../src/macKeys");
    expect(keyOf(typed("à", "Digit0"))).toBe("0");
    expect(keyOf(typed("é", "Digit2"))).toBe("2");
    expect(keyOf(typed("จ", "Digit0"))).toBe("0");
    expect(keyOf(typed("ๅ", "Digit1"))).toBe("1");
    expect(keyOf(typed("-", "Digit6"))).toBe("-");
    expect(keyOf(typed("º", "Digit0", true))).toBe("º");
  });
});

describe("the name of a shortcut", () => {
  it("is Cmd on a Mac and Ctrl on Windows", async () => {
    on(MAC);
    expect((await import("../src/macKeys")).shortcut("R")).toBe("⌘R");
    on(WINDOWS);
    expect((await import("../src/macKeys")).shortcut("R")).toBe("Ctrl+R");
  });
});
