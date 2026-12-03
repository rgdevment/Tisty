import { beforeEach, describe, expect, it, vi } from "vitest";
import type { Wired } from "../core";
import { adopt } from "../locales";
import {
  cardOf,
  commandsOf,
  fromElsewhere,
  gitSaid,
  type HandLine,
  howFar,
  markSeen,
  newest,
  placeSaid,
  plan,
  type RelayRow,
  type RowGit,
  reach,
  seenUntil,
  unseen,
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
  git: null,
  pending: false,
  old: false,
  passed: false,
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

describe("the last look at Pick up", () => {
  it("remembers the newest write and counts only what came after it", () => {
    const rows = [row({ at: "2026-06-10T08:00:00Z" }), row({ at: "2026-06-09T08:00:00Z" })];
    expect(seenUntil()).toBeNull();
    expect(unseen(rows, seenUntil())).toBe(2);

    markSeen(rows);

    expect(seenUntil()).toBe("2026-06-10T08:00:00Z");
    expect(localStorage.getItem("tisty.relaySeen")).toBe("2026-06-10T08:00:00Z");
    expect(unseen(rows, seenUntil())).toBe(0);
    expect(unseen([...rows, row({ at: "2026-06-10T08:00:01Z" })], seenUntil())).toBe(1);
    expect(unseen([row({ at: "2026-06-09T08:00:00Z" })], seenUntil())).toBe(0);
  });

  it("moves the old hidden mark over when nothing was seen yet, and drops the old key", () => {
    localStorage.setItem("tisty.relayHidden", "2026-06-10T08:00:00Z");

    expect(seenUntil()).toBe("2026-06-10T08:00:00Z");
    expect(localStorage.getItem("tisty.relaySeen")).toBe("2026-06-10T08:00:00Z");
    expect(localStorage.getItem("tisty.relayHidden")).toBeNull();
    expect(seenUntil()).toBe("2026-06-10T08:00:00Z");
  });

  it("keeps the seen mark over the old hidden one, and still drops the old key", () => {
    localStorage.setItem("tisty.relayHidden", "2026-06-09T08:00:00Z");
    localStorage.setItem("tisty.relaySeen", "2026-06-10T08:00:00Z");

    expect(seenUntil()).toBe("2026-06-10T08:00:00Z");
    expect(localStorage.getItem("tisty.relaySeen")).toBe("2026-06-10T08:00:00Z");
    expect(localStorage.getItem("tisty.relayHidden")).toBeNull();
  });

  it("leaves everything alone when there is no old key", () => {
    localStorage.setItem("tisty.relaySeen", "2026-06-10T08:00:00Z");

    expect(seenUntil()).toBe("2026-06-10T08:00:00Z");
    expect(localStorage.length).toBe(1);
  });

  it("counts nothing for no rows, and marking no rows writes nothing", () => {
    markSeen([]);
    expect(seenUntil()).toBeNull();
    expect(unseen([], null)).toBe(0);
    expect(unseen([], "2026-06-10T08:00:00Z")).toBe(0);
  });

  it("survives a browser that refuses storage", () => {
    const refuse = vi.spyOn(Storage.prototype, "getItem").mockImplementation(() => {
      throw new Error("blocked");
    });
    const set = vi.spyOn(Storage.prototype, "setItem").mockImplementation(() => {
      throw new Error("blocked");
    });

    expect(seenUntil()).toBeNull();
    expect(() => markSeen([row()])).not.toThrow();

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

const rowGit = (more: Partial<RowGit> = {}): RowGit => ({
  branch: "feat/x",
  uncommitted: 0,
  ahead: 0,
  upstream: "set",
  checked: "2026-06-10T08:00:00Z",
  cut: null,
  ...more,
});

describe("gitSaid", () => {
  beforeEach(() => adopt("en"));

  it("says all pushed for a clean branch with an upstream", () => {
    expect(gitSaid(rowGit())).toBe("feat/x · All pushed");
  });

  it("names a missing branch", () => {
    expect(gitSaid(rowGit({ branch: null }))).toBe("No branch · All pushed");
  });

  it("says what is not committed", () => {
    expect(gitSaid(rowGit({ uncommitted: 3 }))).toBe("feat/x · Not committed: 3");
  });

  it("says never pushed and a gone remote, with the commits not on the main branch", () => {
    expect(gitSaid(rowGit({ upstream: "none" }))).toBe("feat/x · Never pushed");
    expect(gitSaid(rowGit({ upstream: "gone" }))).toBe("feat/x · Its remote branch is gone");
    expect(gitSaid(rowGit({ upstream: "none", ahead: 4 }))).toBe(
      "feat/x · Never pushed · Not on the main branch: 4",
    );
    expect(gitSaid(rowGit({ upstream: "gone", ahead: 2 }))).toBe(
      "feat/x · Its remote branch is gone · Not on the main branch: 2",
    );
  });

  it("says what is not pushed only with an upstream", () => {
    expect(gitSaid(rowGit({ ahead: 2 }))).toBe("feat/x · Not pushed: 2");
  });

  it("joins every part in order", () => {
    expect(gitSaid(rowGit({ uncommitted: 1, ahead: 2 }))).toBe(
      "feat/x · Not committed: 1 · Not pushed: 2",
    );
    expect(gitSaid(rowGit({ branch: null, uncommitted: 1, upstream: "none" }))).toBe(
      "No branch · Not committed: 1 · Never pushed",
    );
  });

  it("speaks Spanish too", () => {
    adopt("es");
    expect(gitSaid(rowGit({ uncommitted: 2, ahead: 1 }))).toBe(
      "feat/x · Sin commit: 2 · Sin subir: 1",
    );
    expect(gitSaid(rowGit())).toBe("feat/x · Todo subido");
  });
});

describe("plan", () => {
  const line = (folder: string, commands: string[], main = false): HandLine => ({
    folder,
    branch: "feat/x",
    main,
    commands,
  });

  it("is unknown when the lines are not an array", () => {
    for (const lines of [null, undefined, "x", {}] as unknown[]) {
      expect(plan(lines as never)).toEqual({ kind: "unknown" });
    }
  });

  it("is clean for an empty array", () => {
    expect(plan([])).toEqual({ kind: "clean" });
  });

  it("runs the lines it is given", () => {
    const lines = [line("/a", ["x"]), line("/b", ["y"], true)];
    expect(plan(lines)).toEqual({ kind: "run", lines });
  });

  it("commandsOf joins every command with a new line, in order", () => {
    expect(commandsOf([line("/a", ["one", "two"]), line("/b", ["three"])])).toBe(
      ["one", "two", "three"].join("\n"),
    );
    expect(commandsOf([])).toBe("");
  });
});

describe("reading the card Pick up gets", () => {
  it("keeps the rows and the number of older ones", () => {
    const rows = [row(), row({ task: "02" })];

    expect(cardOf({ rows, older: 4 })).toEqual({ rows, older: 4 });
  });

  it("reads anything that is not a card as an empty one", () => {
    for (const got of [null, undefined, [], "x", 3, {}, { rows: "no", older: "many" }]) {
      expect(cardOf(got), String(got)).toEqual({ rows: [], older: 0 });
    }
  });
});
