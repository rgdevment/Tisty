import { beforeEach, describe, expect, it } from "vitest";
import diary from "../../../fixtures/officials/diary/manifest.json";
import ideas from "../../../fixtures/officials/ideas/manifest.json";
import { BridgeRefusal } from "../plugins/bridge";
import {
  type CaptureModes,
  DIARY_MODE,
  endedAs,
  holdWords,
  IDEA_MODE,
  isPluginMode,
  letWordsGo,
  modesOf,
  notKept,
  unkept,
  withOfficials,
  withUnkept,
} from "../plugins/captures";

const note = {
  id: "note",
  title: "Note",
  icon: "pencil",
  hint: "Say it",
  to: "the notebook",
};

const open = (over: Partial<CaptureModes> = {}): CaptureModes => ({
  plugin: "notebook",
  name: "Notebook",
  official: false,
  captures: [note],
  locales: {},
  ...over,
});

beforeEach(() => {
  localStorage.clear();
  unkept.put({});
});

describe("the modes the plugins add", () => {
  it("are keyed by plugin and id, and carry the plugin's name and whether it is Tisty's", () => {
    const [mode] = modesOf([open()], ["en"]);

    expect(mode).toMatchObject({
      key: "plugin:notebook/note",
      plugin: "notebook",
      name: "Notebook",
      official: false,
      title: "Note",
      hint: "Say it",
      to: "the notebook",
    });
    expect(isPluginMode(mode.key)).toBe(true);
    expect(isPluginMode("diary")).toBe(false);
  });

  it("come in the order of the plugins and then of their modes", () => {
    const keys = modesOf(
      [
        open({ captures: [note, { ...note, id: "again" }] }),
        open({ plugin: "other", captures: [{ ...note, id: "x" }] }),
      ],
      ["en"],
    ).map((one) => one.key);

    expect(keys).toEqual(["plugin:notebook/note", "plugin:notebook/again", "plugin:other/x"]);
  });

  it("are said in the spoken language, the plugin's name too", () => {
    const locales = {
      es: {
        name: "Cuaderno",
        captures: { note: { title: "Nota", hint: "Dilo", to: "el cuaderno" } },
      },
    };

    const [mode] = modesOf([open({ locales })], ["es", "en"]);

    expect(mode).toMatchObject({
      name: "Cuaderno",
      title: "Nota",
      hint: "Dilo",
      to: "el cuaderno",
    });
  });

  it("take the whole tag before the language alone, and each word falls back on its own", () => {
    const locales = {
      "es-cl": { captures: { note: { title: "Anota" } } },
      es: { captures: { note: { title: "Nota", hint: "Dilo" } } },
      en: { captures: { note: { to: "the book" } } },
    };

    const [mode] = modesOf([open({ locales })], ["es-cl", "es", "en"]);

    expect(mode.title).toBe("Anota");
    expect(mode.hint).toBe("Dilo");
    expect(mode.to).toBe("the book");
  });

  it("fall back to English and then to the manifest's own words", () => {
    const english = { en: { name: "Book", captures: { note: { title: "Jot" } } } };

    const [spoken] = modesOf([open({ locales: english })], ["fr", "en"]);
    const [bare] = modesOf([open()], ["fr", "en"]);

    expect(spoken).toMatchObject({ name: "Book", title: "Jot", hint: "Say it" });
    expect(bare).toMatchObject({ name: "Notebook", title: "Note", hint: "Say it" });
  });

  it("keep the most a mode takes", () => {
    const [mode] = modesOf([open({ captures: [{ ...note, most: 80 }] })], ["en"]);

    expect(mode.most).toBe(80);
  });
});

describe("the words not yet kept", () => {
  const [mode] = modesOf([open()], ["en"]);

  it("are held with their mode and let go by key", () => {
    holdWords(mode, "hello");
    expect(unkept.current()[mode.key]).toEqual({ text: "hello", mode, sent: false });
    expect(JSON.parse(localStorage.getItem("tisty.captures") ?? "{}")[mode.key].text).toBe("hello");

    letWordsGo(mode.key);

    expect(unkept.current()).toEqual({});
    expect(JSON.parse(localStorage.getItem("tisty.captures") ?? "{}")).toEqual({});
  });

  it("are read back from the disk, and anything that is not whole is dropped", () => {
    const stop = unkept.subscribe(() => {});
    localStorage.setItem(
      "tisty.captures",
      JSON.stringify({
        [mode.key]: { text: "hello", mode },
        "plugin:a/b": { text: 3, mode },
        "plugin:c/d": { text: "x", mode: { ...mode, key: "plugin:other/key" } },
        "plugin:e/f": { text: "x", mode: { ...mode, key: "plugin:e/f", hint: undefined } },
        "plugin:g/h": null,
      }),
    );

    window.dispatchEvent(new StorageEvent("storage", { key: "tisty.captures" }));

    expect(Object.keys(unkept.current())).toEqual([mode.key]);
    stop();
  });

  it("show their mode after those of the plugins, once, even when its plugin is gone", () => {
    const [kept, other] = modesOf([open({ captures: [note, { ...note, id: "other" }] })], ["en"]);
    const gone = { ...kept, key: "plugin:gone/note" as const, plugin: "gone" };
    const held = {
      [kept.key]: { text: "a", mode: kept },
      [gone.key]: { text: "b", mode: gone },
    };

    const shown = withUnkept([kept, other], held).map((one) => one.key);

    expect(shown).toEqual([kept.key, other.key, gone.key]);
  });
});

describe("how the plugin ended", () => {
  const theirs = (message: string, data?: unknown) =>
    notKept(new BridgeRefusal("failed", { theirs: { message, data } }));

  it("is kept when it answers null, and any other answer leaves the words where they are", () => {
    expect(endedAs(null)).toEqual({ how: "kept" });
    for (const answer of [undefined, true, {}, { refused: "It is full" }]) {
      expect(endedAs(answer)).toEqual({ how: "failed" });
    }
  });

  it("is refused with its reason when it answers unfit with one", () => {
    expect(theirs("unfit", { reason: "It is full" })).toEqual({
      how: "refused",
      said: "It is full",
    });
  });

  it("is failed when the reason is no text, or the error is another", () => {
    for (const data of [undefined, null, "full", {}, { reason: 3 }]) {
      expect(theirs("unfit", data)).toEqual({ how: "failed" });
    }
    expect(theirs("failed", { reason: "It is full" })).toEqual({ how: "failed" });
    expect(notKept(new BridgeRefusal("invalid"))).toEqual({ how: "failed" });
    expect(notKept(new Error("broken"))).toEqual({ how: "failed" });
  });
});

describe("the modes of Ideas and the Diary while their plugins do not run", () => {
  it.each([
    [ideas, IDEA_MODE],
    [diary, DIARY_MODE],
  ])("are the ones each brings once it is open", ({ id, contributes }, key) => {
    const [one] = contributes.captures;
    const mode = withOfficials([], []).find((mode) => mode.key === key);

    expect(key).toBe(`plugin:${id}/${one.id}`);
    expect(mode).toMatchObject({ id: one.id, icon: one.icon, title: one.title, hint: one.hint });
    expect(mode?.most).toBe("most" in one ? one.most : undefined);
  });

  it("go with the plugin the person turned off", () => {
    expect(withOfficials([], ["ideas"]).map((one) => one.key)).toEqual([DIARY_MODE]);
  });
});
