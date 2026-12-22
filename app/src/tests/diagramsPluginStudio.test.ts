import { afterEach, describe, expect, it, vi } from "vitest";
import { dictionaryOf, sayIn, type Word } from "../../../core-plugins/diagrams/src/studio/words";
import {
  sayIn as theirSay,
  dictionaryOf as theirs,
} from "../../../packages/tisty-diagrams/src/words";

const MAC = "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7)";
const WINDOWS = "Mozilla/5.0 (Windows NT 10.0; Win64; x64)";

afterEach(() => vi.restoreAllMocks());

describe("the studio's words", () => {
  it.each(["en", "es", "fr", "es-CL", "fr_CA", "EN-us", "xx", "xx-YY", ""])(
    "are the ones the studio of Tisty says in %j",
    (locale) => {
      expect(dictionaryOf(locale)).toEqual(theirs(locale));
    },
  );

  it("say each word in its language, and in English for one that has no words", () => {
    const said = (locale: string) => sayIn(dictionaryOf(locale))("classAbstract");

    expect(said("en")).toBe(theirSay(theirs("en"))("classAbstract"));
    expect(said("es")).not.toBe(said("en"));
    expect(said("fr")).not.toBe(said("en"));
    expect(said("xx")).toBe(said("en"));
    expect(said("es-CL")).toBe(said("es"));
  });

  it("fill the name a word carries, as many times as it says it", () => {
    const words = Object.keys(dictionaryOf("en")) as Word[];
    const named = words.find((word) => dictionaryOf("en")[word].includes("{{name}}"));
    expect(named).toBeDefined();
    if (!named) return;

    const saying = sayIn(dictionaryOf("en"));
    expect(saying(named, "$&")).not.toContain("{{name}}");
    expect(saying(named, "$&")).toBe(theirSay(theirs("en"))(named, "$&"));
    expect(saying(named)).not.toContain("{{name}}");
  });
});

type Held = { key: string; code: string; altKey: boolean; metaKey: boolean; ctrlKey: boolean };
const press = (held: Partial<Held>): Held => ({
  key: "z",
  code: "KeyZ",
  altKey: false,
  metaKey: false,
  ctrlKey: false,
  ...held,
});

const PRESSES = [
  press({}),
  press({ ctrlKey: true }),
  press({ metaKey: true }),
  press({ ctrlKey: true, metaKey: true }),
  press({ key: "я", ctrlKey: true }),
  press({ key: "я", metaKey: true }),
  press({ key: "Ω", metaKey: true, altKey: true }),
  press({ key: "ğ", ctrlKey: true }),
  press({ key: "S", code: "KeyS", ctrlKey: true }),
  press({ key: "ซ", code: "KeyS", metaKey: true }),
  press({ key: "Delete", code: "Delete" }),
];

const on = async (agent: string) => {
  vi.resetModules();
  vi.spyOn(navigator, "userAgent", "get").mockReturnValue(agent);
  return {
    mine: await import("../../../core-plugins/diagrams/src/studio/macKeys"),
    system: await import("tisty-platform"),
  };
};

describe.each([
  ["Windows", WINDOWS, "Ctrl+S"],
  ["a Macintosh", MAC, "⌘S"],
])("the keys on %s", (_, agent, named) => {
  it("agree with the platform on the key that commands and on the letter pressed", async () => {
    const { mine, system } = await on(agent);

    for (const one of PRESSES) {
      expect(mine.modKey(one), JSON.stringify(one)).toBe(system.platform.keys.modKey(one));
      expect(mine.letterOf(one), JSON.stringify(one)).toBe(system.letterOf(one));
    }
  });

  it("write a shortcut as the system does", async () => {
    const { mine, system } = await on(agent);

    expect(mine.shortcut("S")).toBe(named);
    expect(mine.shortcut("S")).toBe(system.platform.keys.shortcut("S"));
  });
});

describe("the key that commands", () => {
  it("is Control on Windows, and Command alone on a Macintosh", async () => {
    const windows = (await on(WINDOWS)).mine;
    expect(windows.modKey(press({ ctrlKey: true }))).toBe(true);
    expect(windows.modKey(press({ metaKey: true }))).toBe(true);
    expect(windows.modKey(press({}))).toBe(false);

    const mac = (await on(MAC)).mine;
    expect(mac.modKey(press({ ctrlKey: true }))).toBe(false);
    expect(mac.modKey(press({ metaKey: true }))).toBe(true);
  });
});
