import { t } from "../locales";
import type { Hands, Seat } from "./pageWriter";
import { laidOver } from "./tableMeanwhile";

/** The document a sheet shows, and who keeps its words once the sheet shows another. */
export type Home = {
  readonly file?: string;
  keep?: (words: string) => void;
  last?: string;
};

export const keptHome = (home: Home, now: string, was: string, next: string): boolean => {
  const laid = home.keep ? laidOver(was, next, home.last ?? now) : null;
  if (laid !== null) home.keep?.(laid);
  return laid !== null;
};

/** Keeps words aside. Their own page offers them back, so only whoever has left it is told. */
export const asideTold =
  (keep: (words: string) => void, away: () => boolean, told: (notice: string) => void) =>
  (words: string): void => {
    keep(words);
    if (away()) told(t("inPlaceAside"));
  };

type Reach = {
  readonly home: Home;
  readonly seat: Seat | null;
  readonly text: () => string;
  readonly here: () => boolean;
  readonly ours: () => boolean;
  readonly written: (next: string) => void;
  readonly told: (words: string) => void;
  readonly lost: (notice: string) => void;
  readonly aside: ((words: string) => void) | null;
};

/** Writes for the document the words were typed on, whichever one the sheet shows when they arrive. */
export const homeHands = (reach: Reach): Pick<Hands, "write" | "late"> => {
  const { home, seat, text, here, ours, written, told, lost, aside } = reach;
  const landed = (was: string, next: string) =>
    seat?.current?.((now) => laidOver(was, next, now)) ?? false;
  const unplaced = (words: string) => {
    if (aside) aside(words);
    else lost(t("inPlaceMoved"));
  };
  const kept = (was: string, words: string) => {
    // Another sheet may show the same document by now, and what it says is newer than these words.
    const shown = seat?.current;
    if (shown || home.keep) {
      if (!(shown ? landed(was, words) : keptHome(home, text(), was, words))) unplaced(words);
    } else if (ours()) told(words);
    else lost(t("keyNoPlace"));
  };
  return {
    write: (next) => (here() ? written(next) : kept(home.last ?? text(), next)),
    late: (was, next) => {
      if (!here()) return kept(was, next);
      if (!landed(was, next)) unplaced(next);
    },
  };
};
