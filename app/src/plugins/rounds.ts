import type { Carried } from "../api/sync";
import { BridgeRefusal, type Methods } from "./bridge";

export const ROUND_METHOD = "sync.round";
// A plugin may set a round out as often as this at most: each one reaches the place the person syncs through.
export const ROUND_EVERY_MS = 60_000;

// How a round a plugin asked for ended: what moved, never which documents or tasks. "none" carried nothing,
// for there is no place to sync through or the round could not finish.
export type RoundCarried = Carried | "none";

type Rounder = () => Promise<Carried | undefined>;

let rounder: Rounder | null = null;
const last = new Map<string, number>();

// The window hands over its own way of setting a round out, so a plugin's round is told and settled as any other.
export function setRounder(next: Rounder | null) {
  rounder = next;
}

const empty = (args: unknown) =>
  args === undefined ||
  args === null ||
  (typeof args === "object" && !Array.isArray(args) && Object.keys(args).length === 0);

export function rounds(plugin: string, now: () => number = Date.now): Methods {
  return {
    [ROUND_METHOD]: {
      permission: ROUND_METHOD,
      run: async (args) => {
        if (!empty(args)) throw new BridgeRefusal("invalid");
        const at = now();
        const was = last.get(plugin);
        if (was !== undefined && at - was < ROUND_EVERY_MS) throw new BridgeRefusal("busy");
        last.set(plugin, at);
        const carried = await (rounder?.() ?? Promise.resolve(undefined));
        return { carried: carried ?? "none" } satisfies { carried: RoundCarried };
      },
    },
  };
}

export function forgetRounds() {
  last.clear();
}
