import { comingNow, stuckNow } from "./coming";
import { cloudStatus, syncState } from "./core";
import { leftForLater } from "./deciding";
import { type Footing, footing } from "./footing";
import { knocking } from "./knocking";
import { offlineNow } from "./syncSaid";

// The same word the foot of the window shows, read once: null when this computer syncs through nothing.
export async function footNow(): Promise<Footing | null> {
  const [state, status] = await Promise.all([syncState(), cloudStatus().catch(() => null)]);
  return footing({
    state,
    status,
    coming: comingNow(),
    mine: false,
    offline: offlineNow(),
    knocked: knocking().waiting.length > 0,
    putOff: leftForLater().length,
    stuck: stuckNow(),
    now: Date.now() / 1000,
  });
}
