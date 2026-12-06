import type { Hand, Place, Wrote } from "../agentDocs";
import { stamped } from "../format";
import { fill, t } from "../locales";
import { clientNamed } from "../who";

const HAND_SIDE = {
  here: "agentSideHere",
  elsewhere: "agentSideElsewhere",
  earlier: "agentSideEarlier",
  outside: "agentSideUnknown",
} as const satisfies Record<Exclude<Hand, "agent">, Parameters<typeof t>[0]>;

const when = (who: string, at: string | null): string =>
  at ? fill("agentSideWhen", who, stamped(at)) : who;

export const tistySide = (wrote: Wrote | null | undefined): string | null => {
  if (!wrote) return null;
  const who =
    wrote.hand === "agent"
      ? fill("agentSideAgent", clientNamed(wrote.via) ?? t("anAssistant"))
      : t(HAND_SIDE[wrote.hand]);
  return fill("agentSideTisty", when(who, wrote.at));
};

// Tisty never sees who writes a file outside it, only when it last changed.
export const fileSide = (place: Place): string =>
  fill("agentSideFile", when(t("agentSideOutside"), place.changed));
