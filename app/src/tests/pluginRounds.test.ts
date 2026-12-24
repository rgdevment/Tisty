import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { Footing } from "../footing";

vi.mock("../api/plugins", () => ({
  pluginCall: vi.fn(),
  pluginRound: vi.fn(),
  pluginRoundHeld: vi.fn(),
}));

import { pluginRound, pluginRoundHeld } from "../api/plugins";
import { BridgeRefusal } from "../plugins/bridge";
import {
  ROUND_METHOD,
  type RoundCarried,
  roundForAPlugin,
  rounds,
  setRounder,
} from "../plugins/rounds";

let acting = true;
const counted = vi.mocked(pluginRound);
const back = vi.mocked(pluginRoundHeld);
const rounder = vi.fn(() => Promise.resolve<RoundCarried>("both"));

const asked = (args: unknown = {}) =>
  rounds("kanban-board", () => acting)[ROUND_METHOD].run(args, new AbortController().signal);

beforeEach(() => {
  rounder.mockReset().mockResolvedValue("both");
  counted.mockReset().mockResolvedValue(undefined);
  back.mockReset().mockResolvedValue(undefined);
  acting = true;
  setRounder(rounder);
});
afterEach(() => setRounder(null));

describe("sync.run", () => {
  it("is held to its own permission", () => {
    expect(rounds("kanban-board", () => true)[ROUND_METHOD].permission).toBe("sync.round");
  });

  it("is counted in Rust before it sets out, and tells only how it ended", async () => {
    counted.mockImplementation(() => {
      expect(rounder).not.toHaveBeenCalled();
      return Promise.resolve();
    });

    expect(await asked()).toEqual({ carried: "both" });
    expect(counted).toHaveBeenCalledExactlyOnceWith("kanban-board");
    expect(rounder).toHaveBeenCalledOnce();
    expect(back).not.toHaveBeenCalled();
  });

  it("sets out nothing when Rust says it is too soon or past the day's", async () => {
    for (const code of ["busy", "full", "denied"] as const) {
      counted.mockRejectedValueOnce(code);
      await expect(asked()).rejects.toEqual(new BridgeRefusal(code));
    }
    expect(rounder).not.toHaveBeenCalled();
    expect(back).not.toHaveBeenCalled();
  });

  it("gives back a round held back or with no place to go, and still answers", async () => {
    rounder.mockResolvedValue("held");
    back.mockRejectedValueOnce(new Error("gone"));
    expect(await asked()).toEqual({ carried: "held" });
    setRounder(null);
    expect(await asked()).toEqual({ carried: "off" });
    expect(back).toHaveBeenCalledTimes(2);
  });

  it("takes nothing but an empty ask", async () => {
    for (const bad of [{ way: "push" }, [], "now", 1]) {
      await expect(asked(bad)).rejects.toEqual(new BridgeRefusal("invalid"));
    }
    expect(counted).not.toHaveBeenCalled();
    expect(await asked(null)).toEqual({ carried: "both" });
  });

  it("sets out nothing while the plugin does not act for the person", async () => {
    acting = false;
    await expect(asked()).rejects.toMatchObject({
      code: "denied",
      data: { lacks: { by: "person", permission: "gesture", ask: "now" } },
    });
    expect(counted).not.toHaveBeenCalled();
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
