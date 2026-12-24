import { afterEach, describe, expect, it } from "vitest";
import { counted, dayOf, NODES, numbered, TIES, WORDS, weigh } from "../src/words/format.ts";
import { adopt } from "./act.ts";

afterEach(() => adopt("en"));

describe("the numbers and days the view says", () => {
  it("weighs a size in the unit that reads best, stepping up when rounding reaches it", () => {
    expect([0, 999, 1000, 2400, 999_949, 999_950, 3_000_000_000].map(weigh)).toEqual([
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
    expect(weigh(2_500_000_000_000_000)).toBe("2500.0 TB");
    expect(weigh(-5)).toBe("0 B");
    expect(weigh(Number.NaN)).toBe("—");
    expect(weigh(Number.POSITIVE_INFINITY)).toBe("—");
  });

  it("counts one apart from the rest, as each language does", () => {
    expect([1, 2, 1200].map((many) => counted(many, TIES))).toEqual([
      "1 connection",
      "2 connections",
      "1,200 connections",
    ]);
    adopt("es");
    expect([counted(1, NODES), counted(0, NODES)]).toEqual(["1 nodo", "0 nodos"]);
    adopt("fr");
    expect(counted(0, TIES)).toBe("0 lien");
    expect([counted(1, WORDS), counted(2, WORDS)]).toEqual(["1 mot", "2 mots"]);
  });

  it("tells the year of a day only when it is not this one", () => {
    const year = new Date().getFullYear();
    expect(dayOf(`${year}-06-18T12:00:00`)).not.toContain(String(year));
    expect(dayOf(`${year - 1}-06-18T12:00:00`)).toContain(String(year - 1));
  });

  it("writes numbers and days in the language Tisty speaks at that moment", () => {
    adopt("en");
    expect(numbered(12000)).toBe("12,000");
    expect(dayOf("2026-11-18T12:00:00Z")).toContain("Wed");
    adopt("es");
    expect(numbered(12000)).toBe("12.000");
    expect(dayOf("2026-11-18T12:00:00Z")).toContain("mié");
  });
});
