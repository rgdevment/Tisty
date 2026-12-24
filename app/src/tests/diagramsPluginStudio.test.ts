import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it, vi } from "vitest";
import * as mine from "../../../core-plugins/diagrams/src/ui/studio/starting";
import { dictionaryOf, sayIn, type Word } from "../../../core-plugins/diagrams/src/ui/studio/words";
import * as own from "../../../packages/tisty-diagrams/src/starting";
import {
  sayIn as theirSay,
  dictionaryOf as theirs,
} from "../../../packages/tisty-diagrams/src/words";

const MAC = "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7)";
const WINDOWS = "Mozilla/5.0 (Windows NT 10.0; Win64; x64)";

afterEach(() => vi.restoreAllMocks());

const ROOT = join(import.meta.dirname, "../../..");
const COPY = join(ROOT, "core-plugins/diagrams/src/ui/studio");
const OWN = join(ROOT, "packages/tisty-diagrams/src");
// The plugin has no part of Tisty to ask for the system, the language or another fence; each is held below.
const APART = ["macKeys.ts", "starting.ts", "words.ts"];

const filesIn = (folder: string) => readdirSync(folder, { recursive: true }).map(String).sort();
const said = (folder: string, name: string) =>
  readFileSync(join(folder, name), "utf8").replace(/\r\n/g, "\n");

describe("the studio the plugin carries", () => {
  it("has the files of the studio of Tisty, no more and no less", () => {
    expect(filesIn(COPY)).toEqual(filesIn(OWN));
  });

  it.each(filesIn(OWN).filter((name) => !APART.includes(name)))(
    "says in %s what the studio of Tisty says",
    (name) => {
      expect(said(COPY, name)).toBe(said(OWN, name));
    },
  );

  it.each(APART)("has a reason to be apart in %s", (name) => {
    expect(said(COPY, name)).not.toBe(said(OWN, name));
  });
});

const TEXTS = [
  "",
  "# T\n\n```mermaid\na\n```\n",
  "# Ñu\n```mmd\nb\nc\n```\n```mermaid\nd\n```\n",
  "~~~~ mermaid\r\nx\r\n~~~\r\ny\r\n~~~~",
  "```js\n```mermaid\n```",
  "> ```mermaid\n> a\n> ```\n\n```mermaid\nc\n```",
  "- item\n\n  ```mermaid\n  b\n  ```",
  "```chart\na\n```\n```mermaid\na\n```",
];
const SOURCES = [
  "",
  "mindmap\n  root((Idea))",
  "---\ntitle: Pagos\n---\n%% nota\nflowchart TD\n  A --> B",
  'pie title Gastos\n  "Casa" : 35',
  "gantt\n  title Mudanza\n  dateFormat YYYY-MM-DD",
  "a\n  ````x\n",
];

describe("what a diagram begins with and where one is found", () => {
  it("offers the same kinds, and begins each with the same words in every language", () => {
    expect(mine.STARTS).toEqual(own.STARTS);
    for (const locale of ["en", "es", "fr", "es-CL", "xx"])
      for (const kind of own.STARTS) {
        expect(mine.startOf(kind, locale), `${locale} ${kind}`).toBe(own.startOf(kind, locale));
        expect(mine.nameOf(kind, locale), `${locale} ${kind}`).toBe(own.nameOf(kind, locale));
      }
  });

  it("finds the same blocks, and the same one as just written", () => {
    for (const after of TEXTS) {
      expect(mine.fencesOf(after), after).toEqual(own.fencesOf(after));
      for (const before of TEXTS)
        expect(mine.freshFence(before, after, "a\n")).toEqual(own.freshFence(before, after, "a\n"));
    }
  });

  it("names, tells apart and fences a diagram the same way", () => {
    for (const source of SOURCES) {
      expect(mine.titleOf(source), source).toBe(own.titleOf(source));
      expect(mine.firstWords(source), source).toBe(own.firstWords(source));
      expect(mine.fenced(source), source).toBe(own.fenced(source));
    }
  });
});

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
    mine: await import("../../../core-plugins/diagrams/src/ui/studio/macKeys"),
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
