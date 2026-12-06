import { describe, expect, it } from "vitest";
import { fill, locale } from "../locales";
import { chosenDay, civilDay, dayAt, dayIn, editedSaid, longDay, shownDay } from "../ui/Dateline";

const clock = (at: Date) =>
  new Intl.DateTimeFormat(locale(), { hour: "2-digit", minute: "2-digit" }).format(at);

const seconds = (at: Date) => Math.floor(at.getTime() / 1000);

describe("the day a page says it belongs to", () => {
  it("writes a local date as year, month and day with two digits each", () => {
    expect(civilDay(new Date(2026, 0, 5, 23, 59))).toBe("2026-01-05");
    expect(civilDay(new Date(2026, 11, 31, 0, 0))).toBe("2026-12-31");
  });

  it("gives back the same day it was given, whatever the timezone", () => {
    for (const day of ["2026-01-01", "2026-02-28", "2024-02-29", "2026-12-31"]) {
      const at = dayAt(day);
      expect(at).not.toBeNull();
      expect(civilDay(at as Date)).toBe(day);
    }
  });

  it("reads a day from its own parts as local midnight", () => {
    const at = dayAt("2026-03-09") as Date;
    expect([at.getFullYear(), at.getMonth(), at.getDate(), at.getHours()]).toEqual([2026, 2, 9, 0]);
  });

  it("refuses a day that does not exist or is not written in full", () => {
    for (const bad of [
      "2026-02-30",
      "2025-02-29",
      "2026-13-01",
      "2026-00-10",
      "2026-1-5",
      "",
      "hoy",
    ])
      expect(dayAt(bad)).toBeNull();
  });

  it("reads the date from the front matter", () => {
    expect(dayIn("---\ndate: 2026-05-17\n---\n# Title")).toBe("2026-05-17");
  });

  it("reads a date written between quotes", () => {
    expect(dayIn('---\ndate: "2026-05-17"\n---\nbody')).toBe("2026-05-17");
    expect(dayIn("---\ndate: '2026-05-17'\n---\nbody")).toBe("2026-05-17");
  });

  it("finds no day when there is no front matter", () => {
    expect(dayIn("# Title\n\ndate: 2026-05-17")).toBeNull();
  });

  it("finds no day when the front matter has no date or a wrong one", () => {
    expect(dayIn("---\ntitle: A\n---\nbody")).toBeNull();
    expect(dayIn("---\ndate: 2026-02-30\n---\nbody")).toBeNull();
    expect(dayIn("---\ndate: tomorrow\n---\nbody")).toBeNull();
    expect(dayIn("---\ndate: 2026-05-17x\n---\nbody")).toBeNull();
  });

  it("reads the day of a date written with its time", () => {
    expect(dayIn("---\ndate: 2026-05-17T09:30:00\n---\nbody")).toBe("2026-05-17");
    expect(dayIn("---\ndate: 2026-05-17 09:30\n---\nbody")).toBe("2026-05-17");
  });
});

describe("keeping a picked day only when it is not the creation day", () => {
  const made = seconds(new Date(2026, 4, 17, 15, 30));

  it("drops the pick that is the day the page was made", () => {
    expect(chosenDay("2026-05-17", made)).toBeNull();
  });

  it("keeps a pick that is another day", () => {
    expect(chosenDay("2026-05-18", made)).toBe("2026-05-18");
    expect(chosenDay("2025-05-17", made)).toBe("2025-05-17");
  });

  it("keeps the pick when the creation time is unknown", () => {
    expect(chosenDay("2026-05-17", null)).toBe("2026-05-17");
  });

  it("keeps clearing as clearing", () => {
    expect(chosenDay(null, made)).toBeNull();
    expect(chosenDay(null, null)).toBeNull();
  });
});

describe("saying a day and when a page was last edited", () => {
  it("says the day in the language of the app, with weekday and year", () => {
    const at = new Date(2026, 4, 17);
    const said = longDay(at);
    expect(said).toContain("2026");
    expect(said).toBe(
      new Intl.DateTimeFormat(locale(), {
        weekday: "long",
        day: "numeric",
        month: "long",
        year: "numeric",
      }).format(at),
    );
  });

  it("says only the hour for an edit made today", () => {
    const now = new Date(2026, 4, 17, 18, 0);
    const wrote = new Date(2026, 4, 17, 9, 5);
    expect(editedSaid(seconds(wrote), now)).toBe(fill("datelineEditedToday", clock(wrote)));
  });

  it("says the day and hour for an edit of another day this year, without the year", () => {
    const now = new Date(2026, 4, 17, 18, 0);
    const wrote = new Date(2026, 1, 3, 9, 5);
    const said = editedSaid(seconds(wrote), now);
    expect(said).not.toBe(fill("datelineEditedToday", clock(wrote)));
    expect(said).toContain(clock(wrote));
    expect(said).not.toContain("2026");
  });

  it("adds the year for an edit of another year", () => {
    const now = new Date(2026, 4, 17, 18, 0);
    const wrote = new Date(2025, 11, 30, 23, 10);
    const said = editedSaid(seconds(wrote), now);
    expect(said).toContain("2025");
    expect(said).toContain(clock(wrote));
  });

  it("does not take the same day of another year for today", () => {
    const now = new Date(2026, 4, 17, 18, 0);
    const wrote = new Date(2025, 4, 17, 9, 5);
    expect(editedSaid(seconds(wrote), now)).not.toBe(fill("datelineEditedToday", clock(wrote)));
  });
});

describe("the day a page shows under its title", () => {
  it("shows the day it says before the day it was made", () => {
    const at = shownDay({ day: "2026-03-09", made: seconds(new Date(2020, 0, 1)) }) as Date;
    expect(civilDay(at)).toBe("2026-03-09");
  });

  it("shows the day it was made while it says none", () => {
    const made = new Date(2024, 4, 6, 10, 30);
    expect(shownDay({ day: null, made: seconds(made) })?.getTime()).toBe(seconds(made) * 1000);
  });

  it("shows nothing when it says no day and has no time it was made", () => {
    expect(shownDay({ day: null, made: null })).toBeNull();
  });

  it("falls back to the day it was made when the day it says is not a real one", () => {
    const made = new Date(2024, 4, 6);
    expect(shownDay({ day: "2026-13-40", made: seconds(made) })?.getTime()).toBe(
      seconds(made) * 1000,
    );
  });
});
