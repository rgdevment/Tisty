import { beforeEach, describe, expect, it, vi } from "vitest";
import type { Filed } from "../core";
import {
  chooseTongue,
  datedAll,
  docDated,
  docDress,
  preferred,
  shown,
  tongueName,
  tonguesOf,
  twinOf,
} from "../tongues";

vi.mock("../locales", () => ({ locale: () => "es" }));

const invoked: [string, unknown][] = [];
vi.mock("@tauri-apps/api/core", () => ({
  invoke: (cmd: string, args: unknown) => {
    invoked.push([cmd, args]);
    return Promise.resolve();
  },
}));

const doc = (id: string, more: Partial<Filed> = {}): Filed => ({
  id,
  file: `f-${id}`,
  title: id,
  folder: null,
  archived: false,
  away: false,
  ...more,
});

const es = doc("es", { lang: "es", tongue: ["es", 0] });
const en = doc("en", { lang: "en", tongue: ["es", 1] });
const alone = doc("alone");

describe("languages of a document", () => {
  beforeEach(() => localStorage.clear());

  it("shows one row for the languages that stand together, in the app's language", () => {
    expect(shown([en, es, alone]).map((one) => one.id)).toEqual(["es", "alone"]);
  });

  it("shows the one open now, then the reader's choice", () => {
    expect(shown([es, en], "f-en").map((one) => one.id)).toEqual(["en"]);
    chooseTongue("es", "en");
    expect(preferred([es, en])?.id).toBe("en");
  });

  it("shows the language whose page is open", () => {
    const page = doc("en1", { pageOf: "en" });
    expect(shown([es, en, page], "f-en1").map((one) => one.id)).toEqual(["en", "en1"]);
  });

  it("keeps apart a language that stands in another folder", () => {
    const moved = { ...en, folder: "elsewhere" };
    expect(shown([es, moved]).map((one) => one.id)).toEqual(["es", "en"]);
  });

  it("lists a group's languages in the order they joined, and none for one alone", () => {
    expect(tonguesOf([en, alone, es], en).map((one) => one.id)).toEqual(["es", "en"]);
    expect(tonguesOf([es, en, alone], alone)).toEqual([]);
  });

  it("finds the page that stands in the same place, or the document when there is none", () => {
    const pages = [
      doc("es1", { pageOf: "es" }),
      doc("es2", { pageOf: "es" }),
      doc("en1", { pageOf: "en" }),
    ];
    const all = [es, en, ...pages];
    expect(twinOf(all, pages[0], en).id).toBe("en1");
    expect(twinOf(all, pages[1], en).id).toBe("en");
    expect(twinOf(all, es, en).id).toBe("en");
  });

  it("names a language in its own words", () => {
    expect(tongueName("es")).toBe("Español");
    expect(tongueName("en")).toBe("English");
  });
});

describe("laying out every language alike", () => {
  it("hands the paper, the sheets and their turn to the core", async () => {
    await docDress("es", "letter", true, false, "bosque");
    expect(invoked[invoked.length - 1]).toEqual([
      "doc_dress",
      { id: "es", paper: "letter", sheets: true, landscape: false, design: "bosque" },
    ]);
  });
});

describe("saying the same day in every language", () => {
  it("hands the day chosen to the core, or none to clear it", async () => {
    await docDated("es", "2026-05-01");
    expect(invoked[invoked.length - 1]).toEqual(["doc_dated", { id: "es", date: "2026-05-01" }]);
    await docDated("es", null);
    expect(invoked[invoked.length - 1]).toEqual(["doc_dated", { id: "es", date: null }]);
  });

  it("asks for it only from a document that stands with other languages", () => {
    const failed = vi.fn();
    const before = invoked.length;
    datedAll(doc("en1", { pageOf: "en" }), 2, "2026-05-01", failed);
    datedAll(alone, 1, "2026-05-01", failed);
    datedAll(undefined, 2, "2026-05-01", failed);
    expect(invoked.length).toBe(before);
    datedAll(es, 2, "2026-05-01", failed);
    expect(invoked[invoked.length - 1]).toEqual(["doc_dated", { id: "es", date: "2026-05-01" }]);
    expect(failed).not.toHaveBeenCalled();
  });
});
