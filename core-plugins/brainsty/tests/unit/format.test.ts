import assert from "node:assert/strict";
import { afterEach, describe, it } from "node:test";
import { counted, dayOf, NODES, numbered, TIES, WORDS, weigh } from "../../src/words/format.ts";

// The words of the view take the language from the page, and there is none in Node.
const page = { lang: "en" };
Object.assign(globalThis, { document: { documentElement: page } });
const adopt = (language: string) => {
  page.lang = language;
};

afterEach(() => adopt("en"));

describe("the numbers and days the view says", () => {
  it("weighs a size in the unit that reads best, stepping up when rounding reaches it", () => {
    assert.deepEqual([0, 999, 1000, 2400, 999_949, 999_950, 3_000_000_000].map(weigh), [
      "0 B",
      "999 B",
      "1.0 kB",
      "2.4 kB",
      "999.9 kB",
      "1.0 MB",
      "3.0 GB",
    ]);
  });

  it("stays at the largest unit, never goes below nothing and dashes what is no size", () => {
    assert.equal(weigh(2_500_000_000_000_000), "2500.0 TB");
    assert.equal(weigh(-5), "0 B");
    assert.equal(weigh(Number.NaN), "—");
    assert.equal(weigh(Number.POSITIVE_INFINITY), "—");
  });

  it("counts one apart from the rest, as each language does", () => {
    assert.deepEqual(
      [1, 2, 1200].map((many) => counted(many, TIES)),
      ["1 connection", "2 connections", "1,200 connections"],
    );
    adopt("es");
    assert.deepEqual([counted(1, NODES), counted(0, NODES)], ["1 nodo", "0 nodos"]);
    adopt("fr");
    assert.equal(counted(0, TIES), "0 lien");
    assert.deepEqual([counted(1, WORDS), counted(2, WORDS)], ["1 mot", "2 mots"]);
  });

  it("tells the year of a day only when it is not this one", () => {
    const year = new Date().getFullYear();
    assert.ok(!dayOf(`${year}-06-18T12:00:00`).includes(String(year)));
    assert.ok(dayOf(`${year - 1}-06-18T12:00:00`).includes(String(year - 1)));
  });

  it("writes numbers and days in the language Tisty speaks at that moment", () => {
    adopt("en");
    assert.equal(numbered(12000), "12,000");
    assert.ok(dayOf("2026-11-18T12:00:00Z").includes("Wed"));
    adopt("es");
    assert.equal(numbered(12000), "12.000");
    assert.ok(dayOf("2026-11-18T12:00:00Z").includes("mié"));
  });
});
