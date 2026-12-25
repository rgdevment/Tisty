import assert from "node:assert/strict";
import { test } from "node:test";
import { docsFound, folded } from "../../src/core/finding.ts";
import { doc } from "../ideas.ts";

const titles = (docs: Parameters<typeof docsFound>[0], asked = "") =>
  docsFound(docs, folded(asked), "Untitled").map(({ title }) => title);

test("the last written comes first, and those that take no idea are left out", () => {
  const docs = [
    doc("old", "Old", { changedAt: "2026-01-01T10:00:00Z" }),
    doc("new", "New", { changedAt: "2026-12-20T10:00:00Z" }),
    doc("never", "Never written", { changedAt: null }),
    doc("shut", "Locked", { locked: true }),
    doc("away", "Archived", { archived: true }),
  ];
  assert.deepEqual(titles(docs), ["New", "Old", "Never written"]);
});

test("a document is found by its name, its parent's or by having none, with no accents nor case", () => {
  const docs = [
    doc("trips", "Viajes a Perú"),
    doc("day", "Lima", { pageOf: "trips" }),
    doc("x", ""),
  ];
  assert.deepEqual(titles(docs, "PERU").sort(), ["Lima", "Viajes a Perú"]);
  assert.deepEqual(titles(docs, "untitled"), ["Untitled"]);
  assert.deepEqual(titles(docs, "nothing"), []);
});

test("no more are listed than fit", () => {
  const docs = Array.from({ length: 30 }, (_, at) => doc(`d${at}`, `Doc ${at}`));
  assert.equal(titles(docs).length, 12);
});

test("two that read the same say their language, and are found by it", () => {
  const docs = [
    doc("lima", "Lima", { language: "es" }),
    doc("lima-en", "Lima", { language: "en" }),
    doc("day", "Day one", { pageOf: "lima", language: null }),
    doc("day-en", "Day one", { pageOf: "lima-en", language: null }),
    doc("home", "Home", { language: "en" }),
    doc("x", "Same", { language: null }),
    doc("y", "Same", { language: "not a language" }),
  ];
  const under = (asked = "") =>
    Object.fromEntries(
      docsFound(docs, folded(asked), "Untitled").map((one) => [one.doc.id, one.under]),
    );
  assert.deepEqual(under(), {
    lima: "Español",
    "lima-en": "English",
    day: "Lima · Español",
    "day-en": "Lima · English",
    home: "",
    x: "",
    y: "not a language",
  });
  assert.deepEqual(Object.keys(under("espanol")), ["day", "lima"]);
});

test("documents that hang from each other do not hang the page", () => {
  const docs = [doc("a", "A", { pageOf: "b" }), doc("b", "B", { pageOf: "a" })];
  assert.deepEqual(titles(docs), ["A", "B"]);
});
