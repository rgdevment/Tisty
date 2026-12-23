import { pluginRound, pluginRoundHeld } from "../api/plugins";
import type { Carried } from "../api/sync";
import type { Footing } from "../footing";
import { footNow } from "../footNow";
import { BridgeRefusal, type Methods } from "./bridge";
import { handless } from "./gesture";
import { refused } from "./methods";

export const ROUND_METHOD = "sync.run";
const PERMISSION = "sync.round";

// How a round a plugin asked for ended: what moved, never which documents or tasks. "off": this computer syncs
// through nothing. "held": Tisty does not sync right now, for the person paused it, it is offline, a choice or a
// limit waits, or the round could not finish; a plugin's ask never goes past any of that.
export type RoundCarried = Carried | "off" | "held";

type Rounder = () => Promise<RoundCarried>;

let rounder: Rounder | null = null;

// The window hands over its own way of setting a round out, so a plugin's round is told and settled as any other.
export function setRounder(next: Rounder | null) {
  rounder = next;
}

const empty = (args: unknown) =>
  args === undefined ||
  args === null ||
  (typeof args === "object" && !Array.isArray(args) && Object.keys(args).length === 0);

// Only while the plugin acts for the person, a command of its own or its view in front, never on its own in the back.
export function rounds(plugin: string, allowed: () => boolean): Methods {
  return {
    [ROUND_METHOD]: {
      permission: PERMISSION,
      run: async (args) => {
        if (!empty(args)) throw new BridgeRefusal("invalid");
        if (!allowed()) throw handless();
        await pluginRound(plugin).catch(refused);
        const carried = rounder ? await rounder() : "off";
        // Only a round that set out is counted for the day; one held back cost the place nothing.
        if (carried === "off" || carried === "held")
          await pluginRoundHeld(plugin).catch(() => undefined);
        return { carried } satisfies { carried: RoundCarried };
      },
    },
  };
}

// Tisty's own foot decides: only when it says all is well does a plugin's round set out, as Tisty's own would.
export async function roundForAPlugin(
  round: () => Promise<Carried | undefined>,
  foot: () => Promise<Footing | null> = footNow,
): Promise<RoundCarried> {
  const now = await foot().catch(() => undefined);
  if (now === null) return "off";
  if (now?.kind === "syncing") return "busy";
  if (now?.kind !== "ok") return "held";
  return (await round().catch(() => undefined)) ?? "held";
}
