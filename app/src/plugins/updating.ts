import { type Card, type Marked, pluginUpdate } from "../api/pluginKeeping";
import { letGo, reopened } from "./health";

// No permission covers what a type of document holds agents to, so a new one is told as it is when installing.
// One with no signature is always told: nobody can say it comes from the author of the one it takes the place of.
export const nothingToTell = ({ provenance, required, optional, documents }: Card): boolean =>
  provenance !== "loose" && required.length + optional.length + documents.length === 0;

// Its frames stop first, and whichever version is there afterwards opens: the new one, or the one before if it failed.
export const updated = (card: Card, marked: Marked): Promise<void> => {
  letGo(card.id);
  return pluginUpdate(card.print, marked).finally(() => reopened().catch(() => undefined));
};

export const NOTHING_NEW: Marked = { taken: [], accepted: [], within: {}, unverified: false };
