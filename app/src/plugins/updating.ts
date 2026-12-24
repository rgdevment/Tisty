import { type Card, type Marked, pluginUpdate } from "../api/pluginKeeping";
import { letGo, reopened } from "./health";

export const asksNothing = (card: Card): boolean =>
  card.required.length === 0 && card.optional.length === 0;

// Its frames stop first, and whichever version is there afterwards opens: the new one, or the one before if it failed.
export const updated = (card: Card, marked: Marked): Promise<void> => {
  letGo(card.id);
  return pluginUpdate(card.print, marked).finally(() => reopened().catch(() => undefined));
};

export const NOTHING_NEW: Marked = { taken: [], accepted: [], within: {}, unverified: false };
