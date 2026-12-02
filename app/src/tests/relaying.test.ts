import { beforeEach, describe, expect, it, vi } from "vitest";
import type { Wired } from "../core";
import { adopt } from "../locales";
import {
  commandsOf,
  fromElsewhere,
  gitSaid,
  type HandLine,
  hiddenUntil,
  hide,
  howFar,
  newest,
  placeSaid,
  plan,
  type RelayRow,
  type RowGit,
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
  git: null,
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

  it("says never pushed and a gone remote, whatever is ahead", () => {
    expect(gitSaid(rowGit({ upstream: "none", ahead: 4 }))).toBe("feat/x · Never pushed");
    expect(gitSaid(rowGit({ upstream: "gone", ahead: 4 }))).toBe(
      "feat/x · Its remote branch is gone",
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
