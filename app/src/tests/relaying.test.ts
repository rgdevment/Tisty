import { beforeEach, describe, expect, it, vi } from "vitest";
import type { Wired } from "../core";
import { adopt } from "../locales";
import {
  fromElsewhere,
  hiddenUntil,
  hide,
  howFar,
  newest,
  placeSaid,
  type RelayRow,
  reach,
  shown,
  whoSaid,
} from "../relaying";

const row = (more: Partial<RelayRow> = {}): RelayRow => ({
  task: "01T",
  title: "Ship it",
  list: null,
  at: "2026-06-10T08:00:00Z",
  client: null,
  place: { kind: "here" },
  done: 0,
  all: 0,
  next: null,
  stale: false,
  ...more,
});

const agent = (more: Partial<Wired> = {}): Wired => ({
  id: "claude",
  name: "Claude Code",
  at: "",
  wired: false,
  astray: false,
  maybe: false,
  byHand: false,
  manual: { file: "", snippet: "" },
  ...more,
});

beforeEach(() => {
  localStorage.clear();
  adopt("en");
});

describe("which row is newest", () => {
  it("is nothing for no rows and the latest hour otherwise", () => {
    expect(newest([])).toBeUndefined();
    expect(
      newest([
        row({ at: "2026-06-10T08:00:00Z" }),
        row({ at: "2026-06-10T09:30:00Z" }),
        row({ at: "2026-06-09T23:00:00Z" }),
      ]),
    ).toBe("2026-06-10T09:30:00Z");
  });
});

describe("hiding the card", () => {
  it("remembers the newest write and shows again only for a newer one", () => {
    const rows = [row({ at: "2026-06-10T08:00:00Z" })];
    expect(hiddenUntil()).toBeNull();
    expect(shown(rows, hiddenUntil())).toBe(true);

    hide(rows);

    expect(hiddenUntil()).toBe("2026-06-10T08:00:00Z");
    expect(shown(rows, hiddenUntil())).toBe(false);
    expect(shown([row({ at: "2026-06-10T08:00:01Z" })], hiddenUntil())).toBe(true);
    expect(shown([row({ at: "2026-06-09T08:00:00Z" })], hiddenUntil())).toBe(false);
  });

  it("is never shown with no rows, and hiding no rows writes nothing", () => {
    hide([]);
    expect(hiddenUntil()).toBeNull();
    expect(shown([], null)).toBe(false);
    expect(shown([], "2026-06-10T08:00:00Z")).toBe(false);
  });

  it("survives a browser that refuses storage", () => {
    const refuse = vi.spyOn(Storage.prototype, "getItem").mockImplementation(() => {
      throw new Error("blocked");
    });
    const set = vi.spyOn(Storage.prototype, "setItem").mockImplementation(() => {
      throw new Error("blocked");
    });

    expect(hiddenUntil()).toBeNull();
    expect(() => hide([row()])).not.toThrow();

    refuse.mockRestore();
    set.mockRestore();
  });
});

describe("saying where and who", () => {
  it("says the place in English and Spanish", () => {
    expect(placeSaid({ kind: "here" })).toBe("on this computer");
    expect(placeSaid({ kind: "named", name: "Studio" })).toBe("on Studio");
    expect(placeSaid({ kind: "unknown" })).toBe("on another computer");
    adopt("es");
    expect(placeSaid({ kind: "here" })).toBe("en este equipo");
    expect(placeSaid({ kind: "named", name: "Studio" })).toBe("en Studio");
    expect(placeSaid({ kind: "unknown" })).toBe("en otro equipo");
  });

  it("names the client or says an agent, then the place and the hour", () => {
    const now = new Date("2026-06-10T12:00:00Z");
    const said = whoSaid(
      row({ client: "Claude Code", place: { kind: "named", name: "Studio" } }),
      now,
    );

    expect(said.startsWith("Claude Code on Studio · ")).toBe(true);
    expect(said).toMatch(/\d{2}:\d{2}/);
    expect(whoSaid(row(), now).startsWith("An agent on this computer · ")).toBe(true);
  });

  it("puts the day before the hour when the write was not today", () => {
    const now = new Date("2026-06-20T12:00:00Z");

    const said = whoSaid(row({ at: "2026-06-10T08:00:00Z" }), now);

    expect(said).toMatch(/Jun/);
  });
});

describe("how far a task got", () => {
  it("says steps and the next one, one of them, or nothing", () => {
    expect(howFar(row({ all: 4, done: 1, next: "Open the PR" }))).toBe(
      "1 of 4 steps · next: «Open the PR»",
    );
    expect(howFar(row({ all: 4, done: 4 }))).toBe("4 of 4 steps");
    expect(howFar(row({ next: "Open the PR" }))).toBe("next: «Open the PR»");
    expect(howFar(row())).toBeNull();
  });

  it("speaks Spanish", () => {
    adopt("es");
    expect(howFar(row({ all: 2, done: 1, next: "Pagar" }))).toBe(
      "1 de 2 pasos · siguiente: «Pagar»",
    );
  });
});

describe("rows from another computer", () => {
  it("is true as soon as one row is not from here", () => {
    expect(fromElsewhere([])).toBe(false);
    expect(fromElsewhere([row(), row()])).toBe(false);
    expect(fromElsewhere([row(), row({ place: { kind: "named", name: "Studio" } })])).toBe(true);
    expect(fromElsewhere([row({ place: { kind: "unknown" } })])).toBe(true);
  });
});

describe("what an agent can do on this computer", () => {
  it("is connected when one agent is wired here, and names it", () => {
    expect(reach([agent({ id: "a", name: "Codex" }), agent({ wired: true })])).toEqual({
      kind: "connected",
      name: "Claude Code",
    });
  });

  it("counts an agent wired in another place, such as WSL, as connected", () => {
    expect(reach([agent({ wired: true, place: "Ubuntu" })])).toEqual({
      kind: "connected",
      name: "Claude Code",
    });
  });

  it("is connectable when one agent could be wired or when nothing is known", () => {
    expect(reach([agent()])).toEqual({ kind: "connectable" });
    expect(reach(null)).toEqual({ kind: "connectable" });
  });

  it("is none when the door is closed: nothing ready to wire", () => {
    expect(reach([])).toEqual({ kind: "none" });
    expect(
      reach([agent({ byHand: true }), agent({ maybe: true }), agent({ astray: true })]),
    ).toEqual({ kind: "none" });
    expect(reach([agent({ byPlugin: true })])).toEqual({ kind: "none" });
  });
});
