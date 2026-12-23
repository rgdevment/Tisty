import { afterEach, describe, expect, it, vi } from "vitest";
import { dayOne, daysOn, mondayOf, monthsOn, rangeSaid, walk } from "../spreadDays";

afterEach(() => {
  vi.unstubAllEnvs();
});

describe("the days of the spread", () => {
  it("walks a week across a month and a year", () => {
    expect(mondayOf("2027-01-03")).toBe("2026-12-28");
    expect(walk("2026-12-28", 7)).toEqual([
      "2026-12-28",
      "2026-12-29",
      "2026-12-30",
      "2026-12-31",
      "2027-01-01",
      "2027-01-02",
      "2027-01-03",
    ]);
    expect(monthsOn("2026-12-28", 1)).toBe("2027-01-01");
    expect(monthsOn("2027-01-31", -1)).toBe("2026-12-01");
  });

  it("names the year of a range only when it leaves this one", () => {
    expect(rangeSaid("2026-09-28", "2026-10-04", "2026-09-07")).not.toContain("2026");
    expect(rangeSaid("2026-12-28", "2027-01-03", "2026-12-28")).toContain("2027");
  });

  it.each([
    ["America/Santiago", "2026-04-01"],
    ["America/Santiago", "2026-09-01"],
    ["Europe/Madrid", "2026-03-25"],
    ["Europe/Madrid", "2026-10-21"],
  ])("neither skips nor repeats a day when the clocks change in %s after %s", (zone, from) => {
    vi.stubEnv("TZ", zone);
    const days = walk(from, 14);
    const offsets = new Set(days.map((key) => dayOne(key).getTimezoneOffset()));

    expect(offsets.size).toBe(2);
    expect(days).toEqual(
      days.map((_, by) => new Date(Date.parse(from) + by * 86_400_000).toISOString().slice(0, 10)),
    );
    expect(daysOn(days[13], -13)).toBe(from);
  });
});
