import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { Footing } from "../footing";
import { BridgeRefusal } from "../plugins/bridge";
import {
  forgetRounds,
  ROUND_EVERY_MS,
  ROUND_METHOD,
  ROUNDS_A_DAY,
  type RoundCarried,
  roundForAPlugin,
  rounds,
  setRounder,
} from "../plugins/rounds";

let clock = 1_000_000;
let acting = true;
const now = () => clock;
const rounder = vi.fn(() => Promise.resolve<RoundCarried>("both"));

const asked = (plugin: string, args: unknown = {}) =>
  rounds(plugin, () => acting, now)[ROUND_METHOD].run(args, new AbortController().signal);

beforeEach(() => {
  rounder.mockClear();
  acting = true;
  clock = 1_000_000;
  forgetRounds();
  setRounder(rounder);
});
afterEach(() => setRounder(null));

describe("sync.round", () => {
  it("is held to its own permission", () => {
    expect(rounds("kanban-board", () => true)[ROUND_METHOD].permission).toBe("sync.round");
  });

  it("sets out the window's round and tells only how it ended", async () => {
    expect(await asked("kanban-board")).toEqual({ carried: "both" });
    expect(rounder).toHaveBeenCalledOnce();
  });

  it("says off when the window keeps no place to sync", async () => {
    setRounder(null);
    expect(await asked("kanban-board")).toEqual({ carried: "off" });
  });

  it("does not count a round held back against the day", async () => {
    clock = 0;
    rounder.mockResolvedValue("held");
    for (let one = 0; one < ROUNDS_A_DAY + 5; one++) {
      expect(await asked("kanban-board")).toEqual({ carried: "held" });
      clock += ROUND_EVERY_MS;
    }
    rounder.mockResolvedValue("both");
    expect(await asked("kanban-board")).toEqual({ carried: "both" });
  });

  it("sets out at most one round a minute for each plugin", async () => {
    await asked("kanban-board");
    clock += ROUND_EVERY_MS - 1;
    await expect(asked("kanban-board")).rejects.toEqual(new BridgeRefusal("busy"));
    expect(await asked("weather-board")).toEqual({ carried: "both" });
    clock += 1;
    expect(await asked("kanban-board")).toEqual({ carried: "both" });
    expect(rounder).toHaveBeenCalledTimes(3);
  });

  it("takes nothing but an empty ask", async () => {
    for (const bad of [{ way: "push" }, [], "now", 1]) {
      await expect(asked("kanban-board", bad)).rejects.toEqual(new BridgeRefusal("invalid"));
    }
    expect(await asked("kanban-board", null)).toEqual({ carried: "both" });
    expect(rounder).toHaveBeenCalledOnce();
  });

  it("sets out nothing while the plugin does not act for the person", async () => {
    acting = false;
    await expect(asked("kanban-board")).rejects.toEqual(new BridgeRefusal("denied"));
    expect(rounder).not.toHaveBeenCalled();
    acting = true;
    expect(await asked("kanban-board")).toEqual({ carried: "both" });
  });

  it("sets out at most its rounds for the day, and again the next day", async () => {
    clock = 0;
    for (let one = 0; one < ROUNDS_A_DAY; one++) {
      await asked("kanban-board");
      clock += ROUND_EVERY_MS;
    }
    await expect(asked("kanban-board")).rejects.toEqual(new BridgeRefusal("full"));
    expect(await asked("weather-board")).toEqual({ carried: "both" });
    clock = 24 * 60 * 60_000;
    expect(await asked("kanban-board")).toEqual({ carried: "both" });
    expect(rounder).toHaveBeenCalledTimes(ROUNDS_A_DAY + 2);
  });
});

describe("roundForAPlugin", () => {
  const round = vi.fn(() => Promise.resolve<"both" | undefined>("both"));
  const at = (foot: Footing | null) => () => Promise.resolve(foot);
  beforeEach(() => round.mockClear());

  it("sets out only when Tisty's own foot says all is well", async () => {
    expect(await roundForAPlugin(round, at({ kind: "ok" }))).toBe("both");
    expect(round).toHaveBeenCalledOnce();
  });

  it("goes past nothing the person decided or Tisty waits on", async () => {
    const held: Footing[] = [
      { kind: "paused" },
      { kind: "offline" },
      { kind: "look", putOff: false },
      { kind: "look", putOff: true },
      { kind: "halted", until: 99 },
      { kind: "spent" },
      { kind: "wait", troubled: true },
      { kind: "lost" },
      { kind: "first" },
      { kind: "sealing", turn: "on" },
    ];
    for (const foot of held) expect(await roundForAPlugin(round, at(foot))).toBe("held");
    expect(round).not.toHaveBeenCalled();
  });

  it("says busy while a round runs, off with no place, and held when the foot cannot be read", async () => {
    expect(await roundForAPlugin(round, at({ kind: "syncing", done: 0, whole: 0 }))).toBe("busy");
    expect(await roundForAPlugin(round, at(null))).toBe("off");
    expect(await roundForAPlugin(round, () => Promise.reject(new Error("gone")))).toBe("held");
    expect(round).not.toHaveBeenCalled();
  });

  it("says held when the round itself could not finish", async () => {
    round.mockResolvedValueOnce(undefined);
    expect(await roundForAPlugin(round, at({ kind: "ok" }))).toBe("held");
    round.mockRejectedValueOnce(new Error("broke"));
    expect(await roundForAPlugin(round, at({ kind: "ok" }))).toBe("held");
  });
});
