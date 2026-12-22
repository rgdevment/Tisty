import { t } from "../locales";
import type { Hands, Seat } from "./pageWriter";
import { laidOver } from "./tableMeanwhile";

/** The document a sheet shows, and who keeps its words once the sheet shows another. */
export type Home = { readonly file?: string; keep?: (words: string) => void };

type Reach = {
  readonly home: Home;
  readonly seat: Seat | null;
  readonly here: () => boolean;
  readonly ours: () => boolean;
  readonly written: (next: string) => void;
  readonly told: (words: string) => void;
  readonly lost: (notice: string) => void;
};

/** Writes for the document the words were typed on, whichever one the sheet shows when they arrive. */
export const homeHands = (reach: Reach): Pick<Hands, "write" | "late"> => {
  const { home, seat, here, ours, written, told, lost } = reach;
  const kept = (words: string) => {
    if (home.keep) home.keep(words);
    else if (ours()) told(words);
    else lost(t("keyNoPlace"));
  };
  return {
    write: (next) => (here() ? written(next) : kept(next)),
    late: (was, next) => {
      if (!here()) return kept(next);
      if (!seat?.current?.((now) => laidOver(was, next, now))) lost(t("inPlaceUnwritten"));
    },
  };
};
