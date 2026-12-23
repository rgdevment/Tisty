import { Refused } from "./bridge";
import { t, type Word } from "./locales";

const WHY: Readonly<Record<string, Word>> = {
  closed: "whyClosed",
  locked: "whyLocked",
  changed: "whyChanged",
  unfit: "whyUnfit",
  denied: "whyDenied",
  missing: "whyMissing",
  busy: "whyBusy",
  full: "whyBusy",
  timeout: "whyLate",
};

export const whyNot = (why: unknown): string =>
  why instanceof Refused ? (why.said ?? t(WHY[why.message] ?? "whyLost")) : t("whyLost");

// What asks to read is only drawn with its permission, so a file denied then is one Tisty knows a secret in.
export const whyUnread = (why: unknown): string =>
  why instanceof Refused && why.message === "denied" ? (why.said ?? t("whySecret")) : whyNot(why);
